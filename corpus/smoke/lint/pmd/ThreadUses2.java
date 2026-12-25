package a;
import java.util.*;
import java.util.concurrent.*;
class T1 { void m(Thread t) { t.start(); t.join(); t.getName(); this.x(); } }
class T2 { ExecutorService e; void m() { e.submit(null); this.e.submit(null); e.toString(); Object o = e; o = e.submit(null).get(); foo(e); } }
class T3 { ExecutorService e = null; ExecutorService f = foo(); ExecutorService g = new ForkJoinPool(); ExecutorService h = Executors.newCachedThreadPool(); Object i = Executors.newCachedThreadPool(); }
class T4 { void m() { ExecutorService e = null; ExecutorService f = foo(); ExecutorService g = new ForkJoinPool(); ExecutorService h = Executors.newCachedThreadPool(); Object i = Executors.newCachedThreadPool(); ExecutorService j; } }
class T5 { void m() { Thread e = null; Thread f = foo(); Thread g = new Thread(); Thread h = Thread.currentThread(); Object i = Thread.currentThread(); var j = Thread.currentThread(); } }
class T6 { void m() { Executors.defaultThreadFactory(); Executors.callable(null); Executors.newWorkStealingPool().shutdown(); Executors.newScheduledThreadPool(1).schedule(null, 1, null); } }
class T7 { ForkJoinPool a; void m(ForkJoinPool b) { a.submit(null); b.invoke(null); a.getParallelism(); ForkJoinPool c = ForkJoinPool.commonPool(); ForkJoinPool d = new ForkJoinPool(); ScheduledExecutorService s = Executors.newScheduledThreadPool(1); s.shutdown(); } }
class T8 { ExecutorService a() { return null; } void m() { a(); a().shutdown(); this.a(); this.a().submit(null); x(a()); } }
class T9 { ExecutorService e; void m() { e.execute(null); e.invokeAll(null); e.awaitTermination(1, null); e.close(); e.isShutdown(); e.submit(e.submit(null)); } void n(Executor x) { x.execute(null); } }
class U1 { Thread a() { return null; } void m() { a(); a().start(); Thread.currentThread().getName(); Thread.currentThread().interrupt(); } }
class U2 { void m(Thread... t) { t[0].start(); for (Thread q : t) q.start(); try (ExecutorService e = Executors.newCachedThreadPool()) { } catch (Exception e) { } } }
class U3 { List<ExecutorService> l = new ArrayList<ExecutorService>(); Map<String, Thread> m = new HashMap<>(); }
class U4 { ExecutorService a, b = Executors.newCachedThreadPool(); final ExecutorService c = (ExecutorService) Executors.newCachedThreadPool(); ExecutorService d = x ? null : Executors.newCachedThreadPool(); }
class U5 { ExecutorService e; void m() { e = Executors.newCachedThreadPool(); e = new ForkJoinPool(); foo(Executors.newCachedThreadPool()); return; } ExecutorService n() { return Executors.newCachedThreadPool(); } }
