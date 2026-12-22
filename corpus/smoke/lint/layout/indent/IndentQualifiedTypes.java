class IndentQualifiedTypes<T> {
    class Inner {
  IndentQualifiedTypes<T>.Inner a(int a) { return null; }
  IndentQualifiedTypes.Inner b(int a) { return null; }
  java.util.List<String> c(int a) { return null; }
  java.util.Map<String, java.util.List<IndentQualifiedTypes<T>.Inner>> d(int a) { return null; }
  IndentQualifiedTypes<T>.Inner e;
  IndentQualifiedTypes.Inner f;
  java.util.List<String> g;
  IndentQualifiedTypes<java.util.List<T>>.Inner h() { return null; }
  java.util.Map.Entry<String, String> i() { return null; }
  IndentQualifiedTypes<T> j() { return null; }
  IndentQualifiedTypes<T>[] k() { return null; }
  IndentQualifiedTypes.Inner[] l() { return null; }
    }
    void m() throws Exception {
        try (
    IndentQualifiedTypes<T>.Inner a = null;
    IndentQualifiedTypes.Inner b = null;
    java.util.List<String> c = null) {
        }
      IndentQualifiedTypes<T>.Inner a2 = null;
      IndentQualifiedTypes.Inner b2 = null;
    }
}
