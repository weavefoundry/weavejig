package pmd;

import javax.crypto.spec.IvParameterSpec;
import javax.crypto.spec.SecretKeySpec;

@SuppressWarnings("unchecked")
class LiteralUse {
  static final int SHORT = 1234;
  static final int LONG = 1234567;
  static final int GROUPED = 1_234_567;
  static final int BADLY_GROUPED = 12_34_567;
  static final long WITH_SUFFIX = 10000000L;
  static final int HEX = 0xFFFFFFF;
  static final double FRACTION = 3.1415926;
  static final double GROUPED_FRACTION = 3.141_592_6;
  static final double EXPONENT = 12345.0e10;
  static final float FLOAT = 1234567f;

  @SuppressWarnings("unchecked")
  void annotated() {}

  @SuppressWarnings("unchecked")
  void annotatedAgain() {}

  @SuppressWarnings("unchecked")
  void annotatedOnceMore() {}

  void repeat() {
    String a = "repeated";
    String b = "repeated";
    String c = "repeated";
    String d = "repeated";
    String e = "thrice";
    String f = "thrice";
    String g = "thrice";
    String h = "ab";
    String i = "ab";
    String j = "ab";
    String k = "ab";
    String l = "ab";
  }

  void keys(byte[] secret, String text) throws Exception {
    SecretKeySpec fromArray = new SecretKeySpec(new byte[] {1, 2, 3, 4}, "AES");
    SecretKeySpec fromString = new SecretKeySpec("0123456789abcdef".getBytes(), "AES");
    SecretKeySpec fromParameter = new SecretKeySpec(secret, "AES");
    byte[] local = {5, 6, 7, 8};
    SecretKeySpec fromLocal = new SecretKeySpec(local, "AES");
    SecretKeySpec fromText = new SecretKeySpec(text.getBytes(), "AES");
  }

  void vectors(byte[] random) {
    IvParameterSpec fixed = new IvParameterSpec(new byte[16]);
    IvParameterSpec literal = new IvParameterSpec("0000000000000000".getBytes());
    IvParameterSpec fromRandom = new IvParameterSpec(random);
    byte[] zeros = new byte[] {0, 0, 0, 0};
    IvParameterSpec fromLocal = new IvParameterSpec(zeros);
  }
}
