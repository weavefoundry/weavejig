package a;
import java.io.*;
class W extends RuntimeException { W(Exception e) { } }
class CaughtInPlace { void m() throws Exception {
  try { throw new IOException(); } catch (IOException e) { }
  try { throw new FileNotFoundException(); } catch (IOException e) { }
  try { throw new IOException(); } catch (Exception e) { }
  try { throw new IOException(); } catch (Throwable e) { }
  try { throw new Exception(); } catch (IOException e) { }
  try { throw new Unknown(); } catch (Exception e) { }
  try { throw new Unknown(); } catch (Unknown e) { }
  try { throw new Unknown(); } catch (Other e) { }
  try { throw new W(null); } catch (RuntimeException e) { }
  try { try { a(); } catch (IOException e) { throw new W(e); } } catch (W e) { }
  try { try { a(); } catch (IOException e) { throw e; } } catch (Exception e) { }
  try { try { a(); } finally { throw new IOException(); } } catch (Exception e) { }
  try { a(); } catch (IOException e) { throw new W(e); } catch (W e) { }
  try { a(); } catch (IOException e) { try { throw new W(e); } catch (W f) { } }
  try { if (x()) throw new IOException("a"); else a(); } catch (IOException | W e) { }
  try { throw new IllegalStateException(); } catch (IOException | RuntimeException e) { }
  Exception ex = new IOException(); try { throw ex; } catch (IOException e) { } catch (Exception e) { }
  try { throw make(); } catch (Exception e) { }
  try { throw make(); } catch (IOException e) { }
  try { Runnable r = () -> { throw new W(null); }; } catch (W e) { }
  try { new Object() { void q() { throw new W(null); } }; } catch (W e) { }
  try { class L { void q() { throw new W(null); } } } catch (W e) { }
  try { throw new IOException(); } catch (IOException e) { throw e; }
  try { throw new IOException(); } catch (IOException e) { log(e); throw e; }
  try { throw new IOException(); } catch (IOException e) { throw new W(e); }
  try { throw new IOException(); } catch (FileNotFoundException e) { } catch (IOException e) { throw e; } catch (Exception e) { }
  try { throw new IOException(); } catch (IOException e) { throw e; } catch (Exception e) { }
  try { try { throw new IOException(); } catch (IOException e) { throw e; } } catch (Exception f) { }
  try { try { throw new IOException(); } catch (FileNotFoundException e) { } } catch (Exception f) { }
  try { try { throw new IOException(); } catch (Exception e) { } } catch (Exception f) { }
  try { try { throw new IOException(); } catch (Exception e) { throw new W(e); } } catch (Exception f) { }
  try { if (x()) throw new IOException(); throw new IOException(); } catch (IOException e) { }
  try (Reader r = x()) { throw new IOException(); } catch (IOException e) { }
  try (Reader r = foo(() -> { throw new W(null); })) { } catch (W e) { }
  try { throw null; } catch (Exception e) { }
  try { throw (IOException) o(); } catch (Exception e) { }
  try { throw x() ? new IOException() : new W(null); } catch (Exception e) { }
  try { a(); } catch (Exception e) { throw new Exception(e); }
  try { throw new IOException(); } catch (IOException e) { return; }
  try { throw new Error(); } catch (Exception e) { } catch (Error e) { }
  try { throw new IOException(); } catch (final IOException e) { }
  int z = switch (1) { case 1 -> { try { throw new IOException(); } catch (IOException e) { yield 1; } } default -> throw new W(null); };
  try { int y = switch (1) { case 1 -> 1; default -> throw new W(null); }; } catch (W e) { }
 }
 Exception make() { return null; } boolean x() { return true; }
}
