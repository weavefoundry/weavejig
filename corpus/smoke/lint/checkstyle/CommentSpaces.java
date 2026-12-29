package com.example.smoke.lint.checkstyle;
class CommentSpaces {
  int a; //x
  int b; // x
  //
  ///x
  //	x
  void m() { return a;//x
  }
}
