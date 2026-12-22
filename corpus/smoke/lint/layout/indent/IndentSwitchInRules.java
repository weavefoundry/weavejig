class IndentSwitchInRules {
    String m(int kx, int auth) {
        return switch (kx) {
            case 1 -> "a";
            case 2 -> switch (auth) {
                case 1 -> "b" + "c";
                default -> "d";
            };
            case 3 -> {
                yield switch (auth) {
                    case 1 -> "b";
                    default -> "d";
                };
            }
            default -> switch (auth) {
                case 1:
                    yield "b";
                default:
                    yield "d";
            };
        };
    }

    void n(int kx, int auth) {
        switch (kx) {
            case 1 -> foo(switch (auth) {
                case 1 -> "b";
                default -> "d";
            });
            case 2 -> x = switch (auth) {
                case 1 -> "b";
                default -> "d";
            };
            default -> {
            }
        }
        String s = switch (kx) {
            case 2 -> switch (auth) {
                case 1 -> "b";
                default -> "d";
            };
            default -> "e";
        };
    }
}
