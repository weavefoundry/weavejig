package com.example.smoke.lint.takeover;

/** A record. */
public record JavadocMethodScopes(int a, int b) {
  /**
   * Adds.
   */
  public static JavadocMethodScopes inc(String key, JavadocMethodScopes count) {
    return count;
  }

  /**
   * Adds.
   * @param key: the key
   * @param count, the count
   * @return it
   */
  public JavadocMethodScopes inc2(String key, JavadocMethodScopes count) {
    return count;
  }

  /**
   * Adds.
   * @param key. the key
   * @param count- the count
   * @return it
   */
  public JavadocMethodScopes inc3(String key, JavadocMethodScopes count) {
    return count;
  }

  /**
   * Adds.
   * @param key) the key
   * @param count; the count
   * @param other the count
   * @return it
   */
  public JavadocMethodScopes inc4(String key, JavadocMethodScopes count) {
    return count;
  }

  /** In a class. */
  public static class C {
    /**
     * Adds.
     */
    public static JavadocMethodScopes inc(String key, JavadocMethodScopes count) {
      return count;
    }
  }
  /** In an interface. */
  public interface I {
    /**
     * Adds.
     */
    JavadocMethodScopes inc(String key, JavadocMethodScopes count);
  }
  /** Compact. */
  public JavadocMethodScopes {
  }
  /**
   * Ctor.
   */
  public JavadocMethodScopes(int a) {
    this(a, 0);
  }
}
/** A class. */
class JC {
  /**
   * Adds.
   */
  public static JavadocMethodScopes inc(String key, JavadocMethodScopes count) {
    return count;
  }
  /** A nested record. */
  public record R(int z) {
    /**
     * Adds.
     */
    public JavadocMethodScopes inc(String key, JavadocMethodScopes count) {
      return count;
    }
    /** In a class. */
    public static class C {
      /**
       * Adds.
       */
      public static JavadocMethodScopes inc(String key, JavadocMethodScopes count) {
        return count;
      }
    }
  }
}
