package studio.lagnome.app;

import java.io.ByteArrayInputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.nio.charset.StandardCharsets;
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
    static final int FILE_LIMIT = 96 * 1024 * 1024;
    static final int BOOK_LIMIT = 512 * 1024 * 1024;
    private static final int BLOCK = 32768;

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

    /** Android display names are untrusted metadata. Retain the extension, even on long names. */
    static String safeName(String label) {
        String name = label == null ? "" : label.replaceAll("[/\\\\\\p{Cntrl}\\p{Cf}]", "_").trim();
        if (name.codePointCount(0, name.length()) > 100)
            name = name.substring(name.offsetByCodePoints(name.length(), -100));
        while (name.getBytes(StandardCharsets.UTF_8).length > 210)
            name = name.substring(name.offsetByCodePoints(0, 1));
        if (name.startsWith(".")) name = "_" + name;
        return name.isEmpty() ? "Picture.png" : name;
    }

    /** Some photo providers omit DISPLAY_NAME or return an ID without its extension. */
    static String artworkName(String label, String mime) {
        String name = label == null || label.trim().isEmpty() ? "Picture" : safeName(label);
        if (name.lastIndexOf('.') > 0) return name;
        String ext;
        switch (mime == null ? "" : mime.toLowerCase(Locale.ROOT)) {
            case "image/heic": case "image/heic-sequence": ext = "heic"; break;
            case "image/heif": case "image/heif-sequence": ext = "heif"; break;
            case "image/avif": ext = "avif"; break;
            case "image/svg+xml": ext = "svg"; break;
            case "image/jpeg": ext = "jpg"; break;
            case "image/webp": ext = "webp"; break;
            case "image/gif": ext = "gif"; break;
            case "image/png": ext = "png"; break;
            default: return name;
        }
        return safeName(name + "." + ext);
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

    /** Stream archives without holding a second copy, even on large collections. */
    static void copy(InputStream input, OutputStream output, int limit) throws IOException {
        if (input == null || output == null)
            throw new IOException("Storage is unavailable. Reconnect it or choose another folder.");
        byte[] buffer = new byte[BLOCK];
        long total = 0;
        for (int count; (count = input.read(buffer)) != -1;) {
            if (count == 0) throw new IOException("The file could not be read. Choose it again.");
            total += count;
            if (total > limit) throw new IOException(limit == BOOK_LIMIT
                    ? "Choose a .loombook backup up to 512 MB."
                    : "Choose a picture or project up to 96 MB.");
            output.write(buffer, 0, count);
        }
        if (total == 0) throw new IOException("This file is empty. Choose another file.");
    }

    /** Compare streams in bounded chunks. Different providers often return different short reads. */
    static void verify(InputStream actual, InputStream expected) throws IOException {
        String error = "Could not verify the whole file. Check the destination and available space.";
        try (InputStream in = actual; InputStream reference = expected) {
            if (in == null || reference == null) throw new IOException(error);
            byte[] received = new byte[BLOCK], wanted = new byte[BLOCK];
            boolean empty = true;
            for (int count; (count = reference.read(wanted)) != -1;) {
                if (count == 0) throw new IOException(error);
                empty = false;
                int pos = 0;
                while (pos < count) {
                    int n = in.read(received, pos, count - pos);
                    if (n <= 0) throw new IOException(error);
                    pos += n;
                }
                for (int i = 0; i < count; i++) if (received[i] != wanted[i]) throw new IOException(error);
            }
            if (empty || in.read() != -1) throw new IOException(error);
        }
    }

    static void verify(InputStream input, byte[] expected) throws IOException {
        verify(input, new ByteArrayInputStream(expected));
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
