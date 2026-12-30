package com.ricemath.qinfo;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.SymbolLookup;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.util.Locale;

/** Finds the native library once. */
final class Loader {
    static final String PROPERTY = "ricemath.qinfo.lib";
    static final String ENVIRONMENT = "RICEMATH_QINFO_LIB";
    static final String BASE = "ricemath_qinfo_capi";

    private Loader() { }

    static String platform() {
        String os = System.getProperty("os.name", "unknown").toLowerCase(Locale.ROOT);
        String arch = System.getProperty("os.arch", "unknown").toLowerCase(Locale.ROOT);
        if (os.startsWith("windows")) { os = "windows"; }
        else if (os.startsWith("mac") || os.equals("darwin")) { os = "macos"; }
        else if (os.startsWith("linux")) { os = "linux"; }
        arch = switch (arch) {
            case "amd64", "x86_64" -> "x86_64";
            case "arm64", "aarch64" -> "aarch64";
            default -> arch;
        };
        return os + "-" + arch;
    }

    static String fileName() {
        return System.mapLibraryName(BASE);
    }

    static SymbolLookup find() {
        String path = System.getProperty(PROPERTY);
        if (path == null || path.isEmpty()) {
            path = System.getenv(ENVIRONMENT);
        }
        String platform = platform();
        try {
            if (path != null && !path.isEmpty()) {
                return SymbolLookup.libraryLookup(Path.of(path), Arena.global());
            }
            String resource = "/native/" + platform + "/" + fileName();
            try (InputStream in = Loader.class.getResourceAsStream(resource)) {
                if (in == null) {
                    throw new IOException("jar has no resource " + resource);
                }
                // createTempDirectory uses owner-only permissions on POSIX systems.
                Path directory = Files.createTempDirectory("ricemath-qinfo-");
                Path file = directory.resolve(fileName());
                Arena arena = Arena.ofShared();
                try {
                    Files.copy(in, file, StandardCopyOption.REPLACE_EXISTING);
                    SymbolLookup lookup = SymbolLookup.libraryLookup(file, arena);
                    Runtime.getRuntime().addShutdownHook(new Thread(() -> {
                        arena.close(); // Unload first: Windows cannot remove an open DLL.
                        clean(file, directory);
                    }, "ricemath-qinfo-cleanup"));
                    return lookup;
                } catch (IOException | RuntimeException | UnsatisfiedLinkError e) {
                    arena.close();
                    clean(file, directory);
                    throw e;
                }
            }
        } catch (IOException | IllegalArgumentException | UnsatisfiedLinkError e) {
            QinfoException failure = new QinfoException(ErrorKind.LIBRARY_NOT_FOUND, PROPERTY,
                "native library for " + platform + " could not be loaded: set the system property "
                + PROPERTY + " or the environment variable " + ENVIRONMENT + " to the file " + fileName());
            failure.initCause(e);
            throw failure;
        }
    }

    private static void clean(Path file, Path directory) {
        try {
            Files.deleteIfExists(file);
            Files.deleteIfExists(directory);
        } catch (IOException e) {
            // Retry at VM exit if a transient file lock prevents immediate removal.
            directory.toFile().deleteOnExit();
            file.toFile().deleteOnExit();
        }
    }
}
