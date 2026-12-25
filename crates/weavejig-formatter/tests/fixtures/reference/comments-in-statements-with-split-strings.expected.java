class A {
  void f8() {
    c(() -> {
      if (b) {
        b(
            "reviveQueueId={}, can not get biz msg, topic:{}, qid:{}, offset:{}, brokerName:{},"
                + " info:{}, retry:{}, then continue");
        return new Pair<>(
            msgOffset,
            !rst.getRight()); // Pair.object2 means OK or not, Triple.right value means needRetry
        // and more words
      }
      y();
    });
  }

  void f9() {
    c(() -> {
      if (b) {
        return new Pair<>(
            msgOffset,
            !rst.getRight()); // Pair.object2 means OK or not, Triple.right value means needRetry
        // and more words
      }
      b(
          "reviveQueueId={}, can not get biz msg, topic:{}, qid:{}, offset:{}, brokerName:{},"
              + " info:{}, retry:{}, then continue");
    });
  }

  void f12() {
    x =
        new X() {
          void f() {
            if (b) {
              b(
                  "reviveQueueId={}, can not get biz msg, topic:{}, qid:{}, offset:{},"
                      + " brokerName:{}, info:{}, retry:{}, then continue");
              return new Pair<>(
                  msgOffset,
                  !rst.getRight()); // Pair.object2 means OK or not, Triple.right value means
              // needRetry and more words
            }
          }
        };
  }

  void f13() {
    x =
        new X() {
          void f() {
            if (b) {
              return new Pair<>(
                  msgOffset,
                  !rst.getRight()); // Pair.object2 means OK or not, Triple.right value means
              // needRetry and more words
            }
          }

          String x =
              "reviveQueueId={}, can not get biz msg, topic:{}, qid:{}, offset:{}, brokerName:{},"
                  + " info:{}, retry:{}, then continue";
        };
  }

  void f14() {
    c(() -> {
      if (b) {
        b(
            "reviveQueueId={}, can not get biz msg, topic:{}, qid:{}, offset:{}, brokerName:{},"
                + " info:{}, retry:{}, then continue");
      }
      if (a) {
        return new Pair<>(
            msgOffset,
            !rst.getRight()); // Pair.object2 means OK or not, Triple.right value means needRetry
        // and more words
      }
    });
  }

  void f15() {
    c(
        () -> {
          if (b) {
            b(
                "reviveQueueId={}, can not get biz msg, topic:{}, qid:{}, offset:{}, brokerName:{},"
                    + " info:{}, retry:{}, then continue");
          }
        },
        () -> {
          if (a) {
            return new Pair<>(
                msgOffset,
                !rst.getRight()); // Pair.object2 means OK or not, Triple.right value means
            // needRetry and more words
          }
        });
  }

  void f16() {
    c(
        "reviveQueueId={}, can not get biz msg, topic:{}, qid:{}, offset:{}, brokerName:{},"
            + " info:{}, retry:{}, then continue",
        () -> {
          if (a) {
            return new Pair<>(
                msgOffset,
                !rst.getRight()); // Pair.object2 means OK or not, Triple.right value means
            // needRetry and more words
          }
        });
  }

  void g() {
    y = f(a, b);
    return new Pair<>(
        msgOffset,
        !rst
            .getRight()); // Pair.object2 means OK or not, Triple.right value means needRetry and
    // more words
    b(
        "reviveQueueId={}, can not get biz msg, topic:{}, qid:{}, offset:{}, brokerName:{},"
            + " info:{}, retry:{}, then continue");
    b(
        "reviveQueueId={}, can not get biz msg, topic:{}, qid:{}, offset:{}, brokerName:{},"
            + " info:{},"
            + " retry:{},"
            + " then"
            + " continue"); // Pair.object2 means OK or not, Triple.right value means needRetry and more words and yet more words than that, as they come
    y();
  }
}
