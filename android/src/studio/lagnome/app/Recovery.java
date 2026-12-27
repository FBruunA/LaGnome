package studio.lagnome.app;

import java.util.Objects;

/**
 * Coordinates committed editor changes on the UI thread with the single native
 * worker. A queued write belongs to one artwork and one revision. Neither a
 * preview request nor a provisional text field can change the stored recipe.
 */
final class Recovery {
    static final class Change {
        final long document, revision;
        final String request;
        private boolean queued;

        Change(long document, long revision, String request) {
            this.document = document;
            this.revision = revision;
            this.request = request;
        }
    }

    private long document;
    private boolean dirty, restored;
    private String latest;
    private Change pending;

    synchronized boolean dirty() { return dirty; }

    /** Called only after the native engine has accepted new artwork. */
    synchronized void opened(boolean fromRecovery) {
        document++;
        restored = dirty = fromRecovery;
        latest = null;
        pending = null;
    }

    /** The editor confirms whether newer changes exist after a verified save. */
    synchronized void saved() { restored = false; }

    synchronized boolean edited(long id, long revision, boolean value, String request) {
        if (document == 0 || id != document) return false;
        // Loading normally reports a clean image before recovery is announced.
        if (!value && restored) return false;
        boolean wasDirty = dirty;
        dirty = value;
        if (value && request == null) return false; // uncommitted input
        String next = value ? request : null;
        if (wasDirty == value && Objects.equals(latest, next)) return false;
        latest = next;
        pending = new Change(document, revision, latest);
        return true;
    }

    synchronized Change claim() {
        if (pending == null || pending.queued) return null;
        pending.queued = true;
        return pending;
    }

    synchronized boolean current(Change change) { return pending == change; }

    synchronized boolean finished(Change change, boolean success) {
        if (pending != change) return false;
        if (success) pending = null;
        else change.queued = false; // retry at the next lifecycle boundary
        return true;
    }
}
