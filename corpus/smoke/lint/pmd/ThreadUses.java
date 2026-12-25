package a;
import java.util.*;
import java.util.concurrent.*;
import java.util.concurrent.locks.*;
class T1 extends Thread { }
class T2 implements Runnable { public void run() { } }
class T3 implements ExecutorService { }
class T4 extends AbstractExecutorService { }
class T5 { Thread a; Runnable b; ExecutorService c; Executor d; Executors e; ThreadGroup f; ThreadLocal<String> g; ScheduledExecutorService h; ForkJoinPool i; CompletableFuture<String> j; Timer k; TimerTask l; ThreadFactory m; Future<String> n; Callable<String> o; ThreadPoolExecutor p; Lock q; Thread.State r; Thread.UncaughtExceptionHandler s; }
class T6 { void m(Thread a, ExecutorService b) { Thread.sleep(1); Thread.currentThread(); new Thread(); new Thread(() -> { }).start(); Runnable r = null; new Runnable() { public void run() { } }; Runnable q = () -> { }; Executors.newCachedThreadPool(); Executors.newFixedThreadPool(1).submit(q); ForkJoinPool.commonPool(); new ThreadPoolExecutor(); } }
class T7 { Thread m() { return null; } List<Thread> n() { return null; } Thread[] o; Class<?> c = Thread.class; boolean b = c instanceof Thread; Object d = (Thread) c; Runnable s() { return null; } void u(Runnable r) { r.run(); } }
interface T8 extends Runnable { }
interface T9 extends ExecutorService { }
class U1<T extends Thread> { }
class U2 { void m() { java.lang.Thread t; java.util.concurrent.ExecutorService e; new Thread() { }; x(new Thread[1]); Object o1 = (A) Thread::sleep; Object o2 = (A) Thread::new; } }
class U3 extends T1 { T1 a; }
class U4 implements Callable<String> { }
class U5 extends TimerTask { }
class U6 { ExecutorService e = Executors.newFixedThreadPool(1); ExecutorCompletionService f; ExecutorService g() { return e; } void h() { e.submit(null); e.shutdown(); } }
