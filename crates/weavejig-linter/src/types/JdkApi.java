import com.sun.source.util.JavacTask;
import java.io.IOException;
import java.lang.reflect.GenericArrayType;
import java.lang.reflect.Member;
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
import java.util.Collection;
import java.util.HashMap;
import java.util.HashSet;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.TreeMap;
import java.util.TreeSet;
import java.util.stream.Collectors;
import java.util.stream.Stream;
import javax.lang.model.element.ExecutableElement;
import javax.lang.model.util.ElementFilter;
import javax.lang.model.util.Types;
import javax.tools.ToolProvider;

/**
 * Writes down the public API of the JDK that runs it, for the linter to look
 * up types in: {@code java JdkApi.java > jdk.txt}. The format is described
 * in {@code types/jdk.rs}.
 */
class JdkApi {
  private static final List<String> MODULES =
      List.of("java.base", "java.logging", "java.management", "java.net.http", "java.sql");

  /** All there is of {@code java.desktop}: the listeners, which are for others to implement. */
  private static final List<String> DESKTOP = List.of("java.awt.event", "java.beans");

  /** Large packages that few programs have to do with. */
  private static final List<String> LEFT_OUT =
      List.of(
          "java.lang.classfile", "java.lang.constant", "java.lang.foreign", "java.lang.module");

  /** The first release that javac can still compile for. */
  private static final int FIRST_RELEASE = 8;

  private static Map<Integer, Map<String, Set<String>>> HISTORY;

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
          addAll(modules.resolve(module), files, classes);
        }
      }
    }
    for (String name : DESKTOP) {
      Path root = modules.resolve("java.desktop").resolve(name.replace('.', '/'));
      try (Stream<Path> files = Files.list(root)) {
        addAll(modules.resolve("java.desktop"), files, classes);
      }
    }
    HISTORY = history(classes.keySet());
    classes.values().forEach(JdkApi::print);
  }

  private static void addAll(Path module, Stream<Path> files, TreeMap<String, Class<?>> classes) {
    for (Path file : (Iterable<Path>) files::iterator) {
      String name = module.relativize(file).toString();
      if (name.endsWith(".class") && !name.endsWith("-info.class")) {
        add(name.substring(0, name.length() - ".class".length()).replace('/', '.'), classes);
      }
    }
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
        since(type) + kind + " " + type.getCanonicalName() + variables(type.getTypeParameters())
            + supertypes.stream().distinct().map(t -> " " + name(t)).collect(Collectors.joining()));
    var members = new TreeSet<String>();
    for (var field : type.getDeclaredFields()) {
      if (isApi(field.getModifiers()) && !field.isSynthetic()) {
        members.add(" " + modifiers(field) + field.getName() + " " + name(field.getGenericType()));
      }
    }
    for (var constructor : type.getDeclaredConstructors()) {
      if (isApi(constructor.getModifiers()) && !constructor.isSynthetic()) {
        members.add(" " + modifiers(constructor) + "new" + parameters(constructor.getGenericParameterTypes(), constructor.isVarArgs()));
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
            " " + since(type, method) + modifiers(method) + (isAbstract ? "abstract " : "")
                + variables(method.getTypeParameters()) + method.getName()
                + parameters(method.getGenericParameterTypes(), method.isVarArgs())
                + name(method.getGenericReturnType()));
      }
    }
    members.forEach(System.out::println);
  }

  /**
   * The methods that a class had in each of the releases javac knows, its inherited ones included,
   * by name and erased parameter types.
   */
  private static Map<Integer, Map<String, Set<String>>> history(Collection<String> classes) {
    var history = new TreeMap<Integer, Map<String, Set<String>>>();
    for (int release = FIRST_RELEASE; release < Runtime.version().feature(); release++) {
      var compiler = ToolProvider.getSystemJavaCompiler();
      var options = List.of("--release", Integer.toString(release), "-proc:none");
      var task = (JavacTask) compiler.getTask(null, null, d -> {}, options, List.of("Object"), null);
      var methods = new HashMap<String, Set<String>>();
      for (String name : classes) {
        var type = task.getElements().getTypeElement(name);
        if (type != null) {
          methods.put(
              name,
              ElementFilter.methodsIn(task.getElements().getAllMembers(type)).stream()
                  .map(method -> signature(method, task.getTypes()))
                  .collect(Collectors.toSet()));
        }
      }
      history.put(release, methods);
    }
    return history;
  }

  private static String signature(ExecutableElement method, Types types) {
    return method.getParameters().stream()
        .map(param -> types.erasure(param.asType()).toString().replaceAll("@\\S+ ", ""))
        .collect(Collectors.joining(",", method.getSimpleName() + "(", ")"));
  }

  private static String signature(Method method) {
    return Stream.of(method.getParameterTypes())
        .map(Class::getCanonicalName)
        .collect(Collectors.joining(",", method.getName() + "(", ")"));
  }

  /** The release that a class is new in, if that is known. */
  private static String since(Class<?> type) {
    int since = 0;
    for (var release : HISTORY.entrySet()) {
      if (!release.getValue().containsKey(type.getCanonicalName())) {
        since = release.getKey() + 1;
      }
    }
    return since == 0 ? "" : since + " ";
  }

  /** The release that gave a class a method, if the class is older than that. */
  private static String since(Class<?> type, Method method) {
    int since = 0;
    for (var release : HISTORY.entrySet()) {
      var methods = release.getValue().get(type.getCanonicalName());
      if (methods != null && !methods.contains(signature(method))) {
        since = release.getKey() + 1;
      }
    }
    return since == 0 ? "" : since + " ";
  }

  private static String modifiers(Member member) {
    return (Modifier.isProtected(member.getModifiers()) ? "protected " : "")
        + (Modifier.isStatic(member.getModifiers()) ? "static " : "");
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
