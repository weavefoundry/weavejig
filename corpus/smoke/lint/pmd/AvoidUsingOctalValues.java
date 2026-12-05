package pmd;

class AvoidUsingOctalValues {
  int a = 0_0;
  int b = 01_2;
  int c = 0_1;
  int d = 00;
  int e = 012;
  long f = 012L;
  int g = 0;
}
