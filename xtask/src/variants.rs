//! Settings of Checkstyle's checks that differ from their defaults, for the
//! `Options` score: each is a check with one or two properties set, run by
//! Checkstyle over a sample of the corpus and compared with the rule that
//! mirrors the check, configured by what `weavejig migrate` makes of the
//! same module.
//!
//! The other linter score runs every check with its defaults, which says
//! nothing about what a rule does when a project configures it. Every
//! property of a mirrored check should be here at least once, with a value
//! that changes what real code gets reported for.

/// A check, and the properties to set on it.
pub type Variant = (&'static str, &'static [(&'static str, &'static str)]);

const NAMES: &str = "^[a-z][a-z0-9][a-zA-Z0-9]*$";

pub const CHECKSTYLE: &[Variant] = &[
    (
        "AbbreviationAsWordInName",
        &[("allowedAbbreviationLength", "0")],
    ),
    (
        "AbbreviationAsWordInName",
        &[
            ("allowedAbbreviations", "XML,URL,IO"),
            ("allowedAbbreviationLength", "1"),
        ],
    ),
    ("AbbreviationAsWordInName", &[("ignoreFinal", "false")]),
    (
        "AbbreviationAsWordInName",
        &[("ignoreOverriddenMethods", "false")],
    ),
    ("AbbreviationAsWordInName", &[("ignoreStatic", "false")]),
    (
        "AbbreviationAsWordInName",
        &[("ignoreStaticFinal", "false")],
    ),
    (
        "AbbreviationAsWordInName",
        &[("tokens", "CLASS_DEF,METHOD_DEF")],
    ),
    (
        "AnnotatedDeclarationVisibility",
        &[("annotations", "java.lang.Override")],
    ),
    (
        "AnnotatedDeclarationVisibility",
        &[
            (
                "annotations",
                "java.lang.Deprecated,org.junit.Test,org.junit.jupiter.api.Test",
            ),
            ("visibility", "package"),
        ],
    ),
    (
        "AnnotatedDeclarationVisibility",
        &[
            ("annotations", "org.junit.Test,org.junit.jupiter.api.Test"),
            ("tokens", "METHOD_DEF,CLASS_DEF"),
            ("visibility", "private"),
        ],
    ),
    (
        "AnnotationOnSameLine",
        &[(
            "tokens",
            "ANNOTATION_DEF,PARAMETER_DEF,ANNOTATION_FIELD_DEF,TYPECAST,LITERAL_THROWS,IMPLEMENTS_CLAUSE,TYPE_ARGUMENT,LITERAL_NEW,DOT",
        )],
    ),
    ("AnonInnerLength", &[("max", "5")]),
    ("ArrayTypeStyle", &[("javaStyle", "false")]),
    (
        "AtclauseOrder",
        &[(
            "tagOrder",
            "@param, @return, @throws, @see, @since, @deprecated",
        )],
    ),
    ("AtclauseOrder", &[("target", "METHOD_DEF")]),
    (
        "AvoidEscapedUnicodeCharacters",
        &[("allowByTailComment", "true")],
    ),
    (
        "AvoidEscapedUnicodeCharacters",
        &[("allowEscapesForControlCharacters", "true")],
    ),
    (
        "AvoidEscapedUnicodeCharacters",
        &[("allowIfAllCharactersEscaped", "true")],
    ),
    (
        "AvoidEscapedUnicodeCharacters",
        &[("allowNonPrintableEscapes", "true")],
    ),
    ("AvoidModuleImport", &[("maxAllowedModuleImports", "1")]),
    ("AvoidModuleImport", &[("excludes", "java.base,java.sql")]),
    ("AvoidNestedBlocks", &[("allowInSwitchCase", "true")]),
    ("AvoidStarImport", &[("allowClassImports", "true")]),
    ("AvoidStarImport", &[("allowStaticMemberImports", "true")]),
    (
        "AvoidStarImport",
        &[(
            "excludes",
            "java.util,org.junit.Assert,org.junit.jupiter.api.Assertions",
        )],
    ),
    ("AvoidStarImport", &[("maxAllowedStarImports", "2")]),
    (
        "AvoidStaticImport",
        &[(
            "excludes",
            "org.junit.Assert.*,java.util.Objects.requireNonNull,org.junit.jupiter.api.Assertions.*",
        )],
    ),
    ("BlockCommentEndPosition", &[("strategy", "alone")]),
    ("BooleanExpressionComplexity", &[("max", "1")]),
    (
        "BooleanExpressionComplexity",
        &[("max", "1"), ("tokens", "LAND,LOR")],
    ),
    ("CatchParameterName", &[("format", "^(e|ex)$")]),
    ("ClassDataAbstractionCoupling", &[("max", "3")]),
    (
        "ClassDataAbstractionCoupling",
        &[
            ("max", "3"),
            ("excludedClasses", "String,Object,StringBuilder"),
        ],
    ),
    (
        "ClassDataAbstractionCoupling",
        &[("max", "3"), ("excludedPackages", "java.util,java.io")],
    ),
    (
        "ClassDataAbstractionCoupling",
        &[
            ("max", "3"),
            ("excludeClassesRegexps", ".*Exception$,^Array.*"),
        ],
    ),
    ("ClassFanOutComplexity", &[("max", "8")]),
    (
        "ClassFanOutComplexity",
        &[("max", "8"), ("excludedClasses", "String,Object,List,Map")],
    ),
    (
        "ClassFanOutComplexity",
        &[("max", "8"), ("excludedPackages", "java.util,java.io")],
    ),
    (
        "ClassFanOutComplexity",
        &[
            ("max", "8"),
            ("excludeClassesRegexps", ".*Exception$,^Array.*"),
        ],
    ),
    (
        "ClassTypeParameterName",
        &[("format", "^[A-Z][a-zA-Z0-9]*$")],
    ),
    ("ConstantName", &[("applyToPublic", "false")]),
    ("ConstantName", &[("applyToProtected", "false")]),
    ("ConstantName", &[("applyToPackage", "false")]),
    ("ConstantName", &[("applyToPrivate", "false")]),
    ("ConstantName", &[("format", "^[A-Z][A-Z0-9]*$")]),
    (
        "ConstructorsDeclarationGrouping",
        &[("orderByIncreasingParameterCount", "true")],
    ),
    ("CyclomaticComplexity", &[("max", "5")]),
    (
        "CyclomaticComplexity",
        &[("max", "5"), ("switchBlockAsSingleDecisionPoint", "true")],
    ),
    (
        "CyclomaticComplexity",
        &[
            ("max", "3"),
            ("tokens", "LITERAL_IF,LITERAL_WHILE,LITERAL_FOR"),
        ],
    ),
    ("DeclarationOrder", &[("ignoreConstructors", "true")]),
    ("DeclarationOrder", &[("ignoreModifiers", "true")]),
    (
        "DefaultComesLast",
        &[("skipIfLastAndSharedWithCase", "true")],
    ),
    (
        "DesignForExtension",
        &[("ignoredAnnotations", "Override,Test")],
    ),
    (
        "DesignForExtension",
        &[("requiredJavadocPhrase", "This[\\s\\S]*implementation")],
    ),
    ("EmptyBlock", &[("option", "text")]),
    (
        "EmptyBlock",
        &[("tokens", "LITERAL_IF,LITERAL_ELSE,LITERAL_TRY")],
    ),
    (
        "EmptyBlock",
        &[(
            "tokens",
            "LITERAL_CASE,LITERAL_DEFAULT,ARRAY_INIT,LITERAL_CATCH",
        )],
    ),
    (
        "EmptyBlock",
        &[
            ("option", "text"),
            (
                "tokens",
                "LITERAL_CASE,LITERAL_DEFAULT,LITERAL_CATCH,LITERAL_SWITCH",
            ),
        ],
    ),
    ("EmptyCatchBlock", &[("commentFormat", "expected|ignore")]),
    (
        "EmptyCatchBlock",
        &[("exceptionVariableName", "expected|ignore")],
    ),
    (
        "EmptyLineWrappingInBlock",
        &[
            ("topSeparator", "no_empty_line"),
            ("bottomSeparator", "no_empty_line"),
        ],
    ),
    (
        "EmptyLineWrappingInBlock",
        &[("topSeparator", "empty_line_allowed")],
    ),
    (
        "EmptyLineWrappingInBlock",
        &[(
            "tokens",
            "METHOD_DEF,CTOR_DEF,LITERAL_IF,LITERAL_ELSE,LITERAL_NEW,ARRAY_INIT,LAMBDA,SLIST,LITERAL_CASE,STATIC_INIT",
        )],
    ),
    ("EqualsAvoidNull", &[("ignoreEqualsIgnoreCase", "true")]),
    ("ExecutableStatementCount", &[("max", "10")]),
    (
        "ExecutableStatementCount",
        &[("max", "10"), ("tokens", "METHOD_DEF")],
    ),
    (
        "ExplicitInitialization",
        &[("onlyObjectReferences", "true")],
    ),
    ("FallThrough", &[("checkLastCaseGroup", "true")]),
    ("FallThrough", &[("reliefPattern", "continue in next case")]),
    ("FileLength", &[("max", "300")]),
    ("FileTabCharacter", &[("eachLine", "true")]),
    ("FinalParameters", &[("ignorePrimitiveTypes", "true")]),
    ("FinalParameters", &[("ignoreUnnamedParameters", "false")]),
    (
        "FinalParameters",
        &[(
            "tokens",
            "METHOD_DEF,CTOR_DEF,LITERAL_CATCH,FOR_EACH_CLAUSE,PATTERN_VARIABLE_DEF",
        )],
    ),
    ("FinalParameters", &[("tokens", "CTOR_DEF")]),
    ("HiddenField", &[("ignoreAbstractMethods", "true")]),
    ("HiddenField", &[("ignoreConstructorParameter", "true")]),
    ("HiddenField", &[("ignoreSetter", "true")]),
    (
        "HiddenField",
        &[
            ("ignoreSetter", "true"),
            ("setterCanReturnItsClass", "true"),
        ],
    ),
    ("HiddenField", &[("ignoreFormat", "^(name|value|id)$")]),
    ("HiddenField", &[("tokens", "VARIABLE_DEF")]),
    ("HiddenField", &[("tokens", "PARAMETER_DEF,LAMBDA")]),
    (
        "HideUtilityClassConstructor",
        &[(
            "ignoreAnnotatedBy",
            "SuppressWarnings,Deprecated,GwtCompatible",
        )],
    ),
    ("IllegalBlockTag", &[("tag", "@author")]),
    (
        "IllegalBlockTag",
        &[("tag", "@since"), ("tagTextPattern", "^[0-9.]+$")],
    ),
    (
        "IllegalBlockTag",
        &[("tag", "@return"), ("tokens", "METHOD_DEF")],
    ),
    (
        "IllegalImport",
        &[(
            "illegalClasses",
            "java.util.Date,java.util.Vector,java.util.List",
        )],
    ),
    ("IllegalImport", &[("illegalPkgs", "java.io,javax")]),
    (
        "IllegalImport",
        &[
            ("regexp", "true"),
            ("illegalPkgs", "java\\.util\\.concurrent.*,org\\.junit"),
        ],
    ),
    (
        "IllegalImport",
        &[
            ("regexp", "true"),
            ("illegalPkgs", ""),
            ("illegalClasses", "^java\\.util\\.(List|Map)$,.*\\.Assert.*"),
        ],
    ),
    (
        "IllegalInstantiation",
        &[(
            "classes",
            "java.lang.Boolean,java.util.ArrayList,java.lang.String,java.lang.Integer",
        )],
    ),
    (
        "IllegalSymbol",
        &[
            (
                "tokens",
                "COMMENT_CONTENT,STRING_LITERAL,CHAR_LITERAL,TEXT_BLOCK_CONTENT,IDENT",
            ),
            ("symbolCodes", "0x0080-0x10FFFF"),
        ],
    ),
    (
        "IllegalTokenText",
        &[
            ("tokens", "STRING_LITERAL,CHAR_LITERAL"),
            ("format", "\\\\n"),
        ],
    ),
    (
        "IllegalTokenText",
        &[
            ("tokens", "STRING_LITERAL"),
            ("format", "error"),
            ("ignoreCase", "true"),
        ],
    ),
    (
        "IllegalTokenText",
        &[
            ("tokens", "NUM_INT,NUM_LONG"),
            ("format", "^0[^lxb]"),
            ("ignoreCase", "true"),
            ("message", "no octal"),
        ],
    ),
    (
        "IllegalType",
        &[("illegalClassNames", "java.util.ArrayList,List,StringBuffer")],
    ),
    ("IllegalType", &[("ignoredMethodNames", "get,create")]),
    (
        "IllegalType",
        &[("memberModifiers", "LITERAL_PUBLIC,LITERAL_PROTECTED")],
    ),
    ("IllegalType", &[("validateAbstractClassNames", "true")]),
    (
        "IllegalType",
        &[
            ("validateAbstractClassNames", "true"),
            ("illegalAbstractClassNameFormat", "^(.*[.])?Base.*$"),
        ],
    ),
    (
        "IllegalType",
        &[
            ("validateAbstractClassNames", "true"),
            ("legalAbstractClassNames", "AbstractMap,AbstractList"),
        ],
    ),
    ("IllegalType", &[("tokens", "METHOD_DEF,PARAMETER_DEF")]),
    (
        "IllegalType",
        &[("tokens", "VARIABLE_DEF,METHOD_CALL,METHOD_REF")],
    ),
    ("InterfaceIsType", &[("allowMarkerInterfaces", "false")]),
    (
        "InterfaceTypeParameterName",
        &[("format", "^[A-Z][a-zA-Z0-9]*$")],
    ),
    ("JavaNCSS", &[("methodMaximum", "20")]),
    ("JavaNCSS", &[("classMaximum", "200")]),
    ("JavaNCSS", &[("fileMaximum", "300")]),
    ("JavaNCSS", &[("recordMaximum", "5")]),
    ("JavadocContentLocation", &[("location", "first_line")]),
    ("JavadocLeadingAsteriskAlign", &[("indentation", "2")]),
    (
        "JavadocLinkWellKnownApi",
        &[("wellKnownQualifiedPackages", "java.util,java.io")],
    ),
    (
        "JavadocLinkWellKnownApi",
        &[("wellKnownSimpleNames", "Object,List,Map")],
    ),
    ("JavadocMethod", &[("accessModifiers", "public")]),
    (
        "JavadocMethod",
        &[("accessModifiers", "protected, package")],
    ),
    ("JavadocMethod", &[("allowInlineReturn", "true")]),
    ("JavadocMethod", &[("allowMissingParamTags", "true")]),
    ("JavadocMethod", &[("allowMissingReturnTag", "true")]),
    ("JavadocMethod", &[("allowedAnnotations", "Deprecated")]),
    ("JavadocMethod", &[("validateThrows", "true")]),
    (
        "JavadocMethod",
        &[("tokens", "CTOR_DEF,ANNOTATION_FIELD_DEF")],
    ),
    ("JavadocPackage", &[("allowLegacy", "true")]),
    ("JavadocParagraph", &[("allowNewlineParagraph", "false")]),
    ("JavadocRegexp", &[("format", "\\bTODO\\b")]),
    (
        "JavadocRegexp",
        &[("format", "\\bfixme\\b"), ("ignoreCase", "true")],
    ),
    (
        "JavadocRegexp",
        &[
            ("format", "\\bthis method\\b"),
            ("ignoreCase", "true"),
            ("ignoreMarkup", "true"),
        ],
    ),
    ("JavadocTagContinuationIndentation", &[("offset", "2")]),
    ("JavadocType", &[("allowMissingParamTags", "true")]),
    ("JavadocType", &[("allowUnknownTags", "true")]),
    (
        "JavadocType",
        &[("allowedAnnotations", "Deprecated,FunctionalInterface")],
    ),
    ("JavadocType", &[("authorFormat", "\\S")]),
    ("JavadocType", &[("versionFormat", "\\S")]),
    (
        "JavadocType",
        &[("scope", "public"), ("authorFormat", "\\S")],
    ),
    (
        "JavadocType",
        &[("excludeScope", "public"), ("authorFormat", "\\S")],
    ),
    (
        "JavadocType",
        &[
            ("tokens", "INTERFACE_DEF,ENUM_DEF"),
            ("authorFormat", "\\S"),
        ],
    ),
    ("JavadocUtilizingTrailingSpace", &[("lineLimit", "100")]),
    (
        "JavadocUtilizingTrailingSpace",
        &[("validateOnlyJoinableLines", "false")],
    ),
    (
        "JavadocUtilizingTrailingSpace",
        &[
            ("ignoreTooShortPattern", "[.]$"),
            ("ignorePattern", "\\{@link"),
        ],
    ),
    ("JavadocVariable", &[("accessModifiers", "public")]),
    ("JavadocVariable", &[("ignoreNamePattern", "^[a-z].*$")]),
    ("JavadocVariable", &[("tokens", "VARIABLE_DEF")]),
    ("LambdaBodyLength", &[("max", "3")]),
    ("LambdaParameterName", &[("format", "^[a-z]$")]),
    ("LineEnding", &[("lineEnding", "crlf")]),
    ("LineEnding", &[("lineEnding", "cr")]),
    ("LineLength", &[("max", "120")]),
    (
        "LineLength",
        &[("max", "100"), ("ignorePattern", "^ *\\* *[^ ]+$")],
    ),
    ("LocalFinalVariableName", &[("format", NAMES)]),
    (
        "LocalFinalVariableName",
        &[("format", NAMES), ("tokens", "VARIABLE_DEF")],
    ),
    (
        "LocalFinalVariableName",
        &[("format", NAMES), ("tokens", "PARAMETER_DEF,RESOURCE")],
    ),
    ("LocalVariableName", &[("format", NAMES)]),
    (
        "LocalVariableName",
        &[("format", NAMES), ("allowOneCharVarInForLoop", "true")],
    ),
    ("MagicNumber", &[("ignoreNumbers", "0, 1")]),
    (
        "MagicNumber",
        &[(
            "ignoreNumbers",
            "-1, 0, 0.5, 1, 2, 8, 10, 16, 100, 1000, 0xFF",
        )],
    ),
    ("MagicNumber", &[("ignoreAnnotation", "true")]),
    (
        "MagicNumber",
        &[("ignoreAnnotationElementDefaults", "false")],
    ),
    ("MagicNumber", &[("ignoreFieldDeclaration", "true")]),
    ("MagicNumber", &[("ignoreHashCodeMethod", "true")]),
    (
        "MagicNumber",
        &[(
            "constantWaiverParentToken",
            "ASSIGN,ARRAY_INIT,EXPR,UNARY_PLUS,UNARY_MINUS,TYPECAST,ELIST,LITERAL_NEW",
        )],
    ),
    ("MagicNumber", &[("tokens", "NUM_INT")]),
    (
        "MemberName",
        &[("applyToPublic", "false"), ("format", NAMES)],
    ),
    (
        "MemberName",
        &[("applyToProtected", "false"), ("format", NAMES)],
    ),
    (
        "MemberName",
        &[("applyToPackage", "false"), ("format", NAMES)],
    ),
    (
        "MemberName",
        &[("applyToPrivate", "false"), ("format", NAMES)],
    ),
    ("MethodCount", &[("maxTotal", "20")]),
    ("MethodCount", &[("maxPrivate", "5")]),
    ("MethodCount", &[("maxPackage", "3")]),
    ("MethodCount", &[("maxProtected", "3")]),
    ("MethodCount", &[("maxPublic", "10")]),
    (
        "MethodCount",
        &[
            ("maxTotal", "10"),
            ("tokens", "CLASS_DEF,ENUM_CONSTANT_DEF"),
        ],
    ),
    ("MethodLength", &[("max", "30")]),
    ("MethodLength", &[("max", "30"), ("countEmpty", "false")]),
    ("MethodLength", &[("max", "30"), ("tokens", "CTOR_DEF")]),
    ("MethodName", &[("allowClassName", "true")]),
    (
        "MethodName",
        &[("applyToPublic", "false"), ("format", NAMES)],
    ),
    (
        "MethodName",
        &[("applyToProtected", "false"), ("format", NAMES)],
    ),
    (
        "MethodName",
        &[("applyToPackage", "false"), ("format", NAMES)],
    ),
    (
        "MethodName",
        &[("applyToPrivate", "false"), ("format", NAMES)],
    ),
    (
        "MethodTypeParameterName",
        &[("format", "^[A-Z][a-zA-Z0-9]*$")],
    ),
    (
        "MissingJavadocMethod",
        &[("allowMissingPropertyJavadoc", "true")],
    ),
    ("MissingJavadocMethod", &[("allowedAnnotations", "Test")]),
    ("MissingJavadocMethod", &[("scope", "private")]),
    (
        "MissingJavadocMethod",
        &[("scope", "private"), ("excludeScope", "protected")],
    ),
    (
        "MissingJavadocMethod",
        &[("ignoreMethodNamesRegex", "^(get|set).*$")],
    ),
    ("MissingJavadocMethod", &[("minLineCount", "5")]),
    (
        "MissingJavadocMethod",
        &[("tokens", "CTOR_DEF,COMPACT_CTOR_DEF")],
    ),
    ("MissingJavadocType", &[("scope", "private")]),
    (
        "MissingJavadocType",
        &[("scope", "private"), ("excludeScope", "public")],
    ),
    (
        "MissingJavadocType",
        &[
            ("scope", "package"),
            ("skipAnnotations", "Deprecated,FunctionalInterface"),
        ],
    ),
    (
        "MissingJavadocType",
        &[("scope", "private"), ("tokens", "INTERFACE_DEF,ENUM_DEF")],
    ),
    ("MissingOverride", &[("javaFiveCompatibility", "true")]),
    (
        "ModifierOrder",
        &[(
            "modifiersOrder",
            "public, protected, private, static, abstract, final, transient, volatile, synchronized, native, strictfp, default, sealed, non-sealed",
        )],
    ),
    ("ModuleDirectiveOrder", &[("order", "exports,requires")]),
    (
        "ModuleDirectiveOrder",
        &[("validateBlockSeparation", "false")],
    ),
    ("ModuleImportOrder", &[("option", "bottom")]),
    ("ModuleImportOrder", &[("separated", "true")]),
    ("NPathComplexity", &[("max", "20")]),
    ("NeedBraces", &[("allowEmptyLoopBody", "true")]),
    ("NeedBraces", &[("allowSingleLineStatement", "true")]),
    ("NeedBraces", &[("tokens", "LITERAL_IF")]),
    (
        "NeedBraces",
        &[("tokens", "LITERAL_CASE,LITERAL_DEFAULT,LAMBDA")],
    ),
    (
        "NeedBraces",
        &[
            ("tokens", "LITERAL_CASE,LITERAL_DEFAULT,LAMBDA,LITERAL_ELSE"),
            ("allowSingleLineStatement", "true"),
        ],
    ),
    ("NestedForDepth", &[("max", "0")]),
    ("NestedIfDepth", &[("max", "3")]),
    ("NestedTryDepth", &[("max", "0")]),
    ("NewlineAtEndOfFile", &[("lineSeparator", "lf")]),
    ("NewlineAtEndOfFile", &[("lineSeparator", "crlf")]),
    ("NewlineAtEndOfFile", &[("lineSeparator", "cr")]),
    (
        "NonEmptyAtclauseDescription",
        &[("javadocTokens", "PARAM_BLOCK_TAG,DEPRECATED_BLOCK_TAG")],
    ),
    (
        "OneStatementPerLine",
        &[("treatTryResourcesAsStatement", "true")],
    ),
    (
        "OpenjdkAnnotationLocation",
        &[("tokens", "METHOD_DEF,ENUM_CONSTANT_DEF")],
    ),
    ("OuterTypeNumber", &[("max", "0")]),
    (
        "OverloadMethodsDeclarationOrder",
        &[("orderByIncreasingParameterCount", "true")],
    ),
    (
        "PackageDeclaration",
        &[("matchDirectoryStructure", "false")],
    ),
    ("PackageName", &[("format", "^[a-z]+(\\.[a-z][a-z0-9]*)*$")]),
    ("ParameterName", &[("format", NAMES)]),
    (
        "ParameterName",
        &[("format", NAMES), ("accessModifiers", "public")],
    ),
    (
        "ParameterName",
        &[("format", NAMES), ("accessModifiers", "package, private")],
    ),
    (
        "ParameterName",
        &[("format", NAMES), ("ignoreOverridden", "true")],
    ),
    ("ParameterNumber", &[("max", "3")]),
    (
        "ParameterNumber",
        &[("max", "3"), ("ignoreOverriddenMethods", "true")],
    ),
    (
        "ParameterNumber",
        &[
            ("max", "1"),
            ("ignoreAnnotatedBy", "Test,Deprecated,java.lang.Override"),
        ],
    ),
    ("ParameterNumber", &[("max", "3"), ("tokens", "CTOR_DEF")]),
    ("PatternVariableName", &[("format", NAMES)]),
    ("RecordComponentName", &[("format", NAMES)]),
    ("RecordComponentNumber", &[("max", "2")]),
    (
        "RecordComponentNumber",
        &[("max", "2"), ("accessModifiers", "public")],
    ),
    (
        "RecordTypeParameterName",
        &[("format", "^[A-Z][a-zA-Z0-9]*$")],
    ),
    ("RedundantModifier", &[("jdkVersion", "11")]),
    (
        "RedundantModifier",
        &[(
            "tokens",
            "METHOD_DEF,VARIABLE_DEF,ANNOTATION_FIELD_DEF,INTERFACE_DEF,CLASS_DEF,ENUM_DEF",
        )],
    ),
    (
        "RedundantModifier",
        &[("tokens", "CTOR_DEF,RESOURCE,ANNOTATION_DEF,RECORD_DEF")],
    ),
    (
        "RedundantModifier",
        &[("tokens", "INTERFACE_DEF,ENUM_DEF,METHOD_DEF")],
    ),
    (
        "RedundantModifier",
        &[(
            "tokens",
            "VARIABLE_DEF,PATTERN_VARIABLE_DEF,LITERAL_CATCH,LAMBDA",
        )],
    ),
    ("RedundantThis", &[("allowAdjacentToRequiredThis", "false")]),
    ("RedundantThis", &[("checkMethods", "true")]),
    ("RegexpSingleline", &[("format", "\\s+$")]),
    (
        "RegexpSingleline",
        &[("format", "todo"), ("ignoreCase", "true")],
    ),
    (
        "RegexpSingleline",
        &[("format", "return null"), ("maximum", "2")],
    ),
    (
        "RegexpSingleline",
        &[("format", "Copyright"), ("minimum", "1"), ("maximum", "10")],
    ),
    (
        "RegexpSinglelineJava",
        &[("format", "System\\.(out|err)\\.print")],
    ),
    (
        "RegexpSinglelineJava",
        &[
            ("format", "null"),
            ("ignoreComments", "true"),
            ("maximum", "3"),
        ],
    ),
    (
        "RegexpSinglelineJava",
        &[
            ("format", "license"),
            ("ignoreCase", "true"),
            ("minimum", "1"),
            ("maximum", "100"),
        ],
    ),
    ("RequireThis", &[("validateOnlyOverlapping", "false")]),
    (
        "RequireThis",
        &[
            ("validateOnlyOverlapping", "false"),
            ("checkFields", "false"),
        ],
    ),
    (
        "RequireThis",
        &[
            ("validateOnlyOverlapping", "false"),
            ("checkMethods", "false"),
        ],
    ),
    ("ReturnCount", &[("max", "1")]),
    ("ReturnCount", &[("maxForVoid", "0")]),
    ("ReturnCount", &[("max", "1"), ("format", "^$")]),
    ("ReturnCount", &[("max", "1"), ("tokens", "METHOD_DEF")]),
    ("SingleLineJavadoc", &[("ignoreInlineTags", "false")]),
    (
        "SingleLineJavadoc",
        &[("ignoredTags", "@inheritDoc, @see, @return")],
    ),
    (
        "StaticVariableName",
        &[("applyToPublic", "false"), ("format", NAMES)],
    ),
    (
        "StaticVariableName",
        &[("applyToProtected", "false"), ("format", NAMES)],
    ),
    (
        "StaticVariableName",
        &[("applyToPackage", "false"), ("format", NAMES)],
    ),
    (
        "StaticVariableName",
        &[("applyToPrivate", "false"), ("format", NAMES)],
    ),
    (
        "SummaryJavadoc",
        &[(
            "forbiddenSummaryFragments",
            "^@return the *|^This method returns |^Returns ",
        )],
    ),
    ("SummaryJavadoc", &[("period", ":")]),
    ("ThrowsCount", &[("max", "1")]),
    (
        "ThrowsCount",
        &[("max", "1"), ("ignorePrivateMethods", "false")],
    ),
    ("TodoComment", &[("format", "(TODO)|(FIXME)")]),
    ("TypeBodyPadding", &[("allowEmpty", "false")]),
    ("TypeBodyPadding", &[("atStartOfBody", "false")]),
    ("TypeBodyPadding", &[("atEndOfBody", "false")]),
    ("TypeBodyPadding", &[("skipInner", "false")]),
    ("TypeBodyPadding", &[("skipLocal", "false")]),
    ("TypeBodyPadding", &[("tokens", "INTERFACE_DEF,ENUM_DEF")]),
    (
        "TypeName",
        &[("applyToPublic", "false"), ("format", "^[A-Z][a-z]*$")],
    ),
    (
        "TypeName",
        &[("applyToProtected", "false"), ("format", "^[A-Z][a-z]*$")],
    ),
    (
        "TypeName",
        &[("applyToPackage", "false"), ("format", "^[A-Z][a-z]*$")],
    ),
    (
        "TypeName",
        &[("applyToPrivate", "false"), ("format", "^[A-Z][a-z]*$")],
    ),
    (
        "TypeName",
        &[
            ("tokens", "INTERFACE_DEF"),
            ("format", "^I[A-Z][a-zA-Z0-9]*$"),
        ],
    ),
    (
        "UnnecessaryParentheses",
        &[(
            "tokens",
            "IDENT, NUM_DOUBLE, LAMBDA, TEXT_BLOCK_LITERAL_BEGIN, UNARY_MINUS, UNARY_PLUS, INC, DEC, POST_INC, POST_DEC",
        )],
    ),
    (
        "UnnecessaryParentheses",
        &[("tokens", "ASSIGN,PLUS_ASSIGN,MINUS_ASSIGN,EXPR")],
    ),
    (
        "UnnecessaryParentheses",
        &[(
            "tokens",
            "LAND,LOR,EQUAL,NOT_EQUAL,LITERAL_INSTANCEOF,GT,LT,GE,LE",
        )],
    ),
    (
        "UnnecessaryParentheses",
        &[(
            "tokens",
            "STRING_LITERAL,LITERAL_NULL,LITERAL_TRUE,LITERAL_FALSE,NUM_INT,NUM_LONG,NUM_FLOAT",
        )],
    ),
    (
        "UnnecessaryParentheses",
        &[(
            "tokens",
            "LNOT,BNOT,INDEX_OP,DOT,TYPECAST,BSR_ASSIGN,STAR_ASSIGN",
        )],
    ),
    ("UnusedImports", &[("processJavadoc", "false")]),
    ("UnusedPrivateField", &[("ignoredFieldPattern", "a")]),
    (
        "UnusedPrivateField",
        &[("ignoreAnnotationCanonicalNames", "Override")],
    ),
    (
        "VariableDeclarationUsageDistance",
        &[("allowedDistance", "1")],
    ),
    (
        "VariableDeclarationUsageDistance",
        &[("ignoreFinal", "false")],
    ),
    (
        "VariableDeclarationUsageDistance",
        &[("ignoreVariablePattern", "[a-m].*")],
    ),
    (
        "VariableDeclarationUsageDistance",
        &[("validateBetweenScopes", "true"), ("allowedDistance", "2")],
    ),
    ("VisibilityModifier", &[("packageAllowed", "true")]),
    ("VisibilityModifier", &[("protectedAllowed", "true")]),
    (
        "VisibilityModifier",
        &[("publicMemberPattern", "^[a-z].*$")],
    ),
    ("VisibilityModifier", &[("allowPublicFinalFields", "true")]),
    (
        "VisibilityModifier",
        &[("allowPublicImmutableFields", "true")],
    ),
    (
        "VisibilityModifier",
        &[
            ("allowPublicImmutableFields", "true"),
            (
                "immutableClassCanonicalNames",
                "java.lang.String,java.util.List",
            ),
        ],
    ),
    (
        "VisibilityModifier",
        &[(
            "ignoreAnnotationCanonicalNames",
            "Deprecated,java.lang.SuppressWarnings",
        )],
    ),
    ("AbstractClassName", &[("format", "^Base.+$|^Abstract.+$")]),
    ("AbstractClassName", &[("ignoreModifier", "true")]),
    ("AbstractClassName", &[("ignoreName", "true")]),
    (
        "AnnotationUseStyle",
        &[
            ("elementStyle", "compact"),
            ("closingParens", "ignore"),
            ("trailingArrayComma", "ignore"),
        ],
    ),
    (
        "AnnotationUseStyle",
        &[
            ("elementStyle", "expanded"),
            ("closingParens", "ignore"),
            ("trailingArrayComma", "ignore"),
        ],
    ),
    (
        "AnnotationUseStyle",
        &[
            ("elementStyle", "ignore"),
            ("closingParens", "always"),
            ("trailingArrayComma", "ignore"),
        ],
    ),
    (
        "AnnotationUseStyle",
        &[
            ("elementStyle", "ignore"),
            ("closingParens", "ignore"),
            ("trailingArrayComma", "always"),
        ],
    ),
    (
        "ArrayTrailingComma",
        &[("alwaysDemandTrailingComma", "true")],
    ),
    (
        "ClassMemberImpliedModifier",
        &[("violateImpliedStaticOnNestedEnum", "false")],
    ),
    (
        "ClassMemberImpliedModifier",
        &[
            ("violateImpliedStaticOnNestedInterface", "false"),
            ("violateImpliedStaticOnNestedRecord", "false"),
        ],
    ),
    (
        "Header",
        &[
            (
                "header",
                "/*\\n * Licensed to the Apache Software Foundation (ASF) under one or more",
            ),
            ("ignoreLines", "1"),
        ],
    ),
    ("Header", &[("header", "// Copyright\\n\\npackage")]),
    (
        "IllegalCatch",
        &[(
            "illegalClassNames",
            "Exception,java.io.IOException,InterruptedException",
        )],
    ),
    (
        "IllegalThrows",
        &[("illegalClassNames", "Exception,java.io.IOException")],
    ),
    ("IllegalThrows", &[("ignoredMethodNames", "close,run")]),
    ("IllegalThrows", &[("ignoreOverriddenMethods", "false")]),
    (
        "IllegalToken",
        &[(
            "tokens",
            "LITERAL_NATIVE,LITERAL_SWITCH,POST_INC,POST_DEC,LITERAL_ASSERT",
        )],
    ),
    (
        "IllegalToken",
        &[(
            "tokens",
            "INC,DEC,QUESTION,LITERAL_CONTINUE,LITERAL_SYNCHRONIZED,LITERAL_INSTANCEOF",
        )],
    ),
    (
        "InterfaceMemberImpliedModifier",
        &[
            ("violateImpliedPublicField", "false"),
            ("violateImpliedAbstractMethod", "false"),
        ],
    ),
    (
        "InterfaceMemberImpliedModifier",
        &[
            ("violateImpliedStaticField", "false"),
            ("violateImpliedPublicMethod", "false"),
        ],
    ),
    (
        "InterfaceMemberImpliedModifier",
        &[
            ("violateImpliedFinalField", "false"),
            ("violateImpliedPublicNested", "false"),
        ],
    ),
    (
        "InterfaceMemberImpliedModifier",
        &[("violateImpliedStaticNested", "false")],
    ),
    (
        "ModifiedControlVariable",
        &[("skipEnhancedForLoopVariable", "true")],
    ),
    ("MutableException", &[("format", "^.*Exception$")]),
    (
        "MutableException",
        &[("extendedClassNameFormat", "^.*Exception$")],
    ),
    (
        "Regexp",
        &[
            ("format", "System\\.(out|err)\\.print"),
            ("illegalPattern", "true"),
        ],
    ),
    (
        "Regexp",
        &[
            ("format", "System\\.(out|err)\\.print"),
            ("illegalPattern", "true"),
            ("ignoreComments", "true"),
            ("message", "no printing"),
        ],
    ),
    (
        "Regexp",
        &[
            ("format", "TODO|FIXME"),
            ("illegalPattern", "true"),
            ("errorLimit", "3"),
        ],
    ),
    ("Regexp", &[("format", "Copyright|Licensed")]),
    (
        "Regexp",
        &[("format", "^import "), ("duplicateLimit", "10")],
    ),
    (
        "RegexpHeader",
        &[(
            "header",
            "^/\\*$\\n^ \\* Licensed to the Apache Software Foundation \\(ASF\\) under one or more$",
        )],
    ),
    (
        "RegexpHeader",
        &[
            ("header", "^/\\*+$\\n^ \\*.*$\\n^ \\*/$\\n^$\\n^package"),
            ("multiLines", "2"),
        ],
    ),
    ("RegexpMultiline", &[("format", "\\n\\n\\n")]),
    (
        "RegexpMultiline",
        &[
            ("format", "\\{\\n\\n"),
            ("message", "blank line after brace"),
        ],
    ),
    (
        "RegexpMultiline",
        &[
            ("format", "system\\.exit"),
            ("ignoreCase", "true"),
            ("maximum", "1"),
        ],
    ),
    (
        "RegexpMultiline",
        &[
            ("format", "^package .*;$"),
            ("minimum", "1"),
            ("maximum", "1"),
        ],
    ),
    (
        "RegexpMultiline",
        &[
            ("format", "catch \\(.*\\}\\s*finally"),
            ("matchAcrossLines", "true"),
        ],
    ),
    ("RegexpOnFilename", &[("fileNamePattern", "Test\\.java$")]),
    (
        "RegexpOnFilename",
        &[
            ("fileNamePattern", "^[A-Z][a-zA-Z0-9]*\\.java$"),
            ("match", "false"),
        ],
    ),
    (
        "RegexpOnFilename",
        &[
            ("folderPattern", "[\\\\/]src[\\\\/]test[\\\\/]"),
            ("fileNamePattern", "Test"),
            ("match", "false"),
        ],
    ),
    ("RegexpOnFilename", &[("folderPattern", "[\\\\/]internal$")]),
    (
        "RegexpOnFilename",
        &[
            ("fileNamePattern", "^[A-Z][a-z]+$"),
            ("ignoreFileNameExtensions", "true"),
        ],
    ),
    ("SuppressWarnings", &[("format", "^unchecked$|^rawtypes$")]),
    (
        "SuppressWarnings",
        &[
            ("format", "^unused$|^deprecation$"),
            ("tokens", "METHOD_DEF,VARIABLE_DEF,PARAMETER_DEF"),
        ],
    ),
    (
        "UncommentedMain",
        &[("excludedClasses", "\\.(Main|Tool|.*Cli)$")],
    ),
    (
        "UnnecessarySemicolonInTryWithResources",
        &[("allowWhenNoBraceAfterSemicolon", "false")],
    ),
    (
        "HideUtilityClassConstructor",
        &[("ignoreAnnotatedBy", "Deprecated,SuppressWarnings")],
    ),
    ("MissingOverride", &[("javaFiveCompatibility", "true")]),
    (
        "UnnecessarySemicolonAfterTypeMemberDeclaration",
        &[("tokens", "CLASS_DEF,METHOD_DEF,ENUM_CONSTANT_DEF")],
    ),
    (
        "UnnecessarySemicolonAfterOuterTypeDeclaration",
        &[("tokens", "INTERFACE_DEF,RECORD_DEF,ANNOTATION_DEF")],
    ),
    ("JavadocLeadingAsteriskAlign", &[("indentation", "0")]),
    (
        "NonEmptyAtclauseDescription",
        &[(
            "javadocTokens",
            "RETURN_BLOCK_TAG,THROWS_BLOCK_TAG,EXCEPTION_BLOCK_TAG",
        )],
    ),
    (
        "VisibilityModifier",
        &[
            ("allowPublicImmutableFields", "true"),
            ("immutableClassCanonicalNames", "String,java.util.List,int"),
        ],
    ),
    (
        "IllegalType",
        &[("illegalClassNames", "Entry,java.util.List")],
    ),
    (
        "SummaryJavadoc",
        &[("forbiddenSummaryFragments", "^Returns the |value$")],
    ),
    (
        "UnnecessaryParentheses",
        &[("tokens", "TYPECAST,DOT,INDEX_OP,QUESTION")],
    ),
    ("ClassFanOutComplexity", &[("max", "1")]),
    (
        "FinalLocalVariable",
        &[("validateEnhancedForLoopVariable", "true")],
    ),
    (
        "FinalLocalVariable",
        &[("tokens", "VARIABLE_DEF,PARAMETER_DEF")],
    ),
    (
        "FinalLocalVariable",
        &[
            ("tokens", "PARAMETER_DEF"),
            ("validateUnnamedVariables", "true"),
        ],
    ),
    (
        "IllegalIdentifierName",
        &[(
            "format",
            "(?i)^(?!(record|yield|var|permits|sealed|e|i|it)$).+$",
        )],
    ),
    (
        "IllegalIdentifierName",
        &[
            ("format", "^[a-z]"),
            ("tokens", "CLASS_DEF,METHOD_DEF,PARAMETER_DEF"),
        ],
    ),
    (
        "JavadocBlockTagLocation",
        &[("tags", "param,return,todo,implNote")],
    ),
    ("MultipleStringLiterals", &[("allowedDuplicates", "3")]),
    (
        "MultipleStringLiterals",
        &[("ignoreStringsRegexp", "^((\"\")|(\", \")|(\" \"))$")],
    ),
    ("MultipleStringLiterals", &[("ignoreOccurrenceContext", "")]),
    (
        "MultipleStringLiterals",
        &[
            (
                "ignoreOccurrenceContext",
                "ANNOTATION,PLUS,METHOD_CALL,LITERAL_THROW",
            ),
            ("allowedDuplicates", "2"),
        ],
    ),
    ("TrailingComment", &[("format", "^\\s*$")]),
    (
        "TrailingComment",
        &[("legalComment", "^ ?(NOPMD|NOSONAR|\\$NON-NLS)")],
    ),
    // Layout: what a project that keeps its own style sets.
    (
        "AnnotationLocation",
        &[("allowSamelineMultipleAnnotations", "true")],
    ),
    (
        "AnnotationLocation",
        &[("allowSamelineParameterizedAnnotation", "true")],
    ),
    (
        "AnnotationLocation",
        &[("allowSamelineSingleParameterlessAnnotation", "false")],
    ),
    (
        "AnnotationLocation",
        &[("tokens", "METHOD_DEF,CTOR_DEF,VARIABLE_DEF")],
    ),
    ("CommentsIndentation", &[("tokens", "SINGLE_LINE_COMMENT")]),
    ("CommentsIndentation", &[("tokens", "BLOCK_COMMENT_BEGIN")]),
    (
        "CustomImportOrder",
        &[("customImportOrderRules", "STATIC###THIRD_PARTY_PACKAGE")],
    ),
    (
        "CustomImportOrder",
        &[
            (
                "customImportOrderRules",
                "STATIC###STANDARD_JAVA_PACKAGE###THIRD_PARTY_PACKAGE",
            ),
            ("sortImportsInGroupAlphabetically", "true"),
        ],
    ),
    (
        "CustomImportOrder",
        &[
            (
                "customImportOrderRules",
                "THIRD_PARTY_PACKAGE###STANDARD_JAVA_PACKAGE###STATIC",
            ),
            ("separateLineBetweenGroups", "false"),
        ],
    ),
    (
        "CustomImportOrder",
        &[
            (
                "customImportOrderRules",
                "THIRD_PARTY_PACKAGE###SPECIAL_IMPORTS###STANDARD_JAVA_PACKAGE###STATIC",
            ),
            ("standardPackageRegExp", "^java\\."),
            ("thirdPartyPackageRegExp", "^(com|org)\\."),
            ("specialImportsRegExp", "^org\\.apache\\."),
        ],
    ),
    (
        "CustomImportOrder",
        &[
            (
                "customImportOrderRules",
                "SAME_PACKAGE(2)###THIRD_PARTY_PACKAGE###STATIC",
            ),
            ("sortImportsInGroupAlphabetically", "true"),
        ],
    ),
    ("EmptyForInitializerPad", &[("option", "space")]),
    ("EmptyForIteratorPad", &[("option", "space")]),
    (
        "EmptyLineSeparator",
        &[("allowMultipleEmptyLines", "false")],
    ),
    (
        "EmptyLineSeparator",
        &[("allowMultipleEmptyLinesInsideClassMembers", "false")],
    ),
    (
        "EmptyLineSeparator",
        &[("allowNoEmptyLineBetweenFields", "true")],
    ),
    (
        "EmptyLineSeparator",
        &[
            ("tokens", "METHOD_DEF,CTOR_DEF,VARIABLE_DEF"),
            ("allowMultipleEmptyLines", "false"),
        ],
    ),
    ("ImportOrder", &[("option", "top")]),
    ("ImportOrder", &[("option", "bottom")]),
    ("ImportOrder", &[("option", "above")]),
    ("ImportOrder", &[("option", "inflow")]),
    (
        "ImportOrder",
        &[("groups", "java,javax,org,com"), ("separated", "true")],
    ),
    (
        "ImportOrder",
        &[
            ("groups", "/^java\\./,javax,*,org.apache"),
            ("ordered", "false"),
        ],
    ),
    ("ImportOrder", &[("caseSensitive", "false")]),
    (
        "ImportOrder",
        &[
            ("option", "top"),
            ("staticGroups", "java,org"),
            ("separatedStaticGroups", "true"),
        ],
    ),
    (
        "ImportOrder",
        &[
            ("option", "top"),
            ("sortStaticImportsAlphabetically", "true"),
        ],
    ),
    (
        "ImportOrder",
        &[
            ("option", "bottom"),
            ("sortStaticImportsAlphabetically", "true"),
            ("useContainerOrderingForStatic", "true"),
        ],
    ),
    ("Indentation", &[("basicOffset", "2")]),
    (
        "Indentation",
        &[
            ("basicOffset", "2"),
            ("caseIndent", "2"),
            ("arrayInitIndent", "2"),
        ],
    ),
    ("Indentation", &[("braceAdjustment", "2")]),
    ("Indentation", &[("caseIndent", "0")]),
    ("Indentation", &[("throwsIndent", "8")]),
    ("Indentation", &[("arrayInitIndent", "8")]),
    ("Indentation", &[("lineWrappingIndentation", "8")]),
    ("Indentation", &[("forceStrictCondition", "true")]),
    (
        "Indentation",
        &[
            ("basicOffset", "3"),
            ("braceAdjustment", "1"),
            ("caseIndent", "2"),
            ("throwsIndent", "5"),
            ("arrayInitIndent", "11"),
            ("lineWrappingIndentation", "7"),
        ],
    ),
    ("LeftCurly", &[("option", "nl")]),
    ("LeftCurly", &[("option", "nlow")]),
    ("LeftCurly", &[("ignoreEnums", "false")]),
    (
        "LeftCurly",
        &[("tokens", "METHOD_DEF,CLASS_DEF,LITERAL_IF")],
    ),
    ("MethodParamPad", &[("option", "space")]),
    ("MethodParamPad", &[("allowLineBreaks", "true")]),
    ("MethodParamPad", &[("tokens", "METHOD_CALL")]),
    (
        "NoLineWrap",
        &[(
            "tokens",
            "IMPORT,STATIC_IMPORT,PACKAGE_DEF,CLASS_DEF,METHOD_DEF,CTOR_DEF,ENUM_DEF,INTERFACE_DEF,RECORD_DEF",
        )],
    ),
    (
        "NoLineWrap",
        &[
            ("tokens", "METHOD_DEF,CLASS_DEF"),
            ("skipAnnotations", "false"),
        ],
    ),
    ("NoWhitespaceAfter", &[("allowLineBreaks", "false")]),
    (
        "NoWhitespaceAfter",
        &[(
            "tokens",
            "ARRAY_INIT,AT,INC,DEC,UNARY_MINUS,UNARY_PLUS,BNOT,LNOT,DOT,TYPECAST,ARRAY_DECLARATOR,INDEX_OP,LITERAL_SYNCHRONIZED,METHOD_REF",
        )],
    ),
    ("NoWhitespaceBefore", &[("allowLineBreaks", "true")]),
    (
        "NoWhitespaceBefore",
        &[(
            "tokens",
            "COMMA,SEMI,POST_INC,POST_DEC,DOT,GENERIC_START,GENERIC_END,ELLIPSIS,LABELED_STAT,METHOD_REF",
        )],
    ),
    ("OperatorWrap", &[("option", "eol")]),
    (
        "OperatorWrap",
        &[(
            "tokens",
            "ASSIGN,PLUS_ASSIGN,LAND,LOR,PLUS,QUESTION,COLON,METHOD_REF",
        )],
    ),
    ("ParenPad", &[("option", "space")]),
    ("ParenPad", &[("tokens", "METHOD_CALL,LITERAL_IF")]),
    ("RightCurly", &[("option", "alone")]),
    ("RightCurly", &[("option", "alone_or_singleline")]),
    (
        "RightCurly",
        &[
            ("option", "alone"),
            (
                "tokens",
                "METHOD_DEF,CTOR_DEF,CLASS_DEF,LITERAL_FOR,LITERAL_WHILE,LITERAL_DO,STATIC_INIT,INSTANCE_INIT,LAMBDA",
            ),
        ],
    ),
    ("SeparatorWrap", &[("option", "nl")]),
    ("SeparatorWrap", &[("tokens", "DOT"), ("option", "nl")]),
    (
        "SeparatorWrap",
        &[(
            "tokens",
            "COMMA,SEMI,ELLIPSIS,AT,LPAREN,RPAREN,ARRAY_DECLARATOR,RBRACK,METHOD_REF",
        )],
    ),
    ("SingleSpaceSeparator", &[("validateComments", "true")]),
    ("TypecastParenPad", &[("option", "space")]),
    ("WhitespaceAfter", &[("tokens", "COMMA,SEMI")]),
    (
        "WhitespaceAfter",
        &[("tokens", "ANNOTATIONS,SINGLE_LINE_COMMENT")],
    ),
    ("WhitespaceAround", &[("allowEmptyCatches", "true")]),
    ("WhitespaceAround", &[("allowEmptyConstructors", "true")]),
    ("WhitespaceAround", &[("allowEmptyLambdas", "true")]),
    ("WhitespaceAround", &[("allowEmptyLoops", "true")]),
    ("WhitespaceAround", &[("allowEmptyMethods", "true")]),
    (
        "WhitespaceAround",
        &[("allowEmptySwitchBlockStatements", "true")],
    ),
    ("WhitespaceAround", &[("allowEmptyTypes", "true")]),
    ("WhitespaceAround", &[("ignoreEnhancedForColon", "false")]),
    (
        "WhitespaceAround",
        &[("tokens", "ASSIGN,PLUS,MINUS,LCURLY,RCURLY,LITERAL_IF")],
    ),
    (
        "WhitespaceAround",
        &[(
            "tokens",
            "ARRAY_INIT,ELLIPSIS,GENERIC_START,GENERIC_END,WILDCARD_TYPE,ASSIGN",
        )],
    ),
    (
        "WhitespaceBeforeEmptyBody",
        &[("tokens", "METHOD_DEF,CTOR_DEF")],
    ),
    // Not the rule's defaults, so not in the other score: what `migrate`
    // makes of the check with nothing set is here instead.
    ("UnusedLocalVariable", &[]),
    ("UnusedLocalVariable", &[("allowUnnamedVariables", "false")]),
    ("WriteTag", &[("tag", "@author")]),
    (
        "WriteTag",
        &[("tag", "@author"), ("tagFormat", "^\\S+ \\S+$")],
    ),
    (
        "WriteTag",
        &[
            ("tag", "@since"),
            (
                "tokens",
                "METHOD_DEF,CTOR_DEF,COMPACT_CTOR_DEF,ENUM_CONSTANT_DEF,ANNOTATION_FIELD_DEF",
            ),
        ],
    ),
];
