package com.ricemath.psychro;

/** Checks the platform names and the error for a platform that the jar does not hold. */
public final class LoaderTest {
    private LoaderTest() {
    }

    private static void check(boolean ok, String what) {
        if (!ok) {
            throw new AssertionError(what);
        }
        System.out.println("ok " + what);
    }

    /**
     * Runs the checks.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        check(Library.platformOs("Linux").equals("linux"), "os linux");
        check(Library.platformOs("Mac OS X").equals("macos"), "os macos");
        check(Library.platformOs("Windows 11").equals("windows"), "os windows");
        check(Library.platformArch("amd64").equals("x86_64"), "arch amd64");
        check(Library.platformArch("arm64").equals("aarch64"), "arch arm64");
        check(Library.resourcePath("linux", "x86_64", "a.so").equals("/native/linux-x86_64/a.so"), "path");
        if (Library.class.getResource("/native/") != null) {
            try {
                Library.fromJar("plan9", "mips", "x.so");
                check(false, "missing platform throws");
            } catch (UnsatisfiedLinkError e) {
                check(e.getMessage().contains("plan9-mips") && e.getMessage().contains(Library.PROPERTY),
                        "error names the platform and the property");
            }
        }
    }
}
