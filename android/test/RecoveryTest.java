package studio.lagnome.app;

/** Host-JVM tests for lifecycle ordering, including a picker with pending edits. */
public final class RecoveryTest {
    private static void check(boolean passed, String message) {
        if (!passed) throw new AssertionError(message);
    }

    public static void main(String[] args) {
        Recovery state = new Recovery();
        check(!state.edited(0, 0, true, "bad"), "accepted before open");
        state.opened(false);
        check(!state.dirty() && state.claim() == null, "clean startup");
        check(state.edited(1, 1, true, "first edit"), "committed edit");
        check(state.edited(1, 2, true, "latest edit"), "fast edit");
        check(!state.edited(1, 2, true, null), "provisional input became a snapshot");
        Recovery.Change latest = state.claim();
        check(latest.request.equals("latest edit"), "pause lost the last committed settings");
        check(state.claim() == null, "onStop duplicated onPause");
        check(state.finished(latest, false), "failed write ignored");
        check(state.claim() == latest, "failed write did not retry");
        check(state.finished(latest, true) && state.claim() == null, "wrote twice");
        check(state.dirty(), "a private snapshot counted as a public save");
        state.edited(1, 3, true, "old queued write");
        Recovery.Change stale = state.claim();
        state.edited(1, 4, false, null);
        check(!state.current(stale), "undo left a stale save queued");
        Recovery.Change clear = state.claim();
        check(clear.request == null && !state.dirty(), "undo did not request removal");
        state.edited(1, 5, true, "edit after undo");
        check(!state.finished(clear, true), "old clear acknowledged a newer edit");
        Recovery.Change delayed = state.claim();
        state.opened(true);
        check(!state.current(delayed), "carried an edit across documents");
        check(!state.edited(1, 6, false, null), "old document deleted the new recovery");
        check(!state.edited(2, 1, false, null), "initial load erased the recovery");
        check(state.dirty() && state.claim() == null, "recovery started clean");
        state.saved();
        check(state.edited(2, 2, false, null), "verified project kept its old recovery");
        check(state.claim().request == null && !state.dirty(), "verified save was not cleared");
        state.opened(false);
        check(state.claim() == null, "old cleanup reached another document");
        System.out.println("Passed rapid edits, save retries, undo, picker and document switching checks.");
    }
}
