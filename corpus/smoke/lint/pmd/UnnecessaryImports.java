package com.example.smoke.lint.pmd;

import java.io.File;
import java.io.File;
import java.io.IOException;
import java.lang.String;
import java.lang.reflect.Method;
import java.lang.*;
import java.util.ArrayList;
import java.util.Collection;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.Map.Entry;
import java.util.Set;
import java.util.SortedMap;
import java.util.TreeMap;
import java.util.function.Function;
import com.example.smoke.lint.pmd.Other;
import com.example.smoke.lint.pmd.*;
import com.example.smoke.lint.pmd.sub.Deeper;
import static java.util.Collections.emptyList;
import static java.util.Collections.emptyMap;
import static java.util.Collections.emptySet;
import static java.util.Objects.requireNonNull;
import static java.lang.Math.max;
import static java.lang.Math.PI;
import static java.lang.Integer.MAX_VALUE;
import static com.example.smoke.lint.pmd.Other.helper;
import static com.example.smoke.lint.pmd.UnnecessaryUnnecessaryImports.own;

/**
 * Uses {@link Collection} and {@linkplain Set a set}, {@link UnnecessaryImports#run(SortedMap, int)}, and
 * {@value Integer#MAX_VALUE}.
 *
 * @see TreeMap#put(Object, Object)
 */
class UnnecessaryImports {
  File f;
  List<String> list = emptyList();
  double pi = PI;

  /**
   * Runs.
   *
   * @param m a HashMap, in words only
   * @throws IOException never
   * @see Function
   */
  Object run(Object m, int n) {
    Entry<String, String> e = null;
    return requireNonNull(e) + emptySet().toString() + max(1, n);
  }

  static void own() {}
}
