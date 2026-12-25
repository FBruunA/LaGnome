package studio.lagnome.app;

import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.Paths;

/** Host-JVM smoke test against the same Engine.java that ships in the APK.
 * Run with a fresh temporary directory as the sole argument. */
public final class JniSmoke {
    private static String expect(String response, String... fragments) {
        for (String fragment : fragments) {
            if (response == null || !response.contains(fragment)) {
                throw new AssertionError("Missing " + fragment);
            }
        }
        return response;
    }

    public static void main(String[] args) throws Exception {
        Path dir = Paths.get(args[0]);
        Path project = dir.resolve("Blå blomst 🪡.loom");
        Path backup = dir.resolve("Recovery.loom");
        Path jef = dir.resolve("FLOWERS.JEF");
        for (Path file : new Path[] {project, backup, jef}) {
            if (Files.exists(file)) throw new IllegalArgumentException("Use an empty test directory");
        }
        expect(Engine.run(null, null), "\"type\":\"error\"");
        expect(Engine.run("{\"type\":\"ready\"}", null), "\"type\":\"init\"");
        expect(Engine.run("{\"type\":\"demo\"}", null), "Luna moth.svg", "data:image/png;base64,");
        expect(Engine.run("{\"type\":\"slice\",\"id\":82,\"settings\":{}}", null),
               "\"type\":\"plan\"", "\"id\":82", "\"invalid\":null");
        expect(Engine.run("{\"type\":\"save\",\"settings\":{}}", project.toString()),
               "\"staged\":true", "Luna moth.loom");
        expect(Engine.run("{\"type\":\"snapshot\",\"settings\":{}}", backup.toString()),
               "\"staged\":true", "\"saved\":false");
        expect(Engine.run("{\"type\":\"savedAs\"}", project.getFileName().toString()),
               "\"saved\":true", "Blå blomst 🪡.loom");
        expect(Engine.run("{\"type\":\"open\"}", project.toString()), "Blå blomst 🪡.loom");
        expect(Engine.run("{\"type\":\"export\",\"settings\":{}}", jef.toString()),
               "\"staged\":true", "BLBLOMST.JEF");
        if (Files.size(jef) < 128 || Files.size(backup) != Files.size(project)) {
            throw new AssertionError("Unexpected staged data");
        }
        expect(Engine.run("{\"type\":\"close\"}", null), "\"type\":\"cancel\"");
        System.out.println("JNI smoke passed with " + Files.size(jef) + " JEF bytes");
    }
}
