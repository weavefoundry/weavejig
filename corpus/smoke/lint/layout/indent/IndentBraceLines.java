class IndentBraceLines
  {
    void m(int x)
      {
        if (x > 0)
          {
            x++;
          }
        else {
            x--;
        }
        while (x > 0)
          {
            x--;
          }
        Runnable r = new Runnable()
          {
            public void run()
              {
                int y = 0;
              }
          };
      }
    int f;
    static
      {
        int z = 0;
      }
    class D
      {
        int g;
        void n()
          {
            int w = 0;
          }
      }
    enum E
      {
        A, B;
        void n()
          {
            int w = 0;
          }
      }
  }
interface I
  {
    void m();
    default void n()
      {
        int w = 0;
      }
  }
