import java.math.BigDecimal;

class Literals {
  String[] addresses = {
    "127.0.0.1",
    "0.0.0.0",
    "255.255.255.255",
    "256.1.1.1",
    "1.2.3",
    "1.2.3.4.5",
    "::1",
    "::",
    "2001:db8::ff00:42:8329",
    "2001:0db8:0000:0000:0000:ff00:0042:8329",
    "1:2:3:4:5:6:7",
    "1:2:3:4:5:6:7:8:9",
    "::ffff:192.0.2.128",
    "::1.2.3.4",
    "fe80::",
    "not an address 10.0.0.1",
    "10.0.0.1 ",
    "12:34",
    "abc::xyz",
    "1::2::3",
  };

  int octal = 012;
  int zero = 0;
  int single = 07;
  long octalLong = 0777L;
  int hex = 0x12;
  int binary = 0b101;
  int underscored = 0_12;
  double notOctal = 012.5;
  int decimal = 120;

  double d = 0.1;
  float f = 0.1f;
  Double boxed = 0.1;
  BigDecimal fromLiteral = new BigDecimal(0.1);
  BigDecimal fromFloat = new BigDecimal(1.5f);
  BigDecimal fromString = new BigDecimal("0.1");
  BigDecimal fromInt = new BigDecimal(1);
  BigDecimal fromLong = new BigDecimal(1L);
  BigDecimal fromVariable = new BigDecimal(d);
  BigDecimal fromFloatVariable = new BigDecimal(f);
  BigDecimal fromBoxed = new BigDecimal(boxed);
  BigDecimal fromConstant = new BigDecimal(Double.MAX_VALUE);
  BigDecimal fromNegated = new BigDecimal(-Double.MAX_VALUE);
  BigDecimal fromNegativeLiteral = new BigDecimal(-0.5);
  BigDecimal fromValueOf = BigDecimal.valueOf(0.1);

  BigDecimal local(double parameter, int whole, String text) {
    double local = 2.5;
    BigDecimal a = new BigDecimal(parameter);
    BigDecimal b = new BigDecimal(local);
    BigDecimal c = new BigDecimal(whole);
    BigDecimal e = new BigDecimal(text);
    BigDecimal g = new BigDecimal(parameter, java.math.MathContext.DECIMAL32);
    return a.add(b).add(c).add(e).add(g);
  }

  String escapes = "\128" + "\038" + "\12" + "\0" + "\1289" + "\400" + "\377" + "\08" + "\\128" + "\n8";
  char escape = '\12';
}
