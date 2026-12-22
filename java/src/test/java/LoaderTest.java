import com.ricemath.psychro.Psychro;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.attribute.PosixFilePermissions;
import java.util.ArrayList;
import java.util.List;

/** Checks jar extraction, private permissions, shutdown cleanup and missing-platform errors. */
public final class LoaderTest {
    private LoaderTest() {
    }

    public static void main(String[] args) throws Exception {
        if (args.length > 0) {
            if (args[0].equals("missing")) {
                System.setProperty("os.arch", "missing-arch");
                try {
                    Psychro.version();
                    throw new AssertionError("missing platform loaded");
                } catch (UnsatisfiedLinkError e) {
                    if (!e.getMessage().contains("missing-arch")
                            || !e.getMessage().contains("ricemath.psychro.lib")) {
                        throw new AssertionError(e);
                    }
                }
            } else {
                if (args[0].equals("alias")) {
                    String arch = System.getProperty("os.arch");
                    System.setProperty("os.arch", arch.equals("aarch64") || arch.equals("arm64")
                            ? "arm64" : "amd64");
                }
                System.out.println(Psychro.version());
                Path root = Path.of(System.getProperty("java.io.tmpdir"));
                try (var folders = Files.list(root)) {
                    List<Path> paths = folders.toList();
                    if (paths.size() != 1 || !Files.isDirectory(paths.getFirst())) {
                        throw new AssertionError("expected one private extraction directory");
                    }
                    Path directory = paths.getFirst();
                    if (Files.getFileStore(directory).supportsFileAttributeView("posix")
                            && !Files.getPosixFilePermissions(directory).equals(
                                    PosixFilePermissions.fromString("rwx------"))) {
                        throw new AssertionError("extraction directory is not private");
                    }
                    try (var files = Files.list(directory)) {
                        if (files.count() != 1) {
                            throw new AssertionError("expected one extracted library");
                        }
                    }
                }
            }
            return;
        }
        // Given a bundled jar, each fresh JVM must extract privately and remove its files on exit.
        Path root = Files.createTempDirectory("psychro-loader-test-");
        try {
            for (String mode : List.of("bundled", "alias", "missing")) {
                List<String> command = new ArrayList<>(List.of(
                        Path.of(System.getProperty("java.home"), "bin", "java").toString(),
                        "--enable-native-access=ALL-UNNAMED", "-Djava.library.path=",
                        "-Djava.io.tmpdir=" + root, "-cp", System.getProperty("java.class.path"),
                        "LoaderTest", mode));
                ProcessBuilder builder = new ProcessBuilder(command).inheritIO();
                for (String variable : List.of("RICEMATH_PSYCHRO_LIB", "LD_LIBRARY_PATH",
                        "DYLD_LIBRARY_PATH", "JAVA_TOOL_OPTIONS", "JDK_JAVA_OPTIONS", "_JAVA_OPTIONS")) {
                    builder.environment().remove(variable);
                }
                Process process = builder.start();
                if (!process.waitFor(10, java.util.concurrent.TimeUnit.SECONDS)) {
                    process.destroyForcibly();
                    throw new AssertionError("loader child timed out: " + mode);
                }
                if (process.exitValue() != 0) {
                    throw new AssertionError("loader child failed: " + mode);
                }
                try (var files = Files.list(root)) {
                    if (files.findAny().isPresent()) {
                        throw new AssertionError("extracted files remain after exit");
                    }
                }
            }
        } finally {
            Files.delete(root);
        }
        System.out.println("jar loader: bundled, private, cleanup, missing platform PASS");
    }
}
