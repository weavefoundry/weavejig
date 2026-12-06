package com.example.smoke.lint.takeover;

class ArrayElementsAndBraces {
    static int f(int a, int b) { return a + b; }
    Object[] a = {
        1,
        new StringBuilder("x").append(1,
            2) };
    int[] b = { 1, 2
        + 3
    };
    int[] c = {
        1,
        2
            + 3 };
    int[] d = {
        1,
        f(
            1, 2) };
    int[] e = {
        1,
        f(1,
            2) };
    Object[] g = {
        1,
        new int[] {
            1 } };
    Object[] h = { 1, new int[] {
            1 }
    };
    int[] i = { 1, f(
            1, 2)
    };
    int[] j = { 1, f(1,
            2)
    };
    int[] k = { 1, 2 +
        3
    };
    String[] l = {
        "a",
        "b"
            .trim() };
    String[] m = { "a", "b"
            .trim()
    };
    Object[] n = { 1, new StringBuilder("x").append(1,
            2)
    };
    Object[] o = { 1, new StringBuilder("x")
            .append(1, 2)
    };
}
