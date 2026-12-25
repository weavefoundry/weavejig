class Fixture {
  class Y {
    String[] a = // comment
        {
      "title", "pppppppppppppppppppppppp", "hhhhhhhhhhhhhhhhhhhhhhhhhhh1", "hhhhhhhhhhhhhhhhhhhhhhh"
    };
    String[] b
        // comment
        = {
      "title", "pppppppppppppppppppppppp", "hhhhhhhhhhhhhhhhhhhhhhhhhhh1", "hhhhhhhhhhhhhhhhhhhhhhh"
    };
    String[] c = { // comment
      "title", "pppppppppppppppppppppppp", "hhhhhhhhhhhhhhhhhhhhhhhhhhh1", "hhhhhhhhhhhhhhhhhhhhhhh"
    };
    String[] d = /* comment */ {
      "title", "pppppppppppppppppppppppp", "hhhhhhhhhhhhhhhhhhhhhhhhhhh1", "hhhhhhhhhhhhhhhhhhhhhhh"
    };

    void f() {
      Type type =
          new TypeToken<B>(getClass()) {}
          // B's bound
          .where(new TypeParameter<B>() {}, (Class) Integer.class).getType();
      Type type =
          new TypeToken<B>(getClass()) {}
          // B's bound
          .where(new TypeParameter<B>() {}, (Class) Integer.class);
      Type type =
          new TypeToken<B>(getClass()) {}.where(new TypeParameter<B>() {}, (Class) Integer.class)
              .getType();
      Type type =
          new TypeToken<B>(getClass())
              // B's bound
              .where(new TypeParameter<B>() {}, (Class) Integer.class)
              .getType();
      new TypeToken<B>(getClass()) {}
      // B's bound
      .where(new TypeParameter<B>() {}, (Class) Integer.class).getType();
      new TypeToken<B>(getClass()) {
        int x;
      }
      // B's bound
      .where(new TypeParameter<B>() {}, (Class) Integer.class).getType();
      new TypeToken<B>(getClass()) {
        int x;
      }.where(1).getType();
      foo(
          new TypeToken<B>(getClass()) {}
          // B's bound
          .where(1).getType());
      foo(
          new TypeToken<B>(getClass()) {}
          // B's bound
          .where(1).getType().foo().bar());
      foo(
          new TypeToken<B>(getClass()) {}
          // B's bound
          .where(1));
    }

    static class T1 {
      final String c;

      // end
      @Nullable
      // tag
      Path path;

      // end
      @Nullable
      // tag
      private Path path;

      // end
      private @Nullable
      // tag
      Path path;
      // end
      @Nullable // tag
      Path path;
      @Nullable /* tag */ Path path;

      @Nullable
      // tag
      void foo() {}

      @Nullable("x")
      // tag
      Path path;

      @Nullable
      // tag
      Path path = 1;

      void g() {
        @Nullable
        // tag
        Path path;
        @Nullable
        // tag
        Path path = 1;
      }
    }
  }

  class Y2 {
    void f() {
      String[]
          inlineContainers = { // pretty-print hint: block tags whose inline children should stay
                               // inline
        "title", "p", "h1", "h2", "h3", "h4", "h5", "h6", "pre", "address", "li", "th", "td",
        "script", "style"
      };
      String[] inlineContainers = { // pretty-print hint: block tags whose inline chil
        "title", "p", "h1", "h2", "h3", "h4", "h5", "h6", "pre", "address", "li", "th", "td",
        "script", "style"
      };
      inlineContainers =
          new String[] { // pretty-print hint: block tags whose inline children should stay inline
            "title", "p", "h1", "h2", "h3", "h4", "h5", "h6", "pre", "address", "li", "th", "td",
            "script", "style"
          };
      String[]
          inlineContainers = { // pretty-print hint: block tags whose inline children should stay
                               // inline
        "title", "p"
      };
      String[]
          inlineContainers = { // pretty-print hint: block tags whose inline children should stay
                               // inline
        "title", "p",
      };
      String[]
          inlineContainers = { // pretty-print hint: block tags whose inline children should stay
                               // inline
        "title", "p"
      };
      String[] a = { // pretty-print hint: block tags whose inline children should stay inline aaa
        "title", "p"
      };
      foo(
          new String
              [] { // pretty-print hint: block tags whose inline children should stay inline aaaaaaa
            "title", "p"
          });
      foo(
          new String[] { // pretty-print hint:
            "title", "p"
          });
    }
  }
}
