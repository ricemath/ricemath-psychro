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
import java.util.Locale;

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
        String osName = System.getProperty("os.name").toLowerCase(Locale.ROOT);
        String os = osName.contains("mac") || osName.contains("darwin") ? "macos"
                : osName.contains("win") ? "windows" : osName.contains("linux") ? "linux" : osName;
        String archName = System.getProperty("os.arch").toLowerCase(Locale.ROOT);
        String arch = switch (archName) {
            case "amd64", "x86_64" -> "x86_64";
            case "arm64", "aarch64" -> "aarch64";
            default -> archName;
        };
        String platform = os + "-" + arch;
        String resource = "/native/" + platform + "/" + file;
        if ((os.equals("linux") || os.equals("macos") || os.equals("windows"))
                && (arch.equals("x86_64") || arch.equals("aarch64"))) {
            try (InputStream in = Library.class.getResourceAsStream(resource)) {
                if (in != null) {
                    return unpack(in, file, platform);
                }
            } catch (IOException e) {
                throw new UnsatisfiedLinkError("cannot unpack " + resource + ": " + e.getMessage()
                        + ". Set the system property " + PROPERTY + " to a C library file.");
            }
        }
        try {
            return SymbolLookup.libraryLookup(file, Arena.global());
        } catch (IllegalArgumentException | UnsatisfiedLinkError e) {
            throw new UnsatisfiedLinkError("no bundled C library for " + platform + " (" + resource
                    + "). Set the system property " + PROPERTY + " or the environment variable "
                    + ENVIRONMENT + " to the path of " + file + ".");
        }
    }

    @SuppressWarnings("restricted")
    private static SymbolLookup unpack(InputStream in, String file, String platform) throws IOException {
        // createTempDirectory gives this process a private directory (0700 on POSIX).
        Path directory = Files.createTempDirectory("ricemath-psychro-");
        Path library = directory.resolve(file);
        Arena arena = Arena.ofShared();
        try {
            Files.copy(in, library, StandardCopyOption.REPLACE_EXISTING);
            SymbolLookup lookup = SymbolLookup.libraryLookup(library, arena);
            Runtime.getRuntime().addShutdownHook(new Thread(() -> {
                // Windows allows deletion only after the DLL has been unloaded.
                arena.close();
                cleanup(library, directory);
            }, "ricemath-psychro-cleanup"));
            return lookup;
        } catch (IOException | RuntimeException | UnsatisfiedLinkError e) {
            arena.close();
            cleanup(library, directory);
            throw new UnsatisfiedLinkError("cannot load bundled C library for " + platform + ": "
                    + e.getMessage() + ". Set the system property " + PROPERTY + " to a C library file.");
        }
    }

    private static void cleanup(Path library, Path directory) {
        try {
            Files.deleteIfExists(library);
            Files.deleteIfExists(directory);
        } catch (IOException e) {
            // Retry at VM exit if another process briefly holds a file handle.
            directory.toFile().deleteOnExit();
            library.toFile().deleteOnExit();
        }
    }
}
