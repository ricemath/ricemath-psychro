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

    /** Gives the operating system name of the jar folder: linux, macos or windows. */
    static String platformOs(String osName) {
        String n = osName.toLowerCase(java.util.Locale.ROOT);
        if (n.contains("linux")) {
            return "linux";
        }
        if (n.contains("mac") || n.contains("darwin")) {
            return "macos";
        }
        if (n.contains("win")) {
            return "windows";
        }
        return n.replace(' ', '_');
    }

    /** Gives the architecture name of the jar folder: x86_64 or aarch64. */
    static String platformArch(String osArch) {
        String n = osArch.toLowerCase(java.util.Locale.ROOT);
        if (n.equals("amd64") || n.equals("x86_64") || n.equals("x64")) {
            return "x86_64";
        }
        if (n.equals("aarch64") || n.equals("arm64")) {
            return "aarch64";
        }
        return n;
    }

    /** Gives the jar path of the library of one platform. */
    static String resourcePath(String os, String arch, String file) {
        return "/native/" + os + "-" + arch + "/" + file;
    }

    /**
     * Copies the library of the platform from the jar to a private temporary folder and loads it.
     * Gives null when the class path holds no native folder at all (a plain class folder).
     * Throws when the jar holds native files but none for this platform.
     */
    @SuppressWarnings("restricted")
    static SymbolLookup fromJar(String os, String arch, String file) {
        String resource = resourcePath(os, arch, file);
        try (InputStream in = Library.class.getResourceAsStream(resource)) {
            if (in == null) {
                if (Library.class.getResource("/native/") == null) {
                    return null;
                }
                throw new UnsatisfiedLinkError("the jar holds no C library for the platform " + os + "-" + arch
                        + " (expected " + resource + "). Set the system property " + PROPERTY
                        + " or the environment variable " + ENVIRONMENT + " to the path of " + file);
            }
            Path dir = Files.createTempDirectory("ricemath-psychro-");
            Path tmp = dir.resolve(file);
            tmp.toFile().deleteOnExit();
            dir.toFile().deleteOnExit();
            Files.copy(in, tmp, StandardCopyOption.REPLACE_EXISTING);
            return SymbolLookup.libraryLookup(tmp, Arena.global());
        } catch (IOException e) {
            throw new UnsatisfiedLinkError("cannot unpack " + file + " from the jar: " + e.getMessage());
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
        SymbolLookup packed = fromJar(platformOs(System.getProperty("os.name")),
                platformArch(System.getProperty("os.arch")), file);
        if (packed != null) {
            return packed;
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
