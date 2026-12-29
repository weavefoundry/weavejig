package a;
import java.util.*;
class ComparedReferences3 { Thread t; Object p; String s; List<String> l; ArrayList<String> al; ComparedReferences3 c; class In extends ComparedReferences3 { } In in;
 void m(Unknown[] ua) {
  x(t == p);
  x(p == t);
  x(t == Thread.currentThread());
  x(s == s);
  x(s == p);
  x(l == l);
  x(al == l);
  x(al == al);
  x(c == p);
  x(in == c);
  x(ua == p);
  x(in == in);
  x(sun() == p);
 } }
