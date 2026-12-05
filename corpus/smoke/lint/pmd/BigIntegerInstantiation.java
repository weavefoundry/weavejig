package pmd;

import java.math.*;
class BigIntegerInstantiation {
  Object a = new BigDecimal(1L);
  Object b = new BigDecimal(0L);
  Object c = new BigDecimal(10l);
  Object d = new BigDecimal(2L);
  Object e = new BigDecimal(1.0);
  Object f = new BigDecimal("1.0");
  Object g = new BigDecimal(0x1);
  Object h = new BigDecimal(01);
  Object i = new BigDecimal(1_0);
  Object j = new BigDecimal(0.0);
  Object k = new BigInteger("0");
}
