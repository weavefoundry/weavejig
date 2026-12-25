//! What the linter knows about Checkstyle beyond which check a rule
//! mirrors: where its checks live and which of them are about files, both
//! of which decide what a suppression written for Checkstyle covers.

/// The packages of Checkstyle's checks that rules mirror, under
/// `com.puppycrawl.tools.checkstyle.checks`. A test makes sure that each
/// mirrored check is here.
const CHECKSTYLE_PACKAGES: &[(&str, &[&str])] = &[
    (
        "",
        &[
            "ArrayTypeStyle",
            "AvoidEscapedUnicodeCharacters",
            "FinalParameters",
            "HexLiteralCase",
            "LineEnding",
            "MultilineCommentLeadingAsteriskPresence",
            "NewlineAtEndOfFile",
            "NoCodeInFile",
            "NumericalPrefixesInfixesSuffixesCharacterCase",
            "OuterTypeFilename",
            "TodoComment",
            "TrailingComment",
            "UncommentedMain",
            "UpperEll",
        ],
    ),
    (
        "annotation",
        &[
            "AnnotationLocation",
            "AnnotationOnSameLine",
            "AnnotationUseStyle",
            "MissingDeprecated",
            "MissingOverride",
            "MissingOverrideOnRecordAccessor",
            "OpenjdkAnnotationLocation",
            "PackageAnnotation",
            "SuppressWarnings",
        ],
    ),
    (
        "blocks",
        &[
            "AvoidNestedBlocks",
            "EmptyBlock",
            "EmptyCatchBlock",
            "GoogleRightCurly",
            "LeftCurly",
            "NeedBraces",
            "RightCurly",
        ],
    ),
    (
        "coding",
        &[
            "ArrayTrailingComma",
            "AvoidDoubleBraceInitialization",
            "AvoidInlineConditionals",
            "AvoidNoArgumentSuperConstructorCall",
            "ConstructorsDeclarationGrouping",
            "CovariantEquals",
            "DeclarationOrder",
            "DefaultComesLast",
            "EmptyStatement",
            "EqualsAvoidNull",
            "EqualsHashCode",
            "ExceptionThrowShouldUseContext",
            "ExplicitInitialization",
            "ExpressionOverBlockLambda",
            "FallThrough",
            "FinalLocalVariable",
            "FinalPatternVariable",
            "HiddenField",
            "IllegalCatch",
            "IllegalInstantiation",
            "IllegalSymbol",
            "IllegalThrows",
            "IllegalToken",
            "IllegalTokenText",
            "IllegalType",
            "InnerAssignment",
            "MagicNumber",
            "MissingCtor",
            "MissingNullCaseInSwitch",
            "MissingSwitchDefault",
            "ModifiedControlVariable",
            "MultipleStringLiterals",
            "MultipleVariableDeclarations",
            "NestedForDepth",
            "NestedIfDepth",
            "NestedTryDepth",
            "NoArrayTrailingComma",
            "NoCauseGetMessageInExceptionConstructor",
            "NoClone",
            "NoEnumTrailingComma",
            "NoFinalizer",
            "OneStatementPerLine",
            "OverloadMethodsDeclarationOrder",
            "PackageDeclaration",
            "ParameterAssignment",
            "PatternVariableAssignment",
            "RedundantThis",
            "RequireThis",
            "ReturnCount",
            "SimplifyBooleanExpression",
            "SimplifyBooleanReturn",
            "StringLiteralEquality",
            "SuperClone",
            "SuperFinalize",
            "TextBlockGoogleStyleFormatting",
            "UnnecessaryFullyQualifiedType",
            "UnnecessaryNullCheckWithInstanceOf",
            "UnnecessaryParentheses",
            "UnnecessaryPermitsClause",
            "UnnecessarySemicolonAfterOuterTypeDeclaration",
            "UnnecessarySemicolonAfterTypeMemberDeclaration",
            "UnnecessarySemicolonInEnumeration",
            "UnnecessarySemicolonInTryWithResources",
            "UnnecessaryTypeArgumentsWithRecordPattern",
            "UnusedCatchParameterShouldBeUnnamed",
            "UnusedLambdaParameterShouldBeUnnamed",
            "UnusedLocalVariable",
            "UnusedPrivateField",
            "UnusedTryResourceShouldBeUnnamed",
            "UseEnhancedSwitch",
            "VariableDeclarationUsageDistance",
            "WhenShouldBeUsed",
        ],
    ),
    (
        "design",
        &[
            "DesignForExtension",
            "FinalClass",
            "HideUtilityClassConstructor",
            "InnerTypeLast",
            "InterfaceIsType",
            "MutableException",
            "OneTopLevelClass",
            "SealedShouldHavePermitsList",
            "ThrowsCount",
            "VisibilityModifier",
        ],
    ),
    (
        "header",
        &["Header", "MultiFileRegexpHeader", "RegexpHeader"],
    ),
    (
        "imports",
        &[
            "AvoidModuleImport",
            "AvoidStarImport",
            "AvoidStaticImport",
            "CustomImportOrder",
            "IllegalImport",
            "ImportControl",
            "ImportOrder",
            "ModuleImportOrder",
            "RedundantImport",
            "UnusedImports",
        ],
    ),
    (
        "indentation",
        &[
            "ClassHeaderWrapOpenjdk",
            "CommentsIndentation",
            "Indentation",
            "OpenjdkMethodThrowsAlignment",
        ],
    ),
    (
        "javadoc",
        &[
            "AtclauseOrder",
            "BlockCommentEndPosition",
            "IllegalBlockTag",
            "InappropriateJavadocBlockTagsOnField",
            "InappropriateJavadocBlockTagsOnPackage",
            "InappropriateJavadocBlockTagsOnType",
            "InvalidJavadocPosition",
            "JavadocBlockTagLocation",
            "JavadocContentLocation",
            "JavadocEndCommentDelimiter",
            "JavadocLeadingAsteriskAlign",
            "JavadocLinkFirstOccurrence",
            "JavadocLinkWellKnownApi",
            "JavadocMethod",
            "JavadocMissingLeadingAsterisk",
            "JavadocMissingWhitespaceAfterAsterisk",
            "JavadocNoErrorInThrowsTag",
            "JavadocPackage",
            "JavadocParagraph",
            "JavadocParamOrder",
            "JavadocRegexp",
            "JavadocSeeTagOrder",
            "JavadocTagContinuationIndentation",
            "JavadocThrowsOrder",
            "JavadocType",
            "JavadocUtilizingTrailingSpace",
            "JavadocVariable",
            "MissingJavadocMethod",
            "MissingJavadocPackage",
            "MissingJavadocType",
            "NonEmptyAtclauseDescription",
            "PreferCodeOrSnippetJavadocInlineTag",
            "PreferLiteralJavadocInlineTag",
            "RequireEmptyLineBeforeBlockTagGroup",
            "SingleLineJavadoc",
            "SummaryJavadoc",
            "WriteTag",
        ],
    ),
    (
        "metrics",
        &[
            "BooleanExpressionComplexity",
            "ClassDataAbstractionCoupling",
            "ClassFanOutComplexity",
            "CyclomaticComplexity",
            "JavaNCSS",
            "NPathComplexity",
        ],
    ),
    (
        "modifier",
        &[
            "AnnotatedDeclarationVisibility",
            "ClassMemberImpliedModifier",
            "InterfaceMemberImpliedModifier",
            "ModifierOrder",
            "RedundantModifier",
            "RedundantModifierCompactSource",
        ],
    ),
    ("modules", &["ModuleDirectiveOrder"]),
    (
        "naming",
        &[
            "AbbreviationAsWordInName",
            "AbstractClassName",
            "CatchParameterName",
            "ClassTypeParameterName",
            "ConstantName",
            "GoogleMethodName",
            "GoogleNonConstantFieldName",
            "IllegalIdentifierName",
            "InterfaceTypeParameterName",
            "LambdaParameterName",
            "LocalFinalVariableName",
            "LocalVariableName",
            "MemberName",
            "MethodName",
            "MethodTypeParameterName",
            "PackageName",
            "ParameterName",
            "PatternVariableName",
            "RecordComponentName",
            "RecordTypeParameterName",
            "StaticVariableName",
            "TypeName",
        ],
    ),
    (
        "regexp",
        &[
            "Regexp",
            "RegexpMultiline",
            "RegexpOnFilename",
            "RegexpSingleline",
            "RegexpSinglelineJava",
        ],
    ),
    (
        "sizes",
        &[
            "AnonInnerLength",
            "ExecutableStatementCount",
            "FileLength",
            "LambdaBodyLength",
            "LineLength",
            "MethodCount",
            "MethodLength",
            "OuterTypeNumber",
            "ParameterNumber",
            "RecordComponentNumber",
        ],
    ),
    (
        "whitespace",
        &[
            "ArrayBracketNoWhitespace",
            "EmptyForInitializerPad",
            "EmptyForIteratorPad",
            "EmptyLineSeparator",
            "EmptyLineWrappingInBlock",
            "FileTabCharacter",
            "GenericWhitespace",
            "MethodParamPad",
            "NoLineWrap",
            "NoWhitespaceAfter",
            "NoWhitespaceBefore",
            "NoWhitespaceBeforeCaseDefaultColon",
            "OpenjdkMethodParameterAlignment",
            "OperatorWrap",
            "ParenPad",
            "SeparatorWrap",
            "SingleSpaceSeparator",
            "TypeBodyPadding",
            "TypecastParenPad",
            "WhitespaceAfter",
            "WhitespaceAround",
            "WhitespaceBeforeEmptyBody",
        ],
    ),
];

/// The checks that are given a file and not its syntax tree: those a
/// configuration puts under `Checker`, not under `TreeWalker`. The filters
/// of `TreeWalker` do not see what they report. Sorted.
pub const CHECKSTYLE_FILE_CHECKS: [&str; 13] = [
    "FileLength",
    "FileTabCharacter",
    "Header",
    "JavadocPackage",
    "LineEnding",
    "LineLength",
    "MultiFileRegexpHeader",
    "NewlineAtEndOfFile",
    "RegexpHeader",
    "RegexpMultiline",
    "RegexpOnFilename",
    "RegexpSingleline",
    "UniqueProperties",
];

/// The full name of a check's class, as Checkstyle has it: what the
/// `checks` of a suppression is matched against.
pub fn checkstyle_class_name(check: &str) -> String {
    let package = CHECKSTYLE_PACKAGES
        .iter()
        .find(|(_, checks)| checks.contains(&check))
        .map_or(String::new(), |(package, _)| {
            if package.is_empty() {
                String::new()
            } else {
                format!("{package}.")
            }
        });
    format!("com.puppycrawl.tools.checkstyle.checks.{package}{check}Check")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::all_rules;

    #[test]
    fn every_mirrored_check_has_a_package() {
        for meta in all_rules().iter().map(|rule| rule.meta()) {
            if let Some(check) = meta.checkstyle_check() {
                assert!(
                    CHECKSTYLE_PACKAGES
                        .iter()
                        .any(|(_, checks)| checks.contains(&check)),
                    "add `{check}` to CHECKSTYLE_PACKAGES"
                );
            }
        }
    }

    #[test]
    fn the_lists_are_sorted() {
        assert!(CHECKSTYLE_FILE_CHECKS.is_sorted());
        for (_, checks) in CHECKSTYLE_PACKAGES {
            assert!(checks.is_sorted(), "{checks:?}");
        }
    }

    #[test]
    fn a_class_name_has_the_package() {
        assert_eq!(
            checkstyle_class_name("MagicNumber"),
            "com.puppycrawl.tools.checkstyle.checks.coding.MagicNumberCheck"
        );
        assert_eq!(
            checkstyle_class_name("UpperEll"),
            "com.puppycrawl.tools.checkstyle.checks.UpperEllCheck"
        );
    }
}
