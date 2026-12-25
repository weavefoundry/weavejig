package a;
import javax.ejb.EJBLocalHome; import javax.ejb.EJBLocalObject; import javax.ejb.SessionBean; import javax.ejb.MessageDrivenBean; import javax.ejb.EntityBean; import javax.ejb.EJBObject; import javax.ejb.EJBHome; import javax.ejb.Stateless; import javax.ejb.Stateful; import javax.ejb.Singleton; import javax.ejb.MessageDriven; import javax.ejb.Startup; 
class A1 extends EJBObject { static int a; static final int b = 1; int c; private static int d, e; static { } }
class A2 implements EJBObject { static int a; }
class A3 implements EJBLocalHome { static int a; }
class A4 implements EJBHome { static int a; }
class A5 implements EJBLocalObject { static int a; }
class A6 implements SessionBean { static int a; }
class A7 implements MessageDrivenBean { static int a; }
class A8 implements EntityBean { static int a; class In { static int b; } static class In2 { static int c; } Object o = new Object() { static int d; }; }
interface A9 extends EJBHome { int a = 1; static int b = 2; }
@Stateless class B1 { static int a; }
@Stateful class B2 { static int a; }
@Singleton class B3 { static int a; }
@MessageDriven class B4 { static int a; }
@Stateless() enum B5 { A; static int a; }
@Stateless record B6(int x) { static int a; }
@Startup class B7 { static int a; }
@Stateless(name = "x") class B8 extends Foo { @Inject static int a; volatile static int b; void m() { class L { static int z; } } }
class B9 extends A1 { static int a; }
class C1 { static int a; }
