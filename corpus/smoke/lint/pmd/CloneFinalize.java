package probe.pmd;

import java.util.ArrayList;

/** Probes for the PMD rules about clone and finalize. */
public class CloneFinalize {

  // --- finalize ---

  static class NoSuper {
    @Override
    protected void finalize() throws Throwable {
      System.out.println();
    }
  }

  static class SuperFirst {
    @Override
    protected void finalize() throws Throwable {
      super.finalize();
      System.out.println();
    }
  }

  static class SuperLast {
    @Override
    protected void finalize() throws Throwable {
      System.out.println();
      super.finalize();
    }
  }

  static class SuperInFinally {
    @Override
    protected void finalize() throws Throwable {
      try {
        System.out.println();
      } finally {
        super.finalize();
      }
    }
  }

  static class SuperInTryBody {
    @Override
    protected void finalize() throws Throwable {
      try {
        super.finalize();
      } finally {
        System.out.println();
      }
    }
  }

  static class OnlySuper {
    @Override
    protected void finalize() throws Throwable {
      super.finalize();
    }
  }

  static class Empty {
    @Override
    protected void finalize() {}
  }

  static class EmptyCommented {
    protected void finalize() {
      // nothing
    }
  }

  static class PublicFinalize {
    @Override
    public void finalize() throws Throwable {
      System.out.println();
      super.finalize();
    }
  }

  static class PackageFinalize {
    void finalize(int x) {}

    void finalize(int x, int y) {
      System.out.println();
    }
  }

  static class PrivateOverload {
    private int finalize(String reason) {
      return 0;
    }
  }

  static class Callers {
    void run(Object other) throws Throwable {
      finalize();
      this.finalize();
      super.finalize();
      other.hashCode();
      new Empty().finalize();
      finalize(1);
    }

    void finalize(int x) {}

    @Override
    protected void finalize() throws Throwable {
      System.out.println();
      super.finalize();
    }
  }

  interface WithFinalize {
    void finalize(int x);
  }

  static class StaticFinalize {
    static void finalize(int x) {}
  }

  // --- clone ---

  static class ProtectedClone implements Cloneable {
    @Override
    protected Object clone() throws CloneNotSupportedException {
      return super.clone();
    }
  }

  static class PublicObjectClone implements Cloneable {
    @Override
    public Object clone() throws CloneNotSupportedException {
      return super.clone();
    }
  }

  static class Covariant implements Cloneable {
    @Override
    public Covariant clone() throws CloneNotSupportedException {
      return (Covariant) super.clone();
    }
  }

  static class PackageClone implements Cloneable {
    @Override
    PackageClone clone() {
      return this;
    }
  }

  static class NotCloneable {
    @Override
    public Object clone() throws CloneNotSupportedException {
      return super.clone();
    }
  }

  static class NotCloneableProtected {
    @Override
    protected NotCloneableProtected clone() throws CloneNotSupportedException {
      return (NotCloneableProtected) super.clone();
    }
  }

  static final class Refusing {
    @Override
    public Object clone() throws CloneNotSupportedException {
      throw new CloneNotSupportedException();
    }
  }

  static class RefusingNotFinal {
    @Override
    public final Object clone() throws CloneNotSupportedException {
      throw new CloneNotSupportedException();
    }
  }

  static class RefusingOpen {
    @Override
    public Object clone() throws CloneNotSupportedException {
      throw new CloneNotSupportedException();
    }
  }

  static class WithNew implements Cloneable {
    @Override
    public WithNew clone() {
      return new WithNew();
    }
  }

  static class WithNewOther implements Cloneable {
    @Override
    public WithNewOther clone() {
      Object other = new Object();
      try {
        return (WithNewOther) super.clone();
      } catch (CloneNotSupportedException e) {
        throw new AssertionError(other);
      }
    }
  }

  static final class FinalWithNew implements Cloneable {
    @Override
    public FinalWithNew clone() {
      return new FinalWithNew();
    }
  }

  static class ExtendsCloneable extends ArrayList<String> {
    @Override
    public Object clone() {
      return super.clone();
    }
  }

  static class ExtendsLocal extends Covariant {
    @Override
    public Covariant clone() throws CloneNotSupportedException {
      return super.clone();
    }
  }

  static class CloneWithParameter implements Cloneable {
    public Object clone(int depth) {
      return null;
    }
  }

  interface CloneableInterface extends Cloneable {
    Object clone();
  }

  static class Generic<T> implements Cloneable {
    @Override
    public Generic<T> clone() {
      return null;
    }
  }

  enum Kind {
    ONE;

    Object copy() throws CloneNotSupportedException {
      return clone();
    }
  }

  static class ArrayClone implements Cloneable {
    int[] data = new int[0];

    @Override
    public ArrayClone clone() {
      ArrayClone copy = new ArrayClone();
      copy.data = data.clone();
      return copy;
    }
  }
}
