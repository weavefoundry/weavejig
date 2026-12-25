package a;
import java.util.*;
import java.util.concurrent.*;
class T1 { Thread a() { return null; } ExecutorService b() { return null; } Thread p = a(); ExecutorService q = b(); Thread r = foo(new Thread()); Thread s = p; ExecutorService t = q; Thread u = (Thread) o; Thread v = Thread.class.cast(o); }
class T2 { ExecutorService[] es; void m() { es[0].submit(null); new ForkJoinPool().submit(null); (es[0]).submit(null); ((ExecutorService) o).submit(null); (b ? x : es[0]).submit(null); super.submit(null); es[0].submit(null).get(); } }
class T3 { Runnable r = new Thread(); Object o = Thread.currentThread(); String s = Thread.currentThread().getName(); String t = "" + new Thread(); Thread u = x ? new Thread() : null; Thread w = b(() -> new Thread()); Thread z[] = { new Thread() }; Thread[] y = new Thread[] { null }; }
class T4 extends ForkJoinPool { void m() { submit(null); this.submit(null); super.submit(null); shutdown(); } }
class T5 { ThreadLocal<Thread> a; Thread.State b = Thread.State.NEW; Object c = Thread.State.NEW; Object d = Thread.MAX_PRIORITY; Thread e = new Thread() { public void run() { new Thread(); } }; }
class T6 { Object a = new Object[] { Executors.newCachedThreadPool() }; ExecutorService b = foo(Executors.newCachedThreadPool()); ExecutorService c = new Object() { Thread z; }; Thread d = e.submit(null); ExecutorService e = Executors.unconfigurableExecutorService(null), f; }
class T7 { Runnable a = Executors.newCachedThreadPool()::shutdown; Runnable b = a::submit; /** {@link Thread} */ @X(Thread.class) int c; void d() throws Thread { throw new Thread(); } }
class T8 { ExecutorService e; void m() { ExecutorService x = e; ExecutorService y = this.e; Thread z = t(); ExecutorService w = foo(e.submit(null)); x.submit(null); java.util.concurrent.Executors.newCachedThreadPool(); } Thread t() { } }
class T9<E extends ExecutorService, T extends Thread> { E e; T t; void m() { e.submit(null); t.start(); } <A extends ExecutorService> void n(A a) { a.submit(null); } }
