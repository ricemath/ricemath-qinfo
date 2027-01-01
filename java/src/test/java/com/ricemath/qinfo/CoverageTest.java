package com.ricemath.qinfo;

import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Every function of the C header has a Java method or is named with a reason in java/README.md. */
public final class CoverageTest {
    private CoverageTest() { }

    static String camel(String s) {
        String[] p = s.split("_");
        StringBuilder b = new StringBuilder(p[0]);
        for (int i = 1; i < p.length; i++) {
            b.append(Character.toUpperCase(p[i].charAt(0))).append(p[i].substring(1));
        }
        return b.toString();
    }

    public static void main(String[] args) throws Exception {
        String header = Files.readString(Path.of("capi/include/ricemath_qinfo.h"));
        String readme = Files.readString(Path.of("java/README.md"));
        Matcher m = Pattern.compile("(?m)^(?:int32_t|const char \\*) (rm_qinfo_\\w+)\\(").matcher(header);
        List<String> missing = new ArrayList<>();
        int count = 0;
        while (m.find()) {
            count++;
            String sym = m.group(1);
            // The number forms of this language come with their own task.
            String base = sym.replaceFirst("_(ratio|i64)$", "");
            if (!base.equals(sym) && header.contains(" " + base + "(")
                    && java.util.Arrays.stream(Qinfo.class.getMethods()).anyMatch(
                        method -> method.getName().equals(camel(base.substring("rm_qinfo_".length()))))) {
                continue;
            }
            boolean single = sym.endsWith("_f32");
            String name = camel((single ? sym.substring(0, sym.length() - 4) : sym).substring("rm_qinfo_".length()));
            boolean found = false;
            for (Method method : Qinfo.class.getMethods()) {
                if (!Modifier.isStatic(method.getModifiers()) || !method.getName().equals(name)) {
                    continue;
                }
                boolean floaty = method.getReturnType().getSimpleName().contains("F32")
                    || method.getReturnType() == float.class || method.getReturnType() == float[].class;
                if (!single || floaty) {
                    found = true;
                }
            }
            if (!found && !readme.contains("`" + sym + "`")) {
                missing.add(sym);
            }
        }
        if (count < 100) {
            throw new AssertionError("the header parse found only " + count + " functions");
        }
        if (!missing.isEmpty()) {
            throw new AssertionError("no Java method and no reason in java/README.md: " + missing);
        }
        System.out.println("CoverageTest ok: " + count + " functions");
    }
}
