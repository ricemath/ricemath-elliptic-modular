package com.ricemath.ellipticmodular;

import java.io.IOException;
import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Set;
import java.util.TreeSet;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Checks that each function of the C header has a Java method or a named reason in java/README.md. */
public final class CoverageTest {
    private static final Set<String> DEFERRED_BATCHES = Set.of(
            "ellipe_batch", "ellipk_batch", "nome_batch", "parameter_from_nome_batch");
    private static final String BATCH_REASON = "the other languages get the batch calls with a later task";

    private CoverageTest() {
    }

    private static boolean deferredBatch(String name, Set<String> names) {
        return DEFERRED_BATCHES.contains(name)
                && names.contains(name.substring(0, name.length() - "_batch".length()));
    }

    private static String camel(String snake) {
        String[] p = snake.split("_");
        StringBuilder b = new StringBuilder(p[0]);
        for (int i = 1; i < p.length; i++) {
            b.append(Character.toUpperCase(p[i].charAt(0))).append(p[i].substring(1));
        }
        return b.toString();
    }

    // C number forms are implemented by each language in its own task.
    private static String deferredForm(String name, Set<String> names) {
        for (String ending : List.of("_ratio", "_i64", "_f32")) {
            if (name.endsWith(ending) && names.contains(name.substring(0, name.length() - ending.length()))
                    && (!ending.equals("_f32") || name.equals("euler_factor_f32") || name.equals("sato_tate_angle_f32"))) {
                return ending.equals("_f32") ? name : "*" + ending;
            }
        }
        return null;
    }

    // Regression: exclusions require a declared base and preserve existing float coverage.
    private static void checkFormExclusions() {
        Set<String> batchBases = Set.of("ellipe", "ellipk", "nome", "parameter_from_nome");
        for (String name : DEFERRED_BATCHES) {
            if (!deferredBatch(name, batchBases) || deferredBatch(name, Set.of())) {
                throw new AssertionError("batch deferral requires a declared scalar: " + name);
            }
        }
        for (String name : List.of("ellipk", "ellipk_f32", "unknown_batch", "ellipk_batch_extra")) {
            if (deferredBatch(name, batchBases)) {
                throw new AssertionError("ordinary function must be checked: " + name);
            }
        }
        Set<String> names = Set.of("ellipk", "euler_factor", "sato_tate_angle");
        for (String name : List.of("ellipk_ratio", "ellipk_i64", "euler_factor_f32", "sato_tate_angle_f32")) {
            if (deferredForm(name, names) == null) {
                throw new AssertionError("number form must be deferred: " + name);
            }
            if (deferredForm(name, Set.of()) != null) {
                throw new AssertionError("orphan form must be checked: " + name);
            }
        }
        for (String name : List.of("ellipk", "ellipk_f32", "ellipk_ratio_extra", "unknown_ratio")) {
            if (deferredForm(name, names) != null) {
                throw new AssertionError("ordinary function must be checked: " + name);
            }
        }
    }

    /**
     * Runs the check.
     *
     * @param args not used
     * @throws IOException when the header or the README cannot be read
     */
    public static void main(String[] args) throws IOException {
        checkFormExclusions();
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
            if (deferredBatch(name, names)) {
                if (!readme.contains("| `" + camel(name) + "` | " + BATCH_REASON + " |")) {
                    failures.add("java/README.md has no batch deferral reason for " + name);
                }
                continue;
            }
            String deferred = deferredForm(name, names);
            if (deferred != null) {
                if (!readme.contains("| `" + deferred + "` | the forms of this language come with its own task |")) {
                    failures.add("java/README.md has no deferral reason for " + name);
                }
                continue;
            }
            boolean f32 = name.endsWith("_f32");
            String base = f32 ? name.substring(0, name.length() - 4) : name;
            String java = camel(base);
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
