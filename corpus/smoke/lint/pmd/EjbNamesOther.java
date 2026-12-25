package a;
import jakarta.ejb.*;
import org.x.SessionBean;
interface Foo2 extends EJBLocalHome { }
interface Foo3 extends EJBLocalObject { }
class Foo10 implements SessionBean { static int a; }
interface FooBean extends EJBObject { }
interface Foo19 extends EJBHome { }
@Stateless class Foo25 { static int a; }
