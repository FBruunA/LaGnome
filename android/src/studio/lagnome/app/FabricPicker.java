package studio.lagnome.app;

import android.app.Activity;
import android.content.ClipData;
import android.content.Intent;
import android.net.Uri;
import android.provider.MediaStore;

import org.json.JSONObject;

import java.io.File;
import java.io.FileInputStream;
import java.io.IOException;
import java.io.OutputStream;
import java.util.concurrent.Executor;
import java.util.function.Consumer;

/** Photo and mockup pickers have their own results and staging files. They
 * never load a design, clear a dirty flag or create a catalogue entry. */
final class FabricPicker {
    private static final int GALLERY = 25, CAMERA = 26, SAVE_PNG = 27;
    private static final String LIMIT = "Choose a smaller fabric photo and try again.";
    private final Studio host;
    private final Executor jobs;
    private final Consumer<String> result;
    private Uri camera;
    private File png;
    private volatile boolean closed;
    private static boolean cleaned;

    FabricPicker(Studio host, Executor jobs, Consumer<String> result) {
        this.host = host;
        this.jobs = jobs;
        this.result = result;
        // A killed process may leave one private temporary photo. Check once,
        // before any new camera, picker or PNG work can begin in this process.
        if (!cleaned) {
            cleaned = true;
            jobs.execute(() -> {
                File[] old = host.getCacheDir().listFiles((dir, name) ->
                        name.startsWith("fabric-camera-") || name.startsWith("fabric-gallery-")
                        || name.startsWith("fabric-preview-"));
                if (old != null) for (File file : old) if (file.isFile()) file.delete();
            });
        }
    }

    private void reply(String key, String value) {
        if (closed) return;
        String field = value == null ? "" : ",\"" + key + "\":" + JSONObject.quote(value);
        result.accept("{\"type\":\"fabric\"" + field + "}");
    }

    private interface Job { void run() throws Exception; }
    private void work(Job job, String problem) {
        jobs.execute(() -> {
            try { job.run(); }
            catch (Exception | OutOfMemoryError error) { reply("error", problem); }
        });
    }

    void request(String raw) {
        // Parse potentially large PNG messages off the main thread.
        if (raw.length() > 28 * 1024 * 1024) { reply("error", LIMIT); return; }
        work(() -> {
            JSONObject request = new JSONObject(raw);
            String source = request.getString("source");
            File stage = "save".equals(source) ? FabricPhoto.stage(host, request.getString("png")) : null;
            host.runOnUiThread(() -> launch(source, stage));
        }, "Couldn’t prepare this fabric preview. Try another photo.");
    }

    private void launch(String source, File stage) {
        if (closed) {
            if (stage != null) stage.delete();
            return;
        }
        try {
            switch (source) {
                case "camera":
                    camera = CameraPhoto.begin(host);
                    Intent capture = new Intent(MediaStore.ACTION_IMAGE_CAPTURE)
                            .putExtra(MediaStore.EXTRA_OUTPUT, camera)
                            .addFlags(CameraPhoto.ACCESS);
                    capture.setClipData(ClipData.newRawUri("Fabric", camera));
                    host.launchPicker(capture, CAMERA);
                    return;
                case "photo":
                    try {
                        host.launchPicker(new Intent(MediaStore.ACTION_PICK_IMAGES)
                                .setType("image/*"), GALLERY);
                    } catch (RuntimeException unavailable) {
                        host.launchPicker(new Intent(Intent.ACTION_OPEN_DOCUMENT)
                                .addCategory(Intent.CATEGORY_OPENABLE).setType("image/*")
                                .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION), GALLERY);
                    }
                    return;
                case "save":
                    png = stage;
                    host.launchPicker(new Intent(Intent.ACTION_CREATE_DOCUMENT)
                            .addCategory(Intent.CATEGORY_OPENABLE).setType("image/png")
                            .putExtra(Intent.EXTRA_TITLE, "LaGnome on fabric.png"), SAVE_PNG);
                    return;
                default:
                    reply("error", "Choose a fabric photo first.");
            }
        } catch (IOException | RuntimeException unavailable) {
            cleanup();
            reply("error", "camera".equals(source) ? "No camera available. Choose a gallery photo instead."
                    : "Android Files is unavailable. Try again after enabling Files.");
        }
    }

    boolean receive(int code, int state, Intent data) {
        if (code != CAMERA && code != GALLERY && code != SAVE_PNG) return false;
        if (state != Activity.RESULT_OK) {
            cleanup();
            reply("", null);
            return true;
        }
        Uri selected = data == null ? null : data.getData();
        if (code == CAMERA) {
            // Only trust the destination we gave the camera, never a returned URI.
            Uri uri = camera;
            camera = null;
            work(() -> {
                try { reply("url", FabricPhoto.preview(CameraPhoto.photo(uri))); }
                finally { CameraPhoto.finish(host, uri); }
            }, "Couldn’t load that photo. Take it again or choose one from Gallery.");
        } else if (selected == null || !"content".equals(selected.getScheme())) {
            cleanup();
            reply("error", "Choose a photo or file in Android Files.");
        } else if (code == GALLERY) {
            work(() -> reply("url", FabricPhoto.fromGallery(host, selected)),
                    "Couldn’t read this photo. Choose a JPEG, HEIC or PNG up to 96 MB.");
        } else {
            File stage = png;
            png = null;
            work(() -> {
                if (stage == null) throw new IOException();
                try {
                    try (FileInputStream in = new FileInputStream(stage);
                         OutputStream out = host.getContentResolver().openOutputStream(selected, "wt")) {
                        TransferRules.copy(in, out, FabricPhoto.PNG_LIMIT);
                    }
                    try (FileInputStream file = new FileInputStream(stage)) {
                        TransferRules.verify(host.getContentResolver().openInputStream(selected), file);
                    }
                    reply("message", "Saved and verified the fabric preview.");
                } finally {
                    stage.delete();
                }
            }, "Couldn’t verify the PNG. Check the destination and save again.");
        }
        return true;
    }

    private void cleanup() {
        CameraPhoto.finish(host, camera);
        camera = null;
        if (png != null) png.delete();
        png = null;
    }

    void close() {
        closed = true;
        cleanup();
    }
}
