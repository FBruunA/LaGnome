package studio.lagnome.app;

import android.content.ContentResolver;
import android.content.Context;
import android.content.Intent;
import android.content.UriPermission;
import android.database.Cursor;
import android.hardware.usb.UsbConstants;
import android.hardware.usb.UsbDevice;
import android.hardware.usb.UsbManager;
import android.net.Uri;
import android.os.Build;
import android.os.Environment;
import android.os.ParcelFileDescriptor;
import android.os.StatFs;
import android.os.storage.StorageManager;
import android.os.storage.StorageVolume;
import android.provider.DocumentsContract;
import android.provider.DocumentsContract.Document;

import java.io.File;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.util.ArrayList;
import java.util.Collections;
import java.util.HashSet;
import java.util.List;
import java.util.Locale;
import java.util.Set;
import java.util.UUID;

/**
 * Removable storage via Android Files. No raw USB access, filesystem paths supplied
 * by web content, or permission to manage all files. Call blocking operations on a worker.
 */
public final class DriveStore {
    private static final int ACCESS = Intent.FLAG_GRANT_READ_URI_PERMISSION
            | Intent.FLAG_GRANT_WRITE_URI_PERMISSION;
    private static final String RELINK =
            "Check the drive is connected and choose its Embf5/MyDesign folder again.";
    private static final String RETRY =
            "Transfer could not be verified. Check the drive, free space and folder access before retrying.";
    private final Context context;
    private final ContentResolver resolver;
    private final StorageManager storage;

    public DriveStore(Context context) {
        this.context = context.getApplicationContext();
        resolver = this.context.getContentResolver();
        storage = this.context.getSystemService(StorageManager.class);
    }

    public static final class Drive {
        public final String id, label;
        public final boolean writable, linked;
        public final long totalBytes;

        private Drive(Context context, StorageVolume volume, boolean linked) {
            id = volume.getUuid();
            String description = volume.getDescription(context);
            label = description == null || description.trim().isEmpty()
                    ? "Removable drive" : description.trim();
            writable = Environment.MEDIA_MOUNTED.equals(volume.getState());
            this.linked = linked;
            long bytes = -1;
            if (Build.VERSION.SDK_INT >= 30) {
                try {
                    File directory = volume.getDirectory();
                    if (directory != null) bytes = new StatFs(directory.getPath()).getTotalBytes();
                } catch (RuntimeException unavailable) {
                    // Scoped storage or a disconnect can make capacity unavailable.
                }
            }
            totalBytes = bytes > 0 ? bytes : -1;
        }
    }

    /** USB hardware is a hint only. Android's removable volume list also includes SD cards. */
    public boolean usbAttached() {
        try {
            UsbManager usb = context.getSystemService(UsbManager.class);
            if (usb == null) return false;
            for (UsbDevice device : usb.getDeviceList().values()) {
                if (device.getDeviceClass() == UsbConstants.USB_CLASS_MASS_STORAGE) return true;
                for (int i = 0; i < device.getInterfaceCount(); i++) {
                    if (device.getInterface(i).getInterfaceClass() == UsbConstants.USB_CLASS_MASS_STORAGE)
                        return true;
                }
            }
        } catch (RuntimeException unavailable) {
            // Access to USB metadata is optional. Mounted drives still work.
        }
        return false;
    }

    private static boolean eligible(StorageVolume volume) {
        return !volume.isPrimary() && !volume.isEmulated() && volume.isRemovable()
                && TransferRules.volumeId(volume.getUuid())
                && (Environment.MEDIA_MOUNTED.equals(volume.getState())
                    || Environment.MEDIA_MOUNTED_READ_ONLY.equals(volume.getState()));
    }

    public List<Drive> drives() {
        List<Drive> result = new ArrayList<>();
        if (storage == null) return result;
        try {
            List<UriPermission> grants = resolver.getPersistedUriPermissions();
            for (StorageVolume volume : storage.getStorageVolumes()) {
                if (eligible(volume)) {
                    result.add(new Drive(context, volume, grant(grants, volume.getUuid()) != null));
                }
            }
        } catch (RuntimeException unavailable) {
            return Collections.emptyList();
        }
        return result;
    }

    private StorageVolume writable(String id) throws IOException {
        if (storage == null) throw new IOException("Removable storage is unavailable on this phone.");
        StorageVolume found = null;
        try {
            for (StorageVolume volume : storage.getStorageVolumes()) {
                if (!eligible(volume) || !volume.getUuid().equalsIgnoreCase(id)) continue;
                if (found != null) {
                    throw new IOException("Two drives share this ID. Connect just the one you want.");
                }
                found = volume;
            }
        } catch (RuntimeException unavailable) {
            throw new IOException("Reconnect the drive and try again.", unavailable);
        }
        if (found == null) throw new IOException("The selected drive is disconnected. Reconnect it to try again.");
        if (!Environment.MEDIA_MOUNTED.equals(found.getState()))
            throw new IOException("This drive is read-only. Choose a writable drive.");
        return found;
    }

    public Intent picker(String driveId) throws IOException {
        return writable(driveId).createOpenDocumentTreeIntent().addFlags(ACCESS
                | Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION | Intent.FLAG_GRANT_PREFIX_URI_PERMISSION);
    }

    private static int validateTree(String driveId, Uri uri) throws IOException {
        if (uri == null || !"content".equals(uri.getScheme()) || !DocumentsContract.isTreeUri(uri)
                || uri.getPathSegments().size() != 2)
            throw new IOException("Use Android Files to choose the Embf5/MyDesign folder.");
        return TransferRules.depth(driveId, uri.getAuthority(), DocumentsContract.getTreeDocumentId(uri));
    }

    private static Uri grant(List<UriPermission> grants, String driveId) {
        for (UriPermission item : grants) {
            if (!item.isReadPermission() || !item.isWritePermission()) continue;
            try {
                validateTree(driveId, item.getUri());
                return item.getUri();
            } catch (IOException ignored) {
                // A different volume or an unrelated SAF grant.
            }
        }
        return null;
    }

    /** A link grants access only. Missing directories are created on explicit transfer. */
    public void link(String driveId, Uri uri, int resultFlags) throws IOException {
        writable(driveId);
        validateTree(driveId, uri);
        if ((resultFlags & ACCESS) != ACCESS)
            throw new IOException("Allow read and write access to this folder in Android Files.");
        try {
            checkDirectory(directory(uri));
            resolver.takePersistableUriPermission(uri, ACCESS);
            releaseOthers(driveId, uri);
            if (!uri.equals(grant(resolver.getPersistedUriPermissions(), driveId)))
                throw new IOException("Android could not remember this folder. Choose it again.");
        } catch (RuntimeException ex) {
            throw new IOException(RELINK, ex);
        }
    }

    private void releaseOthers(String driveId, Uri except) {
        for (UriPermission item : resolver.getPersistedUriPermissions()) {
            Uri uri = item.getUri();
            if (uri.equals(except)) continue;
            try {
                validateTree(driveId, uri);
                resolver.releasePersistableUriPermission(uri, ACCESS);
            } catch (IOException | SecurityException ignored) {
                // Never revoke an unrelated grant. Revoked grants may already be gone.
            }
        }
    }

    public void forget(String driveId) {
        releaseOthers(driveId, null);
    }

    public static String filename(String suggested) {
        return TransferRules.filename(suggested);
    }

    private static Uri directory(Uri tree) {
        return DocumentsContract.buildDocumentUriUsingTree(tree, DocumentsContract.getTreeDocumentId(tree));
    }

    private void checkDirectory(Uri dir) throws IOException {
        String[] columns = {Document.COLUMN_MIME_TYPE, Document.COLUMN_FLAGS};
        try (Cursor cursor = resolver.query(dir, columns, null, null, null)) {
            if (cursor == null || !cursor.moveToFirst() || !Document.MIME_TYPE_DIR.equals(cursor.getString(0)))
                throw new IOException(RELINK);
            if ((cursor.getInt(1) & Document.FLAG_DIR_SUPPORTS_CREATE) == 0)
                throw new IOException("This folder is read-only. Choose a writable folder on the drive.");
        }
    }

    private Cursor children(Uri dir) throws IOException {
        String[] columns = {Document.COLUMN_DISPLAY_NAME, Document.COLUMN_DOCUMENT_ID};
        Uri uri = DocumentsContract.buildChildDocumentsUriUsingTree(dir, DocumentsContract.getDocumentId(dir));
        Cursor rows = resolver.query(uri, columns, null, null, null);
        if (rows == null) throw new IOException(RELINK);
        return rows;
    }

    private static void checkChild(Uri parent, Uri child, String name) throws IOException {
        String expected = TransferRules.childId(DocumentsContract.getDocumentId(parent), name);
        if (child == null || !TransferRules.PROVIDER.equals(child.getAuthority())
                || !TransferRules.sameName(expected, DocumentsContract.getDocumentId(child)))
            throw new IOException("The drive changed the requested name. Check the folder before retrying.");
    }

    private Uri folder(Uri parent, String name) throws IOException {
        Uri found = null;
        try (Cursor rows = children(parent)) {
            while (rows.moveToNext()) {
                if (TransferRules.sameName(name, rows.getString(0))) {
                    if (found != null) throw new IOException("The drive has duplicate folders named " + name + ".");
                    found = DocumentsContract.buildDocumentUriUsingTree(parent, rows.getString(1));
                }
            }
        }
        if (found == null)
            found = DocumentsContract.createDocument(resolver, parent, Document.MIME_TYPE_DIR, name);
        checkChild(parent, found, name);
        checkDirectory(found);
        return found;
    }

    public String transfer(String driveId, String suggestedName, byte[] jef) throws IOException {
        try {
            Uri tree = grant(resolver.getPersistedUriPermissions(), driveId);
            if (tree == null) throw new IOException(RELINK);
            return TransferRules.transfer(new Target(driveId, tree), suggestedName, jef);
        } catch (SecurityException denied) {
            throw new IOException(RELINK, denied);
        } catch (RuntimeException | java.io.FileNotFoundException ex) {
            throw new IOException(RETRY, ex);
        }
    }

    private final class Target implements TransferRules.Target {
        final String id;
        final Uri tree;
        Uri dir, temporary, published;

        Target(String id, Uri tree) {
            this.id = id;
            this.tree = tree;
        }

        public void checkMounted() throws IOException {
            writable(id);
        }

        public void stage(byte[] data) throws IOException {
            int depth = validateTree(id, tree);
            dir = directory(tree);
            checkDirectory(dir);
            if (depth == 0) dir = folder(dir, TransferRules.MACHINE);
            if (depth <= 1) dir = folder(dir, TransferRules.DESIGNS);
            String name = "LG" + UUID.randomUUID().toString().substring(0, 6).toUpperCase(Locale.ROOT) + ".TMP";
            Uri created = DocumentsContract.createDocument(resolver, dir, "application/octet-stream", name);
            checkChild(dir, created, name);
            temporary = created;
            ParcelFileDescriptor fd = resolver.openFileDescriptor(temporary, "w");
            if (fd == null) throw new IOException(RETRY);
            try (FileOutputStream stream = new ParcelFileDescriptor.AutoCloseOutputStream(fd)) {
                stream.write(data);
                stream.flush();
                stream.getFD().sync();
            }
        }

        public InputStream openStaged() throws IOException {
            return resolver.openInputStream(temporary);
        }

        public String publish(String suggested) throws IOException {
            Set<String> names = new HashSet<>();
            try (Cursor rows = children(dir)) {
                while (rows.moveToNext()) {
                    String name = rows.getString(0);
                    if (name == null) throw new IOException(RETRY);
                    names.add(name.toUpperCase(Locale.ROOT));
                }
            }
            String name = TransferRules.available(suggested, names);
            published = DocumentsContract.renameDocument(resolver, temporary, name);
            if (published != null) temporary = null;
            checkChild(dir, published, name);
            return name;
        }

        public InputStream openFinal() throws IOException {
            return resolver.openInputStream(published);
        }

        public void removeTemporary() {
            if (temporary == null) return;
            try {
                checkMounted();
                DocumentsContract.deleteDocument(resolver, temporary);
            } catch (IOException | RuntimeException ignored) {
                // Removal may be impossible after unplugging. No partial JEF was published.
            }
        }
    }
}
