import java.io.IOException;
import java.lang.reflect.GenericArrayType;
import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.lang.reflect.ParameterizedType;
import java.lang.reflect.Type;
import java.lang.reflect.TypeVariable;
import java.lang.reflect.WildcardType;
import java.net.URI;
import java.nio.file.FileSystems;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashSet;
import java.util.List;
import java.util.TreeMap;
import java.util.TreeSet;
import java.util.stream.Collectors;
import java.util.stream.Stream;

/**
 * Writes down the public API of the JDK that runs it, for the linter to look
 * up types in: {@code java JdkApi.java > jdk.txt}. The format is described
 * in {@code types/jdk.rs}.
 */
class JdkApi {
  private static final List<String> MODULES =
      List.of("java.base", "java.logging", "java.management", "java.net.http", "java.sql");

  /** Large packages that few programs have to do with. */
  private static final List<String> LEFT_OUT =
      List.of(
          "java.lang.classfile", "java.lang.constant", "java.lang.foreign", "java.lang.module");

  public static void main(String[] args) throws IOException {
    var classes = new TreeMap<String, Class<?>>();
    var modules = FileSystems.getFileSystem(URI.create("jrt:/")).getPath("modules");
    for (String module : MODULES) {
      for (String tree : List.of("java", "javax")) {
        Path root = modules.resolve(module).resolve(tree);
        if (!Files.exists(root)) {
          continue;
        }
        try (Stream<Path> files = Files.walk(root)) {
          for (Path file : (Iterable<Path>) files::iterator) {
            String name = modules.resolve(module).relativize(file).toString();
            if (name.endsWith(".class") && !name.endsWith("-info.class")) {
              add(name.substring(0, name.length() - ".class".length()).replace('/', '.'), classes);
            }
          }
        }
      }
    }
    classes.values().forEach(JdkApi::print);
  }

  private static void add(String name, TreeMap<String, Class<?>> classes) {
    try {
      Class<?> type = Class.forName(name, false, ClassLoader.getPlatformClassLoader());
      if (isVisible(type) && !isLeftOut(type)) {
        classes.put(type.getCanonicalName(), type);
      }
    } catch (ClassNotFoundException e) {
      throw new IllegalStateException(e);
    }
  }

  private static boolean isLeftOut(Type type) {
    String name = name(type);
    return LEFT_OUT.stream().anyMatch(name::startsWith);
  }

  private static boolean isVisible(Class<?> type) {
    return type.getCanonicalName() != null
        && isApi(type.getModifiers())
        && (type.getDeclaringClass() == null || isVisible(type.getDeclaringClass()));
  }

  private static boolean isApi(int modifiers) {
    return Modifier.isPublic(modifiers) || Modifier.isProtected(modifiers);
  }

  private static void print(Class<?> type) {
    String kind =
        type.isAnnotation() ? "annotation"
            : type.isInterface() ? "interface"
            : type.isEnum() ? "enum"
            : Modifier.isAbstract(type.getModifiers()) ? "abstract"
            : "class";
    // What a class has from one that is not public, it has itself.
    var hidden = new ArrayList<Class<?>>();
    var supertypes = new ArrayList<Type>();
    Class<?> declared = type;
    while (true) {
      supertypes.addAll(Arrays.asList(declared.getGenericInterfaces()));
      Class<?> superclass = declared.getSuperclass();
      if (superclass == null || superclass == Object.class) {
        break;
      }
      if (isVisible(superclass)) {
        supertypes.addFirst(declared.getGenericSuperclass());
        break;
      }
      hidden.add(superclass);
      declared = superclass;
    }
    supertypes.removeIf(JdkApi::isLeftOut);
    System.out.println(
        kind + " " + type.getCanonicalName() + variables(type.getTypeParameters())
            + supertypes.stream().distinct().map(t -> " " + name(t)).collect(Collectors.joining()));
    var members = new TreeSet<String>();
    for (var field : type.getDeclaredFields()) {
      if (isApi(field.getModifiers()) && !field.isSynthetic()) {
        members.add(" " + isStatic(field.getModifiers()) + field.getName() + " " + name(field.getGenericType()));
      }
    }
    for (var constructor : type.getDeclaredConstructors()) {
      if (isApi(constructor.getModifiers()) && !constructor.isSynthetic()) {
        members.add(" new" + parameters(constructor.getGenericParameterTypes(), constructor.isVarArgs()));
      }
    }
    var methods = new ArrayList<Method>(Arrays.asList(type.getDeclaredMethods()));
    hidden.forEach(superclass -> methods.addAll(Arrays.asList(superclass.getDeclaredMethods())));
    var signatures = new HashSet<String>();
    for (Method method : methods) {
      if (isApi(method.getModifiers())
          && !method.isSynthetic()
          && signatures.add(method.getName() + Arrays.toString(method.getParameterTypes()))) {
        boolean isAbstract = type.isInterface() && Modifier.isAbstract(method.getModifiers());
        members.add(
            " " + isStatic(method.getModifiers()) + (isAbstract ? "abstract " : "")
                + variables(method.getTypeParameters()) + method.getName()
                + parameters(method.getGenericParameterTypes(), method.isVarArgs())
                + name(method.getGenericReturnType()));
      }
    }
    members.forEach(System.out::println);
  }

  private static String isStatic(int modifiers) {
    return Modifier.isStatic(modifiers) ? "static " : "";
  }

  private static String variables(TypeVariable<?>[] variables) {
    return variables.length == 0
        ? ""
        : Stream.of(variables)
            .map(v -> {
              // The first bound says what can be done with the variable.
              String bound = name(v.getBounds()[0]);
              return bound.equals("Object") ? v.getName() : v.getName() + ":" + bound;
            })
            .collect(Collectors.joining(",", "<", ">"));
  }

  private static String parameters(Type[] types, boolean isVarArgs) {
    String all = Stream.of(types).map(JdkApi::name).collect(Collectors.joining(",", "(", ")"));
    return isVarArgs ? all.substring(0, all.length() - 3) + "...)" : all;
  }

  private static String name(Type type) {
    return switch (type) {
      case Class<?> c when c.isArray() -> name(c.getComponentType()) + "[]";
      case Class<?> c when c.getName().matches("java[.]lang[.]\\w+") -> c.getSimpleName();
      case Class<?> c -> c.getCanonicalName();
      case ParameterizedType p ->
          name(p.getRawType())
              + Stream.of(p.getActualTypeArguments())
                  .map(JdkApi::name)
                  .collect(Collectors.joining(",", "<", ">"));
      case GenericArrayType a -> name(a.getGenericComponentType()) + "[]";
      case WildcardType w when w.getLowerBounds().length > 0 -> "-" + name(w.getLowerBounds()[0]);
      case WildcardType w ->
          w.getUpperBounds()[0] == Object.class ? "?" : "+" + name(w.getUpperBounds()[0]);
      default -> type.getTypeName();
    };
  }
}
