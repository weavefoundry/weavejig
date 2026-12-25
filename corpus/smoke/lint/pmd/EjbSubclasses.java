package a; import javax.ejb.EJBLocalHome; import javax.ejb.EJBLocalObject; import javax.ejb.SessionBean; import javax.ejb.MessageDrivenBean; import javax.ejb.EntityBean; import javax.ejb.EJBObject; import javax.ejb.EJBHome; import javax.ejb.Stateless; import javax.ejb.Stateful; import javax.ejb.Singleton; import javax.ejb.MessageDriven; import javax.ejb.Startup; 
interface X extends EJBHome { }
class Y implements X { static int a; }
class Z extends Y { static int a; }
class X2 implements SessionBean { static int a; }
class X3 extends X2 { static int a; }
class X4 extends EJBObject implements EJBLocalHome { static int a; }
class X5 extends SessionBean { static int a; }
class X6 extends X2 implements Runnable { static int a; static final int b = 1; @Deprecated static int c = 1; }
class X7 { @Stateless static class In { static int a; } }
class X8 implements Runnable, EJBHome { static int a; }
class X9 implements EJBHome { public void m() { class L { static int a; } } static class In { static int b; } }
