package com.example.smoke.lint.takeover;

import java.util.List;

/** Annotations that suppress warnings, and say which, or do not. */
class SuppressedNothing {
  @SuppressWarnings("")
  int unnamed;

  @SuppressWarnings({"unchecked", ""})
  List<String> some;

  @SuppressWarnings("unchecked")
  List<String> named;

  @SuppressWarnings({})
  int none;

  @SuppressWarnings(value = " ")
  int blank;
}
