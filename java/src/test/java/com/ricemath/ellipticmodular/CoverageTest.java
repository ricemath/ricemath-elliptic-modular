package com.ricemath.ellipticmodular;

import java.io.IOException;
import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.TreeSet;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Checks that each function of the C header has a Java method or a named reason in java/README.md. */
public final class CoverageTest {
    /** Functions with no public Java method, and the reason. The README names each one. */
    private static final Map<String, String> EXCEPTIONS = Map.of(
            "error_kind", "the kind of a status code is read inside the binding and given as ErrorKind",
            "error_kind_name", "the binding gives the kind as the enum ErrorKind, so no text lookup is needed");

    private CoverageTest() {
    }

    private static String camel(String snake) {
        String[] p = snake.split("_");
        StringBuilder b = new StringBuilder(p[0]);
        for (int i = 1; i < p.length; i++) {
            b.append(Character.toUpperCase(p[i].charAt(0))).append(p[i].substring(1));
        }
        return b.toString();
    }

    /**
     * Runs the check.
     *
     * @param args not used
     * @throws IOException when the header or the README cannot be read
     */
    public static void main(String[] args) throws IOException {
        String header = Files.readString(Path.of(System.getProperty("ricemath.header", "capi/include/ricemath_elliptic.h")));
        String readme = Files.readString(Path.of(System.getProperty("ricemath.readme", "java/README.md")));
        Matcher m = Pattern.compile("(?m)^[A-Za-z_0-9 *]*?\\b(rm_elliptic_\\w+)\\(").matcher(header);
        TreeSet<String> names = new TreeSet<>();
        while (m.find()) {
            names.add(m.group(1).substring("rm_elliptic_".length()));
        }
        List<String> failures = new ArrayList<>();
        if (names.size() < 100) {
            failures.add("the header parse found only " + names.size() + " functions");
        }
        for (String name : names) {
            boolean f32 = name.endsWith("_f32");
            String base = f32 ? name.substring(0, name.length() - 4) : name;
            String java = camel(base);
            if (EXCEPTIONS.containsKey(name)) {
                if (!readme.contains("`" + name + "`")) {
                    failures.add("java/README.md does not name the function " + name + " that has no Java method");
                }
                continue;
            }
            boolean found = false;
            for (Method method : Elliptic.class.getMethods()) {
                if (!method.getName().equals(java) || !Modifier.isStatic(method.getModifiers())) {
                    continue;
                }
                boolean single = method.getReturnType() == float.class || method.getReturnType().getSimpleName().endsWith("F32");
                found |= single == f32;
            }
            if (!found) {
                failures.add("no Java method " + java + (f32 ? " in single precision" : "") + " for " + name);
            }
            if (!f32 && !readme.contains("### " + java)) {
                failures.add("java/README.md has no section for " + java);
            }
        }
        if (!failures.isEmpty()) {
            failures.forEach(System.err::println);
            System.err.println("CoverageTest FAILED");
            System.exit(1);
        }
        System.out.println("CoverageTest ok: " + names.size() + " functions");
    }
}
