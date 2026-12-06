package com.example.smoke.lint.takeover;

@interface B { int a() default 0; }
@interface A { int[] x() default {}; int y() default 0; B[] b() default {}; String[] value() default {}; }

@A(x = {1})
class AU1 {}
@A(x = {1}, y = 2)
class AU2 {}
@A(b = {@B})
class AU3 {}
@A(b = {@B}, y = 2)
class AU4 {}
@A({"1"})
class AU5 {}
@A(b = { @B(a = 1) })
class AU6 {}
@A(value = {"1"}, y = 2)
class AU7 {}
@A(y = 2, x = {1})
class AU8 {}
@A(b = { @B(a = 1) }, y = 2)
class AU9 {}
@A(value = {"1"})
class AU10 {}
@A(x = {1,})
class AU11 {}
@A(y = 2, b = @B(a = 1))
class AU12 {}
@A(y = 2, x = {
  1 })
class AU13 {}
@A({"a",})
class AU14 {}
@A(b = {@B,})
class AU15 {}
@A(b = {@B, @B})
class AU16 {}
@A(x = {})
class AU17 {}
@interface W { B[] value() default {}; }
@W({@B})
class AU18 {}
@W({@B(a = 1)})
class AU19 {}
@W(value = {@B})
class AU20 {}
