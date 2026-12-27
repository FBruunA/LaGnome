package studio.lagnome.app;

import android.content.ContentProvider;
import android.content.ContentValues;
import android.content.Context;
import android.content.Intent;
import android.database.Cursor;
import android.database.MatrixCursor;
import android.net.Uri;
import android.os.ParcelFileDescriptor;
import android.provider.OpenableColumns;

import java.io.File;
import java.io.FileNotFoundException;
import java.io.IOException;
import java.util.UUID;

/** One expiring destination for a system camera capture. This provider never
 * resolves caller-supplied paths and cannot list or open other app files. */
public final class CameraPhoto extends ContentProvider {
    private static final String AUTHORITY = "studio.lagnome.app.camera";
    static final int ACCESS = Intent.FLAG_GRANT_READ_URI_PERMISSION
            | Intent.FLAG_GRANT_WRITE_URI_PERMISSION;
    private static Uri granted;
    private static File image;

    @Override public boolean onCreate() { return true; }

    static synchronized Uri begin(Context context) throws IOException {
        if (granted != null) throw new IOException("Finish the previous photo first.");
        image = File.createTempFile("fabric-camera-", ".jpg", context.getCacheDir());
        granted = new Uri.Builder().scheme("content").authority(AUTHORITY)
                .appendPath(UUID.randomUUID().toString()).appendPath("Fabric.jpg").build();
        return granted;
    }

    static synchronized File photo(Uri uri) throws FileNotFoundException {
        if (uri == null || !uri.equals(granted) || image == null) throw new FileNotFoundException();
        return image;
    }

    static synchronized void finish(Context context, Uri uri) {
        if (uri == null || !uri.equals(granted)) return;
        granted = null;
        if (image != null) image.delete();
        image = null;
        try { context.revokeUriPermission(uri, ACCESS); }
        catch (SecurityException unavailable) {
            // The token is already expired and the provider no longer serves it.
        }
    }

    @Override public ParcelFileDescriptor openFile(Uri uri, String mode) throws FileNotFoundException {
        File file = photo(uri);
        // Never allow MODE_CREATE. A late request cannot recreate a deleted photo.
        int flags = ParcelFileDescriptor.parseMode(mode) & ~ParcelFileDescriptor.MODE_CREATE;
        return ParcelFileDescriptor.open(file, flags);
    }

    @Override public String getType(Uri uri) {
        try { photo(uri); return "image/jpeg"; }
        catch (FileNotFoundException unavailable) { return null; }
    }

    @Override public Cursor query(Uri uri, String[] projection, String selection,
            String[] arguments, String order) {
        File file;
        try { file = photo(uri); }
        catch (FileNotFoundException unavailable) { return null; }
        String[] columns = projection == null
                ? new String[]{OpenableColumns.DISPLAY_NAME, OpenableColumns.SIZE} : projection;
        MatrixCursor cursor = new MatrixCursor(columns, 1);
        MatrixCursor.RowBuilder row = cursor.newRow();
        for (String column : columns) {
            if (OpenableColumns.DISPLAY_NAME.equals(column)) row.add("Fabric.jpg");
            else if (OpenableColumns.SIZE.equals(column)) row.add(file.length());
            else row.add(null);
        }
        return cursor;
    }

    @Override public Uri insert(Uri uri, ContentValues values) {
        throw new UnsupportedOperationException();
    }

    @Override public int update(Uri uri, ContentValues values, String where, String[] args) {
        throw new UnsupportedOperationException();
    }

    @Override public int delete(Uri uri, String where, String[] args) {
        throw new UnsupportedOperationException();
    }
}
