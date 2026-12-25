class ThreadUses4 { void m() { a(Thread.currentThread().getContextClassLoader()); Thread.currentThread().setContextClassLoader(null); Thread t = Thread.currentThread(); t.getContextClassLoader(); a(Thread.currentThread().getName());
 a((Thread.currentThread()).getContextClassLoader()); a(new Thread().getContextClassLoader()); java.lang.Thread.currentThread().getContextClassLoader(); } }
