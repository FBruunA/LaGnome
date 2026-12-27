package studio.lagnome.app;

import android.content.Context;
import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import android.graphics.ColorSpace;
import android.graphics.ImageDecoder;
import android.net.Uri;
import android.util.Base64;

import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;

/** Independent of the digitizer. Only a resized, oriented photograph enters the editor. */
final class FabricPhoto {
    static final int PNG_LIMIT = 20 * 1024 * 1024;
    private static final int EDGE = 1920;
    private FabricPhoto() {}

    static String fromGallery(Context context, Uri uri) throws IOException {
        File local = File.createTempFile("fabric-gallery-", ".tmp", context.getCacheDir());
        try {
            try (InputStream in = context.getContentResolver().openInputStream(uri);
                 OutputStream out = new FileOutputStream(local)) {
                TransferRules.copy(in, out, TransferRules.FILE_LIMIT);
            }
            return preview(local);
        } finally {
            local.delete();
        }
    }

    static String preview(File file) throws IOException {
        if (file.length() < 1 || file.length() > TransferRules.FILE_LIMIT)
            throw new IOException("Choose a fabric photo up to 96 MB.");
        Bitmap image = ImageDecoder.decodeBitmap(ImageDecoder.createSource(file), (decoder, info, source) -> {
            int w = info.getSize().getWidth(), h = info.getSize().getHeight();
            int edge = Math.max(w, h);
            if (edge > EDGE) decoder.setTargetSize(
                    Math.max(1, (int) ((long) w * EDGE / edge)),
                    Math.max(1, (int) ((long) h * EDGE / edge)));
            decoder.setAllocator(ImageDecoder.ALLOCATOR_SOFTWARE);
            decoder.setTargetColorSpace(ColorSpace.get(ColorSpace.Named.SRGB));
        });
        try {
            ByteArrayOutputStream bytes = new ByteArrayOutputStream();
            if (!image.compress(Bitmap.CompressFormat.JPEG, 93, bytes))
                throw new IOException("Choose another photo of your fabric.");
            return "data:image/jpeg;base64," + Base64.encodeToString(bytes.toByteArray(), Base64.NO_WRAP);
        } finally {
            image.recycle();
        }
    }

    static File stage(Context context, String png) throws IOException {
        if (png.length() > ((PNG_LIMIT + 2) / 3) * 4)
            throw new IOException("The fabric preview is larger than 20 MB.");
        byte[] bytes = Base64.decode(png, Base64.NO_WRAP);
        BitmapFactory.Options options = new BitmapFactory.Options();
        options.inJustDecodeBounds = true;
        BitmapFactory.decodeByteArray(bytes, 0, bytes.length, options);
        if (!"image/png".equals(options.outMimeType) || bytes.length > PNG_LIMIT
                || options.outWidth < 1 || options.outHeight < 1
                || options.outWidth > EDGE || options.outHeight > EDGE)
            throw new IOException("Couldn’t prepare this fabric preview. Try another photo.");
        File temporary = File.createTempFile("fabric-preview-", ".png", context.getCacheDir());
        try (FileOutputStream stream = new FileOutputStream(temporary)) {
            stream.write(bytes);
            return temporary;
        } catch (IOException failed) {
            temporary.delete();
            throw failed;
        }
    }
}
