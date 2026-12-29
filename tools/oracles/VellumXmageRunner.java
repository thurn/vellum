package org.mage.test.vellum;

import java.io.IOException;
import java.net.URL;
import java.net.URLClassLoader;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.Paths;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import org.junit.runner.Description;
import org.junit.runner.JUnitCore;
import org.junit.runner.notification.Failure;
import org.junit.runner.notification.RunListener;

/**
 * Runs exported Vellum XMage JUnit 4 test classes directly without Maven or Surefire and writes
 * a JSON object mapping {@code "<SimpleClassName>.<methodName>"} to {@code null} (pass) or the
 * first line of the failure message (capped at 300 characters). Exploration receives the
 * complete message with its failure kind so it can group script faults before clipping.
 */
public final class VellumXmageRunner {
    private static final int MESSAGE_LIMIT = 300;

    private VellumXmageRunner() {}

    /** Marks assertions about the game state, which can fail just as a scripted command can. */
    static void checkpoint(Runnable assertion) {
        try {
            assertion.run();
        } catch (AssertionError mismatch) {
            throw new AssertionError("[disagreement] " + mismatch.getMessage(), mismatch);
        }
    }

    private static String classify(Throwable failure, String message) {
        if (message.startsWith("[disagreement] ")) {
            return message;
        }
        if (failure instanceof AssertionError || invalidScriptArgument(failure)) {
            return "[script] " + message;
        }
        return "[crash] " + message;
    }

    private static boolean invalidScriptArgument(Throwable failure) {
        if (!(failure instanceof IllegalArgumentException)) {
            return false;
        }
        StackTraceElement[] stack = failure.getStackTrace();
        if (stack.length == 0) {
            return false;
        }
        // XMage's test API rejects a missing card or choice with IllegalArgumentException.
        String owner = stack[0].getClassName();
        return owner.equals("org.mage.test.player.TestPlayer")
                || owner.equals("org.mage.test.serverside.base.impl.CardTestPlayerAPIImpl");
    }

    public static void main(String[] args) throws Exception {
        if (args.length < 2) {
            System.err.println(
                "usage: VellumXmageRunner <results.json> <classes.txt> [<class directory>...]");
            System.exit(2);
        }
        // The test classes come from directories that are not on the class path: a class-data
        // sharing archive cannot be made while the class path holds a non-empty directory, and
        // the directories differ from run to run.
        URL[] roots = new URL[args.length - 2];
        for (int i = 2; i < args.length; i++) {
            roots[i - 2] = Paths.get(args[i]).toUri().toURL();
        }
        // The exported tests call package-private members of VellumScenarioTest, and two classes
        // of one package share those members only when one class loader defined both. So this
        // loader defines every class of the package itself (the first directory is the base
        // classes) and asks its parent only for the rest.
        ClassLoader loader =
            new URLClassLoader(roots, VellumXmageRunner.class.getClassLoader()) {
                @Override
                protected Class<?> loadClass(String name, boolean resolve)
                        throws ClassNotFoundException {
                    synchronized (getClassLoadingLock(name)) {
                        if (name.startsWith("org.mage.test.vellum.")) {
                            Class<?> found = findLoadedClass(name);
                            if (found == null) {
                                try {
                                    found = findClass(name);
                                } catch (ClassNotFoundException e) {
                                    return super.loadClass(name, resolve);
                                }
                            }
                            if (resolve) {
                                resolveClass(found);
                            }
                            return found;
                        }
                        return super.loadClass(name, resolve);
                    }
                }
            };
        Thread.currentThread().setContextClassLoader(loader);
        Path resultsPath = Paths.get(args[0]);
        List<String> names = Files.readAllLines(Paths.get(args[1]), StandardCharsets.UTF_8);
        List<Class<?>> classes = new ArrayList<>();
        for (String raw : names) {
            String name = raw.trim();
            if (!name.isEmpty()) {
                classes.add(Class.forName(name, true, loader));
            }
        }

        final Map<String, String> outcomes = new LinkedHashMap<>();
        JUnitCore core = new JUnitCore();
        boolean classifyFailures = Boolean.getBoolean("vellum.classifyFailures");
        core.addListener(
            new RunListener() {
                @Override
                public void testStarted(Description description) {
                    String key = testKey(description);
                    if (key != null) {
                        outcomes.put(key, null);
                    }
                }

                @Override
                public void testFailure(Failure failure) {
                    recordFailure(failure.getDescription(), failure);
                }

                @Override
                public void testAssumptionFailure(Failure failure) {
                    recordFailure(failure.getDescription(), failure);
                }

                @Override
                public void testIgnored(Description description) {
                    String key = testKey(description);
                    if (key != null) {
                        outcomes.put(key, "skipped");
                    }
                }

                private void recordFailure(Description description, Failure failure) {
                    String key = testKey(description);
                    if (key == null) {
                        return;
                    }
                    if (outcomes.get(key) != null) {
                        return;
                    }
                    String text = failure.getMessage();
                    if (text != null) {
                        text = text.trim();
                    }
                    String message;
                    if (text != null && !text.isEmpty() && classifyFailures) {
                        message = text;
                    } else if (text != null && !text.isEmpty()) {
                        int nl = text.indexOf('\n');
                        String first = nl >= 0 ? text.substring(0, nl).trim() : text;
                        if (first.endsWith("\r")) {
                            first = first.substring(0, first.length() - 1);
                        }
                        message =
                            first.length() > MESSAGE_LIMIT
                                ? first.substring(0, MESSAGE_LIMIT)
                                : first;
                    } else if (failure.getException() != null) {
                        message = failure.getException().getClass().getSimpleName();
                    } else {
                        message = "failure";
                    }
                    outcomes.put(key, classifyFailures
                            ? classify(failure.getException(), message)
                            : message);
                }
            }
        );

        core.run(classes.toArray(new Class<?>[0]));
        writeJson(resultsPath, outcomes);
    }

    private static String testKey(Description description) {
        String method = description.getMethodName();
        Class<?> testClass = description.getTestClass();
        if (method == null || testClass == null) {
            return null;
        }
        return testClass.getSimpleName() + "." + method;
    }

    private static void writeJson(Path path, Map<String, String> outcomes) throws IOException {
        StringBuilder sb = new StringBuilder();
        sb.append("{\n");
        int i = 0;
        for (Map.Entry<String, String> entry : outcomes.entrySet()) {
            if (i++ > 0) {
                sb.append(",\n");
            }
            sb.append("  ");
            appendJsonString(sb, entry.getKey());
            sb.append(": ");
            if (entry.getValue() == null) {
                sb.append("null");
            } else {
                appendJsonString(sb, entry.getValue());
            }
        }
        sb.append("\n}\n");
        Files.write(path, sb.toString().getBytes(StandardCharsets.UTF_8));
    }

    private static void appendJsonString(StringBuilder sb, String value) {
        sb.append('"');
        for (int i = 0; i < value.length(); i++) {
            char c = value.charAt(i);
            switch (c) {
                case '"':
                    sb.append("\\\"");
                    break;
                case '\\':
                    sb.append("\\\\");
                    break;
                case '\b':
                    sb.append("\\b");
                    break;
                case '\f':
                    sb.append("\\f");
                    break;
                case '\n':
                    sb.append("\\n");
                    break;
                case '\r':
                    sb.append("\\r");
                    break;
                case '\t':
                    sb.append("\\t");
                    break;
                default:
                    if (c < 0x20) {
                        sb.append(String.format("\\u%04x", (int) c));
                    } else {
                        sb.append(c);
                    }
            }
        }
        sb.append('"');
    }
}
