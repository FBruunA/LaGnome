package studio.lagnome.app;

import java.io.ByteArrayInputStream;
import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.util.Arrays;
import java.util.Collections;
import java.util.HashSet;
import java.util.Locale;
import java.util.Random;
import java.util.Set;

/** JVM host checks. This exercises transfer logic and failure paths without mounting a drive. */
public final class TransferTest {
    private static final String USB = "A8FC-40A9";
    private static final String PROVIDER = "com.android.externalstorage.documents";

    private interface Operation {
        void run() throws IOException;
    }

    private static void check(boolean passed, String message) {
        if (!passed) throw new AssertionError(message);
    }

    private static void fails(Operation action) {
        try {
            action.run();
            throw new AssertionError("Unexpected success");
        } catch (IOException expected) {
            check(expected.getMessage() != null, "Missing transfer error");
        }
    }

    private static void paths() throws IOException {
        String root = USB + ":";
        String machine = TransferRules.childId(root, "Embf5");
        String designs = TransferRules.childId(machine, "MyDesign");
        check(designs.equals("A8FC-40A9:Embf5/MyDesign"), "Unexpected target");
        check(TransferRules.depth(USB, PROVIDER, root) == 0, "root selection");
        check(TransferRules.depth(USB, PROVIDER, machine) == 1, "machine selection");
        check(TransferRules.depth(USB, PROVIDER, designs) == 2, "design selection");
        check(TransferRules.depth(USB, PROVIDER, designs.toLowerCase(Locale.ROOT)) == 2, "case");
        fails(() -> TransferRules.depth(USB, "com.example", designs));
        fails(() -> TransferRules.depth("primary", PROVIDER, "primary:Embf5/MyDesign"));
        fails(() -> TransferRules.depth(null, PROVIDER, designs));
        fails(() -> TransferRules.depth(USB, PROVIDER, "A8FC-40A90:Embf5/MyDesign"));
        fails(() -> TransferRules.depth(USB, PROVIDER, "A8FC-40A1:Embf5/MyDesign"));
        for (String bad : Arrays.asList("Download", "/Embf5", "MyDesign", "Embf5/MyDesign2",
                "Embf5/MyDesign/foo", "Embf5/../MyDesign", "Embf5//MyDesign", "Embf5/MyDeſign",
                "Embf5%2FMyDesign", "Embf5\\MyDesign"))
            fails(() -> TransferRules.depth(USB, PROVIDER, root + bad));
    }

    private static void names() throws IOException {
        check(TransferRules.artworkName(null, "image/heic").equals("Picture.heic"), "nameless HEIC");
        check(TransferRules.artworkName("img-7", "image/avif").equals("img-7.avif"), "id without extension");
        check(TransferRules.artworkName("Garden", "image/svg+xml").equals("Garden.svg"), "SVG MIME");
        check(TransferRules.artworkName("Project.loom", "image/jpeg").equals("Project.loom"), "project name");
        check(TransferRules.safeName("../../a\\b.loom").equals("_.._.._a_b.loom"), "provider path traversal");
        check(TransferRules.safeName("garden\u202Egnp.loom").equals("garden_gnp.loom"), "bidi controls");
        check(TransferRules.filename("Luna moth.JEF").equals("LUNAMOTH.JEF"), "desktop name");
        check(TransferRules.filename("alpha12345").equals("ALPHA123.JEF"), "8.3");
        check(TransferRules.filename("Blue").equals("BLUE.JEF"), "stem");
        check(TransferRules.filename("a\\b/c_3.jpg").equals("C3.JEF"), "path handling");
        check(TransferRules.filename("søren & 李").equals("SREN.JEF"), "ASCII");
        for (String reserved : Arrays.asList("con", "com1.jef", "PRN", "aux", "LPT2", "NUL",
                ".JEF", "...", "", "花", null))
            check(TransferRules.filename(reserved).equals("DESIGN.JEF"), "reserved " + reserved);
        Set<String> used = new HashSet<>();
        for (int i = 0; i < 140; i++) {
            String name = TransferRules.available("Blue Garden", used);
            check(name.matches("[A-Z0-9]{1,8}\\.JEF"), "invalid name " + name);
            check(used.add(name), "overwriting a file");
        }
        check(used.contains("BLUEGARD.JEF") && used.contains("BLUEG100.JEF"), "collision suffix");
        check(TransferRules.available("Blue", Collections.singleton("BLUE.JEF")).equals("BLUE1.JEF"),
                "short name suffix");
    }

    private static void streams() throws IOException {
        byte[] source = new byte[131073];
        new Random(12).nextBytes(source);
        ByteArrayOutputStream sink = new ByteArrayOutputStream();
        TransferRules.copy(new ByteArrayInputStream(source), sink, source.length);
        check(Arrays.equals(source, sink.toByteArray()), "stream copy");
        fails(() -> TransferRules.copy(new ByteArrayInputStream(source), sink, source.length - 1));
        fails(() -> TransferRules.copy(new ByteArrayInputStream(new byte[0]), sink, 1));
        fails(() -> TransferRules.copy(null, sink, 1));
        TransferRules.verify(new ByteArrayInputStream(source) {
            public int read(byte[] b, int off, int len) {
                return super.read(b, off, Math.min(37, len));
            }
        }, new ByteArrayInputStream(source) {
            public int read(byte[] b, int off, int len) {
                return super.read(b, off, Math.min(4999, len));
            }
        });
        byte[] changed = source.clone();
        changed[changed.length - 1] ^= 16;
        fails(() -> TransferRules.verify(new ByteArrayInputStream(changed), new ByteArrayInputStream(source)));
        fails(() -> TransferRules.verify(new ByteArrayInputStream(new byte[0]), new byte[0]));
    }

    private enum Fault { NONE, UNMOUNTED, FULL, SHORT, FLIP, LONG, EMPTY_STREAM, UNPLUG,
        RENAME, CORRUPT_FINAL, DETACHED_FINAL }

    private static final class FakeTarget implements TransferRules.Target {
        final Fault fault;
        byte[] temporary, published;
        int mountChecks;
        boolean didStage;
        FakeTarget(Fault fault) { this.fault = fault; }

        public void checkMounted() throws IOException {
            mountChecks++;
            if ((fault == Fault.UNMOUNTED && mountChecks == 1)
                    || (fault == Fault.UNPLUG && mountChecks == 2)
                    || (fault == Fault.DETACHED_FINAL && mountChecks == 3))
                throw new IOException("Detached");
        }

        public void stage(byte[] data) throws IOException {
            didStage = true;
            temporary = data.clone();
            switch (fault) {
                case FULL: throw new IOException("Drive full");
                case SHORT: temporary = Arrays.copyOf(data, data.length - 1); break;
                case LONG: temporary = Arrays.copyOf(data, data.length + 1); break;
                case FLIP: temporary[8193] ^= 1; break;
                default: break;
            }
        }

        public InputStream openStaged() {
            if (fault == Fault.EMPTY_STREAM) return null;
            return new ByteArrayInputStream(temporary) {
                @Override public int read(byte[] b, int offset, int len) {
                    return super.read(b, offset, Math.min(7, len));
                }
            };
        }

        public String publish(String suggested) throws IOException {
            if (fault == Fault.RENAME) throw new IOException("Rename failed");
            published = temporary;
            temporary = null;
            if (fault == Fault.CORRUPT_FINAL) published[23] ^= 4;
            return TransferRules.available(suggested, Collections.singleton("TEST.JEF"));
        }

        public InputStream openFinal() { return new ByteArrayInputStream(published); }
        public void removeTemporary() { temporary = null; }
    }

    private static void transfers() throws IOException {
        byte[] design = new byte[128501];
        new Random(350).nextBytes(design);
        for (Fault fault : Fault.values()) {
            FakeTarget disk = new FakeTarget(fault);
            if (fault == Fault.NONE) {
                String actual = TransferRules.transfer(disk, "test", design);
                check(actual.equals("TEST1.JEF"), "wrong filename returned");
                check(Arrays.equals(design, disk.published), "wrong final file");
                check(disk.mountChecks == 3, "missing mount checks");
            } else {
                fails(() -> TransferRules.transfer(disk, "test", design));
                if (fault != Fault.CORRUPT_FINAL && fault != Fault.DETACHED_FINAL)
                    check(disk.published == null, "published despite " + fault);
            }
            check(disk.temporary == null, "staging cleanup failed " + fault);
            check(disk.didStage == (fault != Fault.UNMOUNTED), "mount state ignored");
        }
        FakeTarget disk = new FakeTarget(Fault.NONE);
        fails(() -> TransferRules.transfer(disk, "test", new byte[0]));
        check(!disk.didStage, "empty input written");
    }

    public static void main(String[] args) throws IOException {
        paths();
        names();
        streams();
        transfers();
        System.out.println("Passed folder, filename, collision and simulated drive transfer checks.");
    }
}
