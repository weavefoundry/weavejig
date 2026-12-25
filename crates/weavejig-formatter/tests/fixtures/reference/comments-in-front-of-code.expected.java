class A803 {
  void f() {
    return
    /* why */ 1;
  }
}

class A804 {
  void f() {
    a += b
    /* why */ ;
  }
}

class A805 {
  void f() {
    a += b;
    /* why */
  }
}

class A806 {
  void f() {

    /* why */ a();
  }
}

class A807 {
  void f() {
    while (a)
    /* why */ {
      b();
    }
  }
}

class A808 {
  void f() {
    synchronized
    /* why */ (a) {
    }
  }
}

class A809 {
  void f() {
    int q = x::/* why */ new;
  }
}

class A810 {
  void f() {
    throw
    /* why */ new A();
  }
}

class A811 {
  void f() {
    super./* why */ a();
  }
}

class A812 {
  void f() {
    a/* why */ (1);
  }
}

class A813 {
  void f() {
    a(1/* why */ );
  }
}

class A814 {
  void f() {
    a(/* why */ );
  }
}

class A815 {
  void f() {
    a(/* why */ 1);
  }
}

class A816 {
  void f() {
    int /* why */ a;
  }
}

class A817 {
  void f() {
    a./* why */ b();
  }
}

class A818 {
  void f() {
    a/* why */ .b();
  }
}

class A819 {
  void f() {
    if /* why */ (a) {}
  }
}

class A820 {
  void f() {
    if (/* why */ a) {}
  }
}

class A821 {
  void f() {
    if (a) {
    }
    /* why */ else {
    }
  }
}

class A822 {
  void f() {
    a = _ /* why */ -> 1;
  }
}

class A823 {
  void f() {
    a = b /* why */ + c;
  }
}

class A824 {
  void f() {
    a = b + /* why */ c;
  }
}

class A825 {
  void f() {
    a = /* why */ b;
  }
}

class A826 {
  void f() {
    a /* why */ = b;
  }
}

class A827 {
  void f() {
    new /* why */ A();
  }
}

class A828 {
  void f() {
    new A/* why */ ();
  }
}

class A829 {
  void f() {
    a = b[/* why */ 1];
  }
}

class A830 {
  void f() {
    a = b[1/* why */ ];
  }
}

class A831 {
  void f() {
    break /* why */ a;
  }
}

class A832 {
  void f() {
    a = !/* why */ b;
  }
}

class A833 {
  void f() {
    a = (A) /* why */ b;
  }
}

class A834 {
  void f() {
    a = (/* why */ A) b;
  }
}

class A835 {
  void f() {
    a = (/* why */ b);
  }
}

class A836 {
  void f() {
    a = (b/* why */ );
  }
}

class A837 {
  void f() {
    do
    /* why */ {} while (a);
  }
}

class A838 {
  void f() {
    {
      /* why */ }
  }
}

class A839 {
  void f() {
    {
      a();
      /* why */ b();
    }
  }
}

class A840 {
  void f() {
    for (/* why */ int a : b) {}
  }
}

class A841 {
  void f() {
    for (int a /* why */ : b) {}
  }
}

class A842 {
  void f() {
    for (int a : /* why */ b) {}
  }
}

class A843 {
  void /* why */ f() {}
}

class A844 {
  void f/* why */ () {}
}

class A845 {
  void f(/* why */ ) {}
}

class A846 {
  void f() /* why */ {}
}

class A847 {
  void f() /* why */ {
    a();
  }
}

class A848 {

  /* why */ void f() {}
}

class A849 {
  public
  /* why */ void f() {}
}

class A850 {
  void f(int a/* why */ ) {}
}

class A851 {
  void f(int /* why */ a) {}
}

class A852 {
  void f(/* why */ int a) {}
}

class A853 {
  void f(int a, /* why */ int b) {}
}

class A854 {
  void f(int a/* why */ , int b) {}
}

class A855 {
  int /* why */ a;
}

class A856 {
  int a/* why */ ;
}

class A857 {
  int a;
  /* why */
}

class A858 {
  class
  /* why */ A {}
}

class A859 {
  class A
  /* why */ {}
}

class A860 {
  class A /* why */ extends B {}
}

class A861 {
  class A extends /* why */ B {}
}

class A862 {
  void f() /* why */ throws A {}
}

class A863 {
  void f() throws /* why */ A {}
}

class A864 {
  byte[/* why */ ] a;
}

class A865 {
  @A(/* why */ a = 1)
  int a;
}

class A866 {
  @A(a = /* why */ 1)
  int a;
}

class A867 {
  @A(/* why */ 1)
  int a;
}

class A868 {
  @A/* why */ (1)
  int a;
}

class A869 {
  enum E {
    /* why */ A
  }
}

class A870 {
  enum E {
    A
    /* why */ }
}

class A871 {
  enum E {
    A
    /* why */ ,
    B
  }
}

class A872 {
  enum E {
    A,
    /* why */ B
  }
}

class A873 {
  int[] a = {/* why */ 1};
}

class A874 {
  int[] a = {1/* why */ };
}

class A875 {
  int[] a = {/* why */ };
}

class B438 {
  void f() {
    return
    /* name= */ 1;
  }
}

class B439 {
  void f() {
    a += b
    /* name= */ ;
  }
}

class B440 {
  void f() {
    a += b;
    /* name= */
  }
}

class B441 {
  void f() {
    /* name= */ a();
  }
}

class B442 {
  void f() {
    while (a)
    /* name= */ {
      b();
    }
  }
}

class B443 {
  void f() {
    synchronized
    /* name= */ (a) {
    }
  }
}

class B444 {
  void f() {
    int q = x::/* name= */ new;
  }
}

class B445 {
  void f() {
    throw
    /* name= */ new A();
  }
}

class B446 {
  void f() {
    super./* name= */ a();
  }
}

class B447 {
  void f() {
    a/* name= */ (1);
  }
}

class B448 {
  void f() {
    a(1/* name= */ );
  }
}

class B449 {
  void f() {
    a(/* name= */ );
  }
}

class B450 {
  void f() {
    a(/* name= */ 1);
  }
}

class B451 {
  void f() {
    int /* name= */ a;
  }
}

class B452 {
  void f() {
    a./* name= */ b();
  }
}

class B453 {
  void f() {
    a/* name= */ .b();
  }
}

class B454 {
  void f() {
    if /* name= */ (a) {}
  }
}

class B455 {
  void f() {
    if (/* name= */ a) {}
  }
}

class B456 {
  void f() {
    if (a) {
    }
    /* name= */ else {
    }
  }
}

class B457 {
  void f() {
    a = _ /* name= */ -> 1;
  }
}

class B458 {
  void f() {
    a = b /* name= */ + c;
  }
}

class B459 {
  void f() {
    a = b + /* name= */ c;
  }
}

class B460 {
  void f() {
    a = /* name= */ b;
  }
}

class B461 {
  void f() {
    a /* name= */ = b;
  }
}

class B462 {
  void f() {
    new /* name= */ A();
  }
}

class B463 {
  void f() {
    new A/* name= */ ();
  }
}

class B464 {
  void f() {
    a = b[/* name= */ 1];
  }
}

class B465 {
  void f() {
    a = b[1/* name= */ ];
  }
}

class B466 {
  void f() {
    break /* name= */ a;
  }
}

class B467 {
  void f() {
    a = !/* name= */ b;
  }
}

class B468 {
  void f() {
    a = (A) /* name= */ b;
  }
}

class B469 {
  void f() {
    a = (/* name= */ A) b;
  }
}

class B470 {
  void f() {
    a = (/* name= */ b);
  }
}

class B471 {
  void f() {
    a = (b/* name= */ );
  }
}

class B472 {
  void f() {
    do
    /* name= */ {} while (a);
  }
}

class B473 {
  void f() {
    {
      /* name= */ }
  }
}

class B474 {
  void f() {
    {
      a();
      /* name= */ b();
    }
  }
}

class B475 {
  void f() {
    for (/* name= */ int a : b) {}
  }
}

class B476 {
  void f() {
    for (int a /* name= */ : b) {}
  }
}

class B477 {
  void f() {
    for (int a : /* name= */ b) {}
  }
}

class B478 {
  void /* name= */ f() {}
}

class B479 {
  void f/* name= */ () {}
}

class B480 {
  void f(/* name= */ ) {}
}

class B481 {
  void f() /* name= */ {}
}

class B482 {
  void f() /* name= */ {
    a();
  }
}

class B483 {
  /* name= */ void f() {}
}

class B484 {
  public
  /* name= */ void f() {}
}

class B485 {
  void f(int a/* name= */ ) {}
}

class B486 {
  void f(int /* name= */ a) {}
}

class B487 {
  void f(/* name= */ int a) {}
}

class B488 {
  void f(int a, /* name= */ int b) {}
}

class B489 {
  void f(int a/* name= */ , int b) {}
}

class B490 {
  int /* name= */ a;
}

class B491 {
  int a/* name= */ ;
}

class B492 {
  int a;
  /* name= */
}

class B493 {
  class
  /* name= */ A {}
}

class B494 {
  class A
  /* name= */ {}
}

class B495 {
  class A /* name= */ extends B {}
}

class B496 {
  class A extends /* name= */ B {}
}

class B497 {
  void f() /* name= */ throws A {}
}

class B498 {
  void f() throws /* name= */ A {}
}

class B499 {
  byte[/* name= */ ] a;
}

class B500 {
  @A(/* name= */ a = 1)
  int a;
}

class B501 {
  @A(a = /* name= */ 1)
  int a;
}

class B502 {
  @A(/* name= */ 1)
  int a;
}

class B503 {
  @A/* name= */ (1)
  int a;
}

class B504 {
  enum E {
    /* name= */ A
  }
}

class B505 {
  enum E {
    A
    /* name= */ }
}

class B506 {
  enum E {
    A
    /* name= */ ,
    B
  }
}

class B507 {
  enum E {
    A,
    /* name= */ B
  }
}

class B508 {
  int[] a = {/* name= */ 1};
}

class B509 {
  int[] a = {1/* name= */ };
}

class B510 {
  int[] a = {/* name= */ };
}
