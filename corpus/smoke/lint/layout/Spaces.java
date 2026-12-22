package layout;

import java.util.*;  // two spaces before comment

class  Spaces {
  int  a;	int b; int c ;  int d;
  int	tab;
  int e =  1;
  int f  = 1;   // comment
  int g = 1; /* block */  int h;
  int i = 1;  /* block */ int j;
  void m(int  x, int /* c */  y, int  /* c */ z) {  }
  void n() {
    int x = 1;  
    int y  =  2;
    String s = "a  b";	String t = "a	b";
    char c = ' ';  char d = '	';
    /* a */  /* b */
    //  inside comment
    /*  inside  block  */
    /**  javadoc  */  int k;
    foo(  1,  2  );
    if (x == 1)  { }  else  { }
    return ;
  }
  void foo(int a, int b) { }
        int indented;
  String block = """
      a  b
      """;  int after;
  int l;  // c
  int m;	// c
  int o; //  c
  int p;/* c */  int q;
  /* lead */  int r;
  int  /* mid */ s;
  int t /* mid */  ;
}  
