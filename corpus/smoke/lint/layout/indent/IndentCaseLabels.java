class IndentCaseLabels {
    void m(int x) {
        switch (x) {
            case 1,
                2:
                x();
                break;
            case 3
                :
                x();
            default:
        }
        switch (x) {
            case 4,
                5 -> x();
            case 6,
                7 ->
                x();
            case 8,
                9,
                10 -> {
                x();
            }
            default -> x();
        }
        switch (o) {
            case A a
                when a.b() -> x();
            default -> x();
        }
    }
}
