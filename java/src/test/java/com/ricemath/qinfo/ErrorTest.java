package com.ricemath.qinfo;

import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.atomic.AtomicReference;

/** Errors reach Java as one exception; the process goes on; four threads can call at once. */
public final class ErrorTest {
    private ErrorTest() { }

    static void check(boolean ok, String what) {
        if (!ok) {
            throw new AssertionError(what);
        }
    }

    public static void main(String[] args) throws Exception {
        if (args.length > 0 && args[0].equals("missing-platform")) {
            for (String[] alias : new String[][] {
                    {"Linux", "amd64", "linux-x86_64"},
                    {"Mac OS X", "arm64", "macos-aarch64"},
                    {"Windows 11", "AMD64", "windows-x86_64"},
                    {"Darwin", "aarch64", "macos-aarch64"}}) {
                System.setProperty("os.name", alias[0]);
                System.setProperty("os.arch", alias[1]);
                check(Loader.platform().equals(alias[2]), "platform alias " + alias[0]);
            }
            System.setProperty("os.name", "AbsentOS");
            System.setProperty("os.arch", "missing-cpu");
            try {
                Loader.find();
                throw new AssertionError("unsupported platform must fail");
            } catch (QinfoException e) {
                check(e.kind() == ErrorKind.LIBRARY_NOT_FOUND, "missing library kind");
                check(e.getMessage().contains("absentos-missing-cpu"), "platform in error: " + e);
                check(e.getMessage().contains(Loader.PROPERTY), "property in error: " + e);
            }
            System.out.println("missing-platform ok");
            return;
        }
        double[] mixed = {0.5, 0, 0, 0, 0, 0, 0.5, 0};
        check(Qinfo.purity(2, mixed) == 0.5, "purity of the mixed qubit");
        if (System.getProperty(Loader.PROPERTY) == null && System.getenv(Loader.ENVIRONMENT) == null) {
            try (var paths = java.nio.file.Files.list(java.nio.file.Path.of(System.getProperty("java.io.tmpdir")))) {
                var directories = paths.filter(p -> p.getFileName().toString().startsWith("ricemath-qinfo-"))
                    .filter(java.nio.file.Files::isDirectory).toList();
                check(!directories.isEmpty(), "bundled library was extracted into its private directory");
                for (var directory : directories) {
                    if (java.nio.file.Files.getFileStore(directory).supportsFileAttributeView("posix")) {
                        var permissions = java.nio.file.Files.getPosixFilePermissions(directory);
                        check(permissions.stream().allMatch(p -> p.name().startsWith("OWNER_")),
                            "extraction directory is private");
                    }
                }
            }
        }

        try {
            Qinfo.purity(2, new double[] {1, 0});
            check(false, "a short matrix must fail");
        } catch (QinfoException e) {
            check(e.kind() == ErrorKind.INVALID_INPUT, "kind " + e.kind());
            check(!e.field().isEmpty(), "the exception names the input");
            check(e.position() >= 0, "the position is set");
        }
        try {
            Qinfo.purity(2, new double[] {1, 0, 0});
            check(false, "an odd length must fail");
        } catch (QinfoException e) {
            check(e.kind() == ErrorKind.INVALID_INPUT, "odd length kind");
        }
        check(Qinfo.purity(2, mixed) == 0.5, "the process goes on after an error");
        check(Qinfo.purity(1, new float[] {1f, 0f}) == 1.0f, "float form");

        AtomicReference<Throwable> failure = new AtomicReference<>();
        List<Thread> threads = new ArrayList<>();
        for (int t = 0; t < 4; t++) {
            Thread thread = new Thread(() -> {
                try {
                    for (int i = 0; i < 500; i++) {
                        check(Qinfo.purity(2, mixed) == 0.5, "purity in a thread");
                        check(Qinfo.vonNeumannEntropy(2, mixed) > 0.99, "entropy in a thread");
                    }
                } catch (Throwable e) {
                    failure.set(e);
                }
            });
            threads.add(thread);
            thread.start();
        }
        for (Thread thread : threads) {
            thread.join();
        }
        check(failure.get() == null, "4 threads: " + failure.get());
        System.out.println("ErrorTest ok");
    }
}
