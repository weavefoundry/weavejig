class IndentBracelessLabels {
    int m(int x, int[] a) throws Exception {
        assert x > 0;
        ;
        assert x > 0
            : "m";
        if (x > 0)
            x++;
        else
            if (x < 0)
                x--;
            else
                x++;
        if (x > 0) {
            x++;
        } else
            if (x < 0) {
                x--;
            }
        label:
        for (int o : a)
            label2:
            while (x > 0)
                x--;
        label3: x++;
        for (int o : a)
            label4:
            {
                x--;
            }
        for (int o : a)
            {
                x--;
            }
        for (int o : a) x++;
        if (x > 0) x++; else
            x--;
        return x;
    }
}
