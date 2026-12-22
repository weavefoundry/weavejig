class IndentReturnCalls {
    Object m(Object expr) {
        if (expr instanceof A a) {
            return visitA(a);
        } else if (expr instanceof B b) {
            return visitB(
              build(b.e()), b.d());
        }
        switch (name) {
            case "A",
              "B" -> {
                return visitC(
                  f.name(),
                  g(f.children()));
            }
            default -> {
                return visitC(
                  f.name());
            }
        }
        return visitD(
          f.name());
    }
}
