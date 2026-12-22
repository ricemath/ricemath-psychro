package com.ricemath.psychro;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.Linker;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;

/** Finds the C library: the property, the environment variable, the jar, then the system path. */
final class Library {
    static final String PROPERTY = "ricemath.psychro.lib";
    static final String ENVIRONMENT = "RICEMATH_PSYCHRO_LIB";
    static final String NAME = "ricemath_psychro_capi";

    private static final SymbolLookup LOOKUP = open();

    private Library() {
    }

    static Linker linker() {
        return Linker.nativeLinker();
    }

    static MemorySegment find(String symbol) {
        return LOOKUP.find(symbol).orElseThrow(
                () -> new UnsatisfiedLinkError("the C library has no function " + symbol));
    }

    @SuppressWarnings("restricted")
    private static SymbolLookup named(Path path, String file) {
        try {
            return SymbolLookup.libraryLookup(path, Arena.global());
        } catch (IllegalArgumentException e) {
            throw new UnsatisfiedLinkError("cannot load " + path + ". The system property " + PROPERTY
                    + " or the environment variable " + ENVIRONMENT + " must name the file " + file);
        }
    }

    @SuppressWarnings("restricted")
    private static SymbolLookup open() {
        String file = System.mapLibraryName(NAME);
        String path = System.getProperty(PROPERTY);
        if (path != null && !path.isEmpty()) {
            return named(Path.of(path), file);
        }
        path = System.getenv(ENVIRONMENT);
        if (path != null && !path.isEmpty()) {
            return named(Path.of(path), file);
        }
        try (InputStream in = Library.class.getResourceAsStream("native/" + file)) {
            if (in != null) {
                Path tmp = Files.createTempFile("ricemath-psychro-", "-" + file);
                tmp.toFile().deleteOnExit();
                Files.copy(in, tmp, StandardCopyOption.REPLACE_EXISTING);
                return SymbolLookup.libraryLookup(tmp, Arena.global());
            }
        } catch (IOException e) {
            throw new UnsatisfiedLinkError("cannot unpack " + file + " from the jar: " + e.getMessage());
        }
        try {
            return SymbolLookup.libraryLookup(file, Arena.global());
        } catch (IllegalArgumentException e) {
            throw new UnsatisfiedLinkError("cannot find the C library " + file + ". Set the system property "
                    + PROPERTY + " or the environment variable " + ENVIRONMENT + " to the path of " + file
                    + ", or put " + file + " on the system library path.");
        }
    }
}
