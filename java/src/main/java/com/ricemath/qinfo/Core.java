package com.ricemath.qinfo;

import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;

/**
 * The call engine. It allocates every buffer in a confined arena for one call, retries with the
 * size that the library reports when an output or work buffer is too short, and turns a status
 * code into an exception. Nothing is kept after a call, so calls are safe from many threads.
 */
final class Core {
    private static final Linker LINKER = Linker.nativeLinker();
    private static final Map<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();
    private static volatile SymbolLookup lookup;

    // Layout of rm_qinfo_error_detail: code, set, expected, found, index, two values, two texts.
    private static final long DETAIL_SIZE = 208;
    private static final long SET_AT = 4;
    private static final long EXPECTED_AT = 8;
    private static final long FOUND_AT = 16;
    private static final long INDEX_AT = 24;
    private static final long EXPECTED_VALUE_AT = 32;
    private static final long FOUND_VALUE_AT = 40;
    private static final long FIELD_AT = 48;
    private static final long REASON_AT = 80;
    private static final long MAX_ENTRIES = 1L << 26;
    private static final int MAX_TRIES = 40;

    private Core() { }

    enum Kind { SIZE, I32, REAL, CIN, RIN, I32IN, SIZEIN, R3IN, COUT, ROUT, RES, CNT }

    /** One argument of a C call, with its Java value or its output name. */
    static final class Slot {
        final Kind kind;
        final String name;
        final Object value;
        final int entries;

        Slot(Kind kind, String name, Object value, int entries) {
            this.kind = kind;
            this.name = name;
            this.value = value;
            this.entries = entries;
        }

        boolean sized() { return kind == Kind.COUT || kind == Kind.ROUT; }
    }

    static Slot size(int v) { return new Slot(Kind.SIZE, "", (long) v, 0); }
    static Slot i32(int v) { return new Slot(Kind.I32, "", v, 0); }
    static Slot real(double v) { return new Slot(Kind.REAL, "", v, 0); }
    static Slot cin(String n, Object a) { return new Slot(Kind.CIN, n, a, 0); }
    static Slot rin(String n, Object a) { return new Slot(Kind.RIN, n, a, 0); }
    static Slot i32in(String n, int[] a) { return new Slot(Kind.I32IN, n, a, 0); }
    static Slot sizein(String n, int[] a) { return new Slot(Kind.SIZEIN, n, a, 0); }
    static Slot r3in(String n, Object a) { return new Slot(Kind.R3IN, n, a, 0); }
    static Slot cout(String n) { return new Slot(Kind.COUT, n, null, 0); }
    static Slot rout(String n) { return new Slot(Kind.ROUT, n, null, 0); }
    static Slot res(int n) { return new Slot(Kind.RES, "result", null, n); }
    static Slot cnt() { return new Slot(Kind.CNT, "count", null, 0); }

    /** The outputs of a successful call. */
    static final class Out {
        final Map<String, Object> arrays = new HashMap<>();
        long count;

        double[] d(String name) { return (double[]) arrays.get(name); }
        float[] f(String name) { return (float[]) arrays.get(name); }
    }

    private static SymbolLookup lookup() {
        SymbolLookup l = lookup;
        if (l == null) {
            synchronized (Core.class) {
                if (lookup == null) {
                    lookup = Loader.find();
                }
                l = lookup;
            }
        }
        return l;
    }

    private static MethodHandle handle(String symbol, boolean f32, Slot[] slots) {
        return HANDLES.computeIfAbsent(symbol, s -> {
            List<MemoryLayout> args = new ArrayList<>();
            for (Slot slot : slots) {
                switch (slot.kind) {
                    case SIZE -> args.add(ValueLayout.JAVA_LONG);
                    case I32 -> args.add(ValueLayout.JAVA_INT);
                    case REAL -> args.add(f32 ? ValueLayout.JAVA_FLOAT : ValueLayout.JAVA_DOUBLE);
                    case R3IN, RES, CNT -> args.add(ValueLayout.ADDRESS);
                    default -> {
                        args.add(ValueLayout.ADDRESS);
                        args.add(ValueLayout.JAVA_LONG);
                    }
                }
            }
            args.add(ValueLayout.ADDRESS);
            MemorySegment address = lookup().find(s).orElseThrow(() -> new QinfoException(
                ErrorKind.LIBRARY_NOT_FOUND, Loader.PROPERTY, "symbol " + s + " not found in "
                + Loader.fileName()));
            return LINKER.downcallHandle(address,
                FunctionDescriptor.of(ValueLayout.JAVA_INT, args.toArray(new MemoryLayout[0])));
        });
    }

    private static MemorySegment fill(Arena arena, ValueLayout layout, Object array, int length) {
        MemorySegment seg = arena.allocate(Math.max(1L, length) * layout.byteSize(), 8);
        MemorySegment.copy(array, 0, seg, layout, 0, length);
        return seg;
    }

    private static int length(Object array) {
        return array instanceof double[] a ? a.length : array instanceof float[] f ? f.length : ((int[]) array).length;
    }

    static Out call(String symbol, boolean f32, Slot... slots) {
        ValueLayout real = f32 ? ValueLayout.JAVA_FLOAT : ValueLayout.JAVA_DOUBLE;
        Map<String, Long> sizes = new HashMap<>();
        for (Slot s : slots) {
            if (s.sized()) {
                sizes.put(s.name, 16L);
            }
        }
        MethodHandle handle = handle(symbol, f32, slots);
        for (int attempt = 0; attempt < MAX_TRIES; attempt++) {
            try (Arena arena = Arena.ofConfined()) {
                List<Object> args = new ArrayList<>();
                Map<String, MemorySegment> outputs = new HashMap<>();
                MemorySegment count = null;
                for (Slot s : slots) {
                    switch (s.kind) {
                        case SIZE, I32 -> args.add(s.value);
                        case REAL -> args.add(f32 ? (Object) (float) (double) (Double) s.value : s.value);
                        case CIN -> {
                            int n = length(s.value);
                            if (n % 2 != 0) {
                                throw new QinfoException(ErrorKind.INVALID_INPUT, s.name,
                                    "a complex array holds re,im pairs, so its length must be even");
                            }
                            args.add(fill(arena, real, s.value, n));
                            args.add((long) (n / 2));
                        }
                        case RIN -> {
                            args.add(fill(arena, real, s.value, length(s.value)));
                            args.add((long) length(s.value));
                        }
                        case I32IN -> {
                            args.add(fill(arena, ValueLayout.JAVA_INT, s.value, length(s.value)));
                            args.add((long) length(s.value));
                        }
                        case SIZEIN -> {
                            int[] a = (int[]) s.value;
                            long[] w = new long[a.length];
                            for (int i = 0; i < a.length; i++) {
                                w[i] = a[i];
                            }
                            args.add(fill(arena, ValueLayout.JAVA_LONG, w, w.length));
                            args.add((long) w.length);
                        }
                        case R3IN -> args.add(fill(arena, real, s.value, length(s.value)));
                        case COUT, ROUT -> {
                            long n = sizes.get(s.name);
                            long per = s.kind == Kind.COUT ? 2 : 1;
                            MemorySegment seg = arena.allocate(n * per * real.byteSize(), 8);
                            outputs.put(s.name, seg);
                            args.add(seg);
                            args.add(n);
                        }
                        case RES -> {
                            MemorySegment seg = arena.allocate(s.entries * real.byteSize(), 8);
                            outputs.put(s.name, seg);
                            args.add(seg);
                        }
                        case CNT -> {
                            count = arena.allocate(8, 8);
                            args.add(count);
                        }
                        default -> throw new IllegalStateException();
                    }
                }
                MemorySegment detail = arena.allocate(DETAIL_SIZE, 8);
                args.add(detail);
                int status;
                try {
                    status = (int) handle.invokeWithArguments(args);
                } catch (RuntimeException | Error e) {
                    throw e;
                } catch (Throwable e) {
                    throw new IllegalStateException(e);
                }
                if (status == 0) {
                    Out out = new Out();
                    for (Slot s : slots) {
                        MemorySegment seg = outputs.get(s.name);
                        if (seg == null) {
                            continue;
                        }
                        long n = seg.byteSize() / real.byteSize();
                        if (f32) {
                            float[] r = new float[(int) n];
                            MemorySegment.copy(seg, real, 0, r, 0, r.length);
                            out.arrays.put(s.name, r);
                        } else {
                            double[] r = new double[(int) n];
                            MemorySegment.copy(seg, real, 0, r, 0, r.length);
                            out.arrays.put(s.name, r);
                        }
                    }
                    if (count != null) {
                        out.count = count.get(ValueLayout.JAVA_LONG, 0);
                    }
                    return out;
                }
                int set = detail.get(ValueLayout.JAVA_INT, SET_AT);
                String field = detail.getString(FIELD_AT);
                long expected = detail.get(ValueLayout.JAVA_LONG, EXPECTED_AT);
                ErrorKind kind = ErrorKind.ofStatus(status);
                Long have = sizes.get(field);
                if (kind == ErrorKind.INVALID_INPUT && have != null && have < MAX_ENTRIES
                    && ((set & 1) != 0 && expected > have || detail.getString(REASON_AT).contains("too short"))) {
                    // the library names the size when it knows it; otherwise the buffer doubles
                    sizes.put(field, (set & 1) != 0 && expected > have ? expected : have * 2);
                    continue;
                }
                throw new QinfoException(kind, status >= 256 ? (status >> 8) - 1 : -1, field,
                    detail.getString(REASON_AT),
                    (set & 1) != 0 ? expected : -1,
                    (set & 2) != 0 ? detail.get(ValueLayout.JAVA_LONG, FOUND_AT) : -1,
                    (set & 4) != 0 ? detail.get(ValueLayout.JAVA_LONG, INDEX_AT) : -1,
                    (set & 8) != 0 ? detail.get(ValueLayout.JAVA_DOUBLE, EXPECTED_VALUE_AT) : Double.NaN,
                    (set & 16) != 0 ? detail.get(ValueLayout.JAVA_DOUBLE, FOUND_VALUE_AT) : Double.NaN);
            }
        }
        throw new QinfoException(ErrorKind.UNKNOWN_ERROR, "", "buffer size did not settle after " + MAX_TRIES + " tries");
    }

    static String version() {
        MethodHandle h = HANDLES.computeIfAbsent("rm_qinfo_version", s -> LINKER.downcallHandle(
            lookup().find(s).orElseThrow(() -> new QinfoException(ErrorKind.LIBRARY_NOT_FOUND, Loader.PROPERTY,
                "symbol " + s + " not found in " + Loader.fileName())),
            FunctionDescriptor.of(ValueLayout.ADDRESS)));
        try {
            MemorySegment p = (MemorySegment) h.invokeWithArguments();
            return p.reinterpret(256).getString(0);
        } catch (RuntimeException | Error e) {
            throw e;
        } catch (Throwable e) {
            throw new IllegalStateException(e);
        }
    }
}
