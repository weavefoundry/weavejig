class IndentBracelessBodies {
    int m(int x, int[] a) throws Exception {
        for (int o : a)
            if (o == 0)
                throw new Exception();
        for (int o : a)
            while (o == 0)
                x++;
        if (x > 0)
            for (int o : a)
                x += o;
        else
            do
                x++;
            while (x < 0);
        while (x > 0)
            try {
                x--;
            } finally {
                x++;
            }
        if (x > 0)
            switch (x) {
                case 1:
                    break;
                default:
            }
        if (x > 0)
            synchronized (this) {
                x++;
            }
        else
            return x;
        for (;;)
            if (x > 0)
                break;
            else
                continue;
        if (x > 0)
            x++;
        else if (x < 0)
            x--;
        else
            m(x, a);
        while (x > 0)
            if (x > 1)
                if (x > 2)
                    x--;
        if (x > 0)
            assert x > 0;
        if (x > 0)
            label:
            x++;
        if (x > 0)
            yield2();
        if (x > 0)
            throw new Exception();
        if (x > 0)
            new C().m(x, a);
        if (x > 0)
            ;
        return x;
    }
    void yield2() {}
}
