package studio.lagnome.app;

import java.io.IOException;
import java.io.InputStream;
import java.util.Locale;
import java.util.Set;

/** Device-independent rules for removable-media exports, shared with the host tests. */
final class TransferRules {
    private TransferRules() {}

    // Only the Android external storage provider uses this document-ID convention.
    // SAF IDs from all other providers must be treated as opaque.
    static final String PROVIDER = "com.android.externalstorage.documents";
    static final String MACHINE = "Embf5";
    static final String DESIGNS = "MyDesign";
    static final String TARGET = MACHINE + "/" + DESIGNS;

    static boolean volumeId(String uuid) {
        return uuid != null && uuid.matches("[0-9A-Fa-f][0-9A-Fa-f-]{2,62}[0-9A-Fa-f]");
    }

    static boolean sameName(String expected, String actual) {
        return actual != null && expected.equalsIgnoreCase(actual)
                && actual.chars().allMatch(c -> c < 128);
    }

    /** The root, Embf5, or Embf5/MyDesign. Refuse all other trees, even similar names. */
    static int depth(String uuid, String authority, String id) throws IOException {
        if (!PROVIDER.equals(authority) || !volumeId(uuid) || id == null
                || !id.regionMatches(true, 0, uuid + ":", 0, uuid.length() + 1)) {
            throw new IOException("Choose a folder on the selected removable drive in Android Files.");
        }
        String path = id.substring(uuid.length() + 1);
        if (path.isEmpty()) return 0;
        if (sameName(MACHINE, path)) return 1;
        if (sameName(TARGET, path)) return 2;
        throw new IOException("Choose Embf5/MyDesign on this drive, or select its Embf5 folder.");
    }

    static String childId(String parent, String name) {
        return parent + (parent.endsWith(":") ? "" : "/") + name;
    }

    /** Match the portable 8.3 filename policy of the Rust exporter. */
    static String filename(String suggested) {
        String name = suggested == null ? "" : suggested;
        name = name.substring(Math.max(name.lastIndexOf('/'), name.lastIndexOf('\\')) + 1);
        int dot = name.lastIndexOf('.');
        if (dot >= 0) name = name.substring(0, dot);
        name = name.replaceAll("[^A-Za-z0-9]", "").toUpperCase(Locale.ROOT);
        name = name.substring(0, Math.min(8, name.length()));
        if (name.isEmpty() || name.matches("CON|PRN|AUX|NUL|COM.*|LPT.*")) name = "DESIGN";
        return name + ".JEF";
    }

    static String available(String suggested, Set<String> uppercaseNames) throws IOException {
        String name = filename(suggested);
        if (!uppercaseNames.contains(name)) return name;
        String stem = name.substring(0, name.length() - 4);
        for (int i = 1; i <= 9999; i++) {
            String suffix = String.valueOf(i);
            String candidate = stem.substring(0, Math.min(8 - suffix.length(), stem.length()))
                    + suffix + ".JEF";
            if (!uppercaseNames.contains(candidate)) return candidate;
        }
        throw new IOException("Too many designs share that name. Try another filename.");
    }

    static void verify(InputStream input, byte[] expected) throws IOException {
        String error = "Could not verify the whole file. Check the drive and available space.";
        if (input == null) throw new IOException(error);
        try (InputStream stream = input) {
            byte[] buffer = new byte[8192];
            int pos = 0;
            while (pos < expected.length) {
                int n = stream.read(buffer, 0, Math.min(buffer.length, expected.length - pos));
                if (n <= 0) throw new IOException(error);
                for (int i = 0; i < n; i++) {
                    if (expected[pos++] != buffer[i]) throw new IOException(error);
                }
            }
            if (stream.read() != -1) throw new IOException(error);
        }
    }

    // Only a completely written, synced and checked staging file can become a JEF.
    interface Target {
        void stage(byte[] data) throws IOException;
        InputStream openStaged() throws IOException;
        String publish(String suggested) throws IOException;
        InputStream openFinal() throws IOException;
        void checkMounted() throws IOException;
        void removeTemporary();
    }

    static String transfer(Target target, String suggested, byte[] data) throws IOException {
        if (data == null || data.length == 0) throw new IOException("No stitches to export.");
        target.checkMounted();
        try {
            target.stage(data);
            verify(target.openStaged(), data);
            target.checkMounted();
            String name = target.publish(suggested);
            try {
                verify(target.openFinal(), data);
                target.checkMounted();
            } catch (IOException | RuntimeException error) {
                throw new IOException("Could not verify " + name
                        + ". Do not sew this copy. Reconnect the drive and transfer again.", error);
            }
            return name;
        } finally {
            target.removeTemporary();
        }
    }
}
