package com.ricemath.qinfo;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.SymbolLookup;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;

/** Finds the native library once. */
final class Loader {
    static final String PROPERTY = "ricemath.qinfo.lib";
    static final String ENVIRONMENT = "RICEMATH_QINFO_LIB";
    static final String BASE = "ricemath_qinfo_capi";

    private Loader() { }

    static String fileName() {
        return System.mapLibraryName(BASE);
    }

    static SymbolLookup find() {
        String path = System.getProperty(PROPERTY);
        if (path == null || path.isEmpty()) {
            path = System.getenv(ENVIRONMENT);
        }
        try {
            if (path != null && !path.isEmpty()) {
                return SymbolLookup.libraryLookup(Path.of(path), Arena.global());
            }
            String resource = "/native/" + fileName();
            try (InputStream in = Loader.class.getResourceAsStream(resource)) {
                if (in != null) {
                    Path file = Files.createTempFile("ricemath-qinfo-", "-" + fileName());
                    file.toFile().deleteOnExit();
                    Files.copy(in, file, StandardCopyOption.REPLACE_EXISTING);
                    return SymbolLookup.libraryLookup(file, Arena.global());
                }
            }
            return SymbolLookup.libraryLookup(fileName(), Arena.global());
        } catch (IOException | IllegalArgumentException e) {
            throw new QinfoException(ErrorKind.LIBRARY_NOT_FOUND, PROPERTY,
                "native library not found: set the system property " + PROPERTY
                + " or the environment variable " + ENVIRONMENT + " to the file " + fileName());
        }
    }
}
