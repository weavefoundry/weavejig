package a.b;

import java.util.List;
import java.util.Map;

@Deprecated
@SuppressWarnings(
    "x")
public class IndentDeclarations<T>
    extends Object
    implements Runnable,
        Comparable<IndentDeclarations<T>> {
    private static final int A = 1;
    private int b,
        c;

    @Deprecated
    int d;
    @Deprecated int e;
    private
        static
        int f;
    List<String> g =
        null;
    int[] h = {
        1, 2,
        3
    };
    int[][] i = {
        {1, 2},
        {
            3
        }
    };
    int[] j =
    {
        1
    };

    @Override
    public void run() {
        int x = 1;
        if (x > 0) {
            x++;
        } else if (x < 0) {
            x--;
        } else {
            x = 0;
        }
        if (x > 1
            && x < 5) {
            return;
        }
        if (x > 1)
            x++;
        else
            x--;
        if (x > 1)
        {
            x++;
        }
        else
        {
            x--;
        }
        for (int i = 0; i < 10; i++) {
            x += i;
        }
        for (int i = 0;
            i < 10;
            i++) {
            x += i;
        }
        for (String s : List.of("a"))
            x++;
        while (x > 0) {
            x--;
        }
        do {
            x++;
        } while (x < 3);
        do
            x++;
        while (x < 3);
        try {
            x = 1;
        } catch (RuntimeException e) {
            x = 2;
        } finally {
            x = 3;
        }
        try (AutoCloseable r = null;
            AutoCloseable q = null) {
            x = 1;
        }
        catch (Exception e) {
            x = 2;
        }
        finally {
            x = 3;
        }
        synchronized (this) {
            x = 4;
        }
        label:
        for (;;) {
            break label;
        }
        {
            x = 5;
        }
        return;
    }

    void sw(int x) {
        switch (x) {
            case 1:
                x = 2;
                break;
            case 2: {
                x = 3;
            }
            case 3:
            case 4:
                x = 5;
            default:
                break;
        }
        int y = switch (x) {
            case 1 -> 2;
            case 2 ->
                3;
            default -> {
                yield 3;
            }
        };
        switch (x) {
            case 1 -> x = 2;
            default -> {
                x = 3;
            }
        }
    }

    void expr(int a,
        int b)
        throws RuntimeException {
        String s =
            "a"
                + "b";
        s = "a"
            + "b";
        foo(1,
            2);
        foo(
            1,
            2
        );
        this.foo(1, 2)
            .bar();
        List.of(1)
            .stream()
            .map(v -> {
                return v;
            })
            .count();
        Runnable r = () -> {
            foo(1, 2);
        };
        Runnable q = () ->
            foo(1, 2);
        foo(() -> {
            x();
        }, 2);
        foo(1, () -> {
            x();
        });
        foo(1,
            () -> {
                x();
            });
        Object o = new Object() {
            int f;

            public String toString() {
                return "";
            }
        };
        foo(new Object() {
            int f;
        });
        int[] arr = new int[] {
            1, 2,
        };
        foo(new int[] {
            1,
        });
        boolean t = a > 0
            ? b > 0
            : b < 0;
        Object n = new Foo(
            1,
            2);
        int z = (int)
            x;
        return;
    }

    static {
        int q = 1;
    }

    {
        int q = 2;
    }

    IndentDeclarations() {
        super();
    }

    IndentDeclarations(int a)
    {
        this();
    }

    public <U> U generic(
        U u) {
        return u;
    }

    abstract void abs(int a,
        int b);

    enum E {
        A,
        B {
            void m() {}
        },
        C(1,
            2);

        void m() {}
    }

    interface I {
        void m();

        default void n() {
            m();
        }
    }

    @interface An {
        int v() default 1;
        String[] w() default {
            "a"
        };
    }

    record R(int a,
        int b) {
        R {
            a = 1;
        }
    }

    @An(v = 1,
        w = {
            "a",
            "b"
        })
    static class Nested
    {
        int f;
    }
}

class Other {
}
