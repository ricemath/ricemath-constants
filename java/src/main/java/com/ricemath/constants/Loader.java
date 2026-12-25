package com.ricemath.constants;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.SymbolLookup;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.util.Locale;

/** Finds the C library. */
final class Loader {
    static final String PROPERTY = "ricemath.constants.lib";
    static final String ENVIRONMENT = "RICEMATH_CONSTANTS_LIB";

    private Loader() { }

    static String fileName() {
        String os = System.getProperty("os.name", "").toLowerCase(Locale.ROOT);
        if (os.contains("win")) {
            return "ricemath_constants_capi.dll";
        }
        if (os.contains("mac")) {
            return "libricemath_constants_capi.dylib";
        }
        return "libricemath_constants_capi.so";
    }

    @SuppressWarnings("restricted") // native access is the purpose of this class; the user enables it
    static SymbolLookup lookup() {
        String fromProperty = System.getProperty(PROPERTY);
        if (fromProperty != null && !fromProperty.isEmpty()) {
            return open(Path.of(fromProperty), "the file named by the property " + PROPERTY);
        }
        String fromEnvironment = System.getenv(ENVIRONMENT);
        if (fromEnvironment != null && !fromEnvironment.isEmpty()) {
            return open(Path.of(fromEnvironment), "the file named by the variable " + ENVIRONMENT);
        }
        Path packed = unpack();
        if (packed != null) {
            return open(packed, "the library packed in the jar");
        }
        try {
            return SymbolLookup.libraryLookup(fileName(), Arena.global());
        } catch (IllegalArgumentException e) {
            throw missing("the library was not found in the jar or on the system library path");
        }
    }

    private static Path unpack() {
        String os = System.getProperty("os.name", "").toLowerCase(Locale.ROOT).replace(" ", "");
        String arch = System.getProperty("os.arch", "");
        String resource = "/native/" + os + "-" + arch + "/" + fileName();
        try (InputStream in = Loader.class.getResourceAsStream(resource)) {
            if (in == null) {
                return null;
            }
            Path dir = Files.createTempDirectory("ricemath-constants");
            Path file = dir.resolve(fileName());
            Files.copy(in, file, StandardCopyOption.REPLACE_EXISTING);
            file.toFile().deleteOnExit();
            dir.toFile().deleteOnExit();
            return file;
        } catch (IOException e) {
            return null;
        }
    }

    @SuppressWarnings("restricted") // same reason as lookup()
    private static SymbolLookup open(Path path, String what) {
        try {
            return SymbolLookup.libraryLookup(path, Arena.global());
        } catch (IllegalArgumentException | UnsatisfiedLinkError e) {
            throw missing(what + " ('" + path + "') could not be loaded");
        }
    }

    private static UnsatisfiedLinkError missing(String why) {
        return new UnsatisfiedLinkError("Cannot load the C library of com.ricemath.constants: " + why
            + ". Set the system property " + PROPERTY + " or the environment variable " + ENVIRONMENT
            + " to the path of the file " + fileName() + ".");
    }
}
