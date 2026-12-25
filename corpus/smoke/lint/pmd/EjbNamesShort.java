package a;
import javax.ejb.EJBLocalHome; import javax.ejb.EJBLocalObject; import javax.ejb.SessionBean; import javax.ejb.MessageDrivenBean; import javax.ejb.EntityBean; import javax.ejb.EJBObject; import javax.ejb.EJBHome; import javax.ejb.Stateless; import javax.ejb.Stateful; import javax.ejb.Singleton; import javax.ejb.MessageDriven; import javax.ejb.Startup; 
interface FooLocalHome extends EJBLocalHome { }
interface FooHome2 extends EJBLocalHome { }
interface Foo3 extends javax.ejb.EJBLocalHome, Other { }
interface Foo4 extends Other, EJBLocalHome { }
class Foo5 implements EJBLocalHome { }
class Foo6 extends EJBLocalHome { }
interface FooLocal extends EJBLocalObject { }
interface Foo7 extends EJBLocalObject { }
class Foo8 implements EJBLocalObject { }
abstract class Foo9 extends EJBLocalObject { }
class SomeBean implements SessionBean { }
class Foo10 implements SessionBean { }
class Foo11 implements MessageDrivenBean { }
class Foo12 extends Other implements Other2, MessageDrivenBean { }
class Foo13 extends SessionBean { }
interface Foo14 extends SessionBean { }
abstract class Foo15 implements javax.ejb.SessionBean { }
class Foo16 implements EntityBean { }
@Stateless class Foo17 { }
@MessageDriven class Foo18 { }
interface FooSession extends EJBObject { }
interface FooEJB extends EJBObject { }
interface FooBean extends EJBObject { }
interface FooFine extends EJBObject { }
class FooXBean implements EJBObject { }
abstract class FooYBean extends EJBObject { }
interface Foobean extends EJBObject { }
interface FooHome extends EJBHome { }
interface Foo19 extends EJBHome { }
class Foo20 implements EJBHome { }
interface Session extends EJBObject { }
interface Home extends EJBHome { }
record Foo21(int a) implements SessionBean { }
enum Foo22 implements SessionBean { A }
@interface Foo23 { }
class Foo24 { Object o = new SessionBean() { }; class Foo25 implements SessionBean { } interface Foo26 extends EJBHome { } }
interface Sub extends FooHome { }
class Foo27 extends SomeBean { }
