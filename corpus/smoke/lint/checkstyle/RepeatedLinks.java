package com.example.smoke.lint.checkstyle;
import java.util.*;
import java.io.*;
import x.y.*;
import static q.r.*;
class RepeatedLinks {
class In { }
/** {@link Foo} {@link x.y.Foo} */
int f0;
/** {@link Foo} {@link java.io.Foo} */
int f1;
/** {@link Foo} {@link java.util.Foo} */
int f2;
/** {@link File} {@link java.io.File} */
int f3;
/** {@link java.io.File} {@link File} */
int f4;
/** {@link java.util.File} {@link File} */
int f5;
/** {@link Foo} {@link q.r.Foo} */
int f6;
/** {@link Foo} {@link java.lang.Foo} */
int f7;
/** {@link Foo#a} {@link x.y.Foo#a} */
int f8;
/** {@link In} {@link java.util.In} */
int f9;
}
class Two { }
