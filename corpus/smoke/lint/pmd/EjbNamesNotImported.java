package a;
interface Foo2 extends EJBLocalHome { }
interface Foo3 extends javax.ejb.EJBLocalObject { }
class Foo10 implements SessionBean { }
interface FooBean extends EJBObject { }
interface Foo19 extends EJBHome { }
interface Foo20 extends jakarta.ejb.EJBHome { }
interface Foo21 extends org.x.EJBHome { }
class Foo22 extends javax.ejb.EJBObject { static int a; }
@Stateless class Foo23 { static int a; }
@javax.ejb.Stateless class Foo24 { static int a; }
@jakarta.ejb.Stateless class Foo25 { static int a; }
