import java.util.*;
import static org.x.Hashing.*;
import static java.nio.charset.StandardCharsets.US_ASCII;
class CaseConversions2 {
  void m(int i, char c, long l, Object o, org.x.F f) {
    s(Integer.toHexString(i).toUpperCase());
    s(Integer.toHexString(c).toUpperCase());
    s("a" + Integer.toHexString(c).toUpperCase() + "b");
    s(Long.toHexString(l).toUpperCase());
    s(Integer.toString(i).toUpperCase());
    s(Integer.toString(i, 16).toUpperCase());
    s(Long.toString(l, 16).toUpperCase());
    s(Integer.toOctalString(i).toUpperCase());
    s(Double.toHexString(1.0).toUpperCase());
    s(Float.toHexString(1f).toUpperCase());
    s(String.valueOf(i).toUpperCase());
    s(farm().hash("foo", US_ASCII).toString().toUpperCase());
    s(f.hash("foo", US_ASCII).toString().toUpperCase());
    s(f.toString().toUpperCase());
    s(X.Y.toString().toUpperCase());
    s(f.y.toString().toUpperCase());
    s(farm().toString().toUpperCase());
    s(o.toString().toLowerCase());
  }
}
