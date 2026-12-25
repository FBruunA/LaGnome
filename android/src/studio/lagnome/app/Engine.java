package studio.lagnome.app;

final class Engine {
    static { System.loadLibrary("lagnome_android"); }
    static native String run(String requestJson, String path);
}
