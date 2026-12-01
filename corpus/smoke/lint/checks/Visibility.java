package com.example.smoke.lint.checks;

public class Visibility {
  public static final int pubBad = 1; protected static final int protBad = 1; static final int pkgBad = 1; private static final int privBad = 1;
  public int Pub_f; protected int Prot_f; int Pkg_f; private int Priv_f;
  public static int Pub_s; protected static int Prot_s; static int Pkg_s; private static int Priv_s;
  public void Pub_m() {} protected void Prot_m() {} void Pkg_m() {} private void Priv_m() {}
  public class pub_t {} protected class prot_t {} class pkg_t {} private class priv_t {}
  interface I { int ifaceBad = 1; void Iface_m(); class iface_t {} }
}
