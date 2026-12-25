package pmd;

import java.awt.event.*;
import java.io.*;
import java.util.*;
import java.util.concurrent.atomic.*;
import javax.swing.*;
import other.lib.Foo;

/** Probes for the rule MissingSerialVersionUID. */
class MissingSerialVersionUID1 implements Serializable {}

class MissingSerialVersionUID2 implements Serializable {
  private static final long serialVersionUID = 1L;
}

class MissingSerialVersionUID3 implements Serializable {
  static final long serialVersionUID = 1L;
}

class MissingSerialVersionUID4 implements Serializable {
  private final long serialVersionUID = 1L;
}

class MissingSerialVersionUID5 implements Serializable {
  private static long serialVersionUID = 1L;
}

class MissingSerialVersionUID6 implements Serializable {
  private static final int serialVersionUID = 1;
}

class MissingSerialVersionUID7 implements Serializable {
  static final Long serialVersionUID = 1L;
}

class MissingSerialVersionUID8 implements Externalizable {}

class MissingSerialVersionUID9 extends Exception {}

class MissingSerialVersionUID10 extends RuntimeException {}

class MissingSerialVersionUID11 extends MissingSerialVersionUID1 {}

class MissingSerialVersionUID12 extends MissingSerialVersionUID2 {}

abstract class MissingSerialVersionUID13 implements Serializable {}

interface MissingSerialVersionUID14 extends Serializable {}

class MissingSerialVersionUID15 implements MissingSerialVersionUID14 {}

enum MissingSerialVersionUID16 implements Serializable {
  A
}

record MissingSerialVersionUID17(int a) implements Serializable {}

class MissingSerialVersionUID18 extends ArrayList<String> {}

class MissingSerialVersionUID19 extends HashMap<String, String> {}

class MissingSerialVersionUID20 extends Number {}

class MissingSerialVersionUID21 extends Foo {}

class MissingSerialVersionUID22 extends FooException {}

class MissingSerialVersionUID23 extends Thread {}

class MissingSerialVersionUID24 extends AtomicReference<String> {}

class MissingSerialVersionUID25 extends JPanel {}

class MissingSerialVersionUID26 extends AbstractAction {}

class MissingSerialVersionUID27 extends EventObject {}

class MissingSerialVersionUID28 {
  Object o = new Serializable() {};
  Object p = new ArrayList<String>() {};
  Object q = new RuntimeException() {};
}

class MissingSerialVersionUID29 {
  void m() {
    class L extends Exception {}
  }
}

class MissingSerialVersionUID30 extends AbstractMap<String, String> {}

class MissingSerialVersionUID31 extends Error {}

class MissingSerialVersionUID32 extends java.io.IOException {}

class MissingSerialVersionUID33<T extends Serializable> {}

class MissingSerialVersionUID34 implements Comparator<String>, Serializable {}

class MissingSerialVersionUID35 extends java.security.Permission {}

class MissingSerialVersionUID36 extends LinkedHashMap<String, String> {
  protected boolean removeEldestEntry() {
    return true;
  }
}

@SuppressWarnings("serial")
class MissingSerialVersionUID37 implements Serializable {}

class MissingSerialVersionUID38 extends TimerTask {}

class MissingSerialVersionUID39 extends java.util.concurrent.CompletableFuture<String> {}

class MissingSerialVersionUID40 extends java.util.concurrent.locks.ReentrantLock {}

class MissingSerialVersionUID41 extends java.util.concurrent.ForkJoinTask<String> {}

class MissingSerialVersionUID42 extends Properties {}

class MissingSerialVersionUID43 extends java.util.concurrent.RecursiveTask<String> {}

class MissingSerialVersionUID44 extends Random {}

class MissingSerialVersionUID45 extends Date {}

class MissingSerialVersionUID46 extends java.text.SimpleDateFormat {}

class MissingSerialVersionUID47 extends Writer {}

class MissingSerialVersionUID48 extends BitSet {}

interface MissingSerialVersionUID49 extends Serializable {
  class N implements MissingSerialVersionUID49 {}
}

class MissingSerialVersionUID50 extends MissingSerialVersionUID28
    implements Cloneable, java.io.Serializable {}

class MissingSerialVersionUID51 implements Serializable {
  long serialVersionUID = 1L;
}

class MissingSerialVersionUID52 implements Serializable {
  static final long serialversionuid = 1L;
}

@interface MissingSerialVersionUID53 {}

class MissingSerialVersionUID54 extends SQLException {}

class MissingSerialVersionUID55 extends java.sql.SQLException {}

class MissingSerialVersionUID56 extends java.lang.reflect.InvocationTargetException {}

class MissingSerialVersionUID57 extends other.FooException {}

class MissingSerialVersionUID58 extends javax.naming.NamingException {}

class MissingSerialVersionUID59 extends WindowAdapter {}

class MissingSerialVersionUID60 extends java.util.logging.Level {}

class MissingSerialVersionUID61 {
  static class A extends B {}

  static class B extends C {}

  static class C implements Serializable {}
}

class MissingSerialVersionUID62 extends java.net.URLStreamHandler {}

class MissingSerialVersionUID63 implements java.rmi.Remote {}

class MissingSerialVersionUID64 extends java.rmi.RemoteException {}

class MissingSerialVersionUID65 implements java.lang.reflect.InvocationHandler {}

class MissingSerialVersionUID66 extends java.util.concurrent.atomic.AtomicInteger {}

class MissingSerialVersionUID67 implements java.security.Key {}

class MissingSerialVersionUID68 implements java.lang.annotation.Annotation {}

class MissingSerialVersionUID69
    implements java.util.concurrent.locks.Condition, java.time.chrono.ChronoLocalDate {}

class MissingSerialVersionUID70 extends java.util.concurrent.ConcurrentHashMap<String, String> {}

class MissingSerialVersionUID71 implements java.sql.Array {}

class MissingSerialVersionUID72 implements java.nio.file.attribute.FileAttribute<String> {}

class MissingSerialVersionUID73 implements java.security.Principal {}

class MissingSerialVersionUID74 implements java.util.Comparator<String> {}

class MissingSerialVersionUID75 extends java.beans.PropertyChangeSupport {}

class MissingSerialVersionUID76 extends java.security.SecureRandom {}

class MissingSerialVersionUID77 extends java.util.concurrent.Semaphore {}
