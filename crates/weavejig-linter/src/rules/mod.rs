//! The lint rules. One module per rule, or per family of rules that share
//! their logic.
//!
//! To add a rule: create a module with a unit struct implementing
//! [`Rule`](crate::Rule) and a `static META`, then list it in [`ALL`].

mod annotation_location;
mod annotation_same_line;
mod annotation_style;
mod array_type_style;
mod assigned_values;
mod assignments;
mod avoid_escaped_unicode_characters;
mod avoid_inline_conditionals;
mod avoid_nested_blocks;
mod avoid_star_import;
mod avoid_static_import;
mod blank_lines;
mod block_lambda;
mod boolean_returns;
mod braces;
mod class_design;
mod clone_finalize;
mod comments_indentation;
mod comparisons;
mod complexity;
mod construction;
mod covariant_equals;
mod declaration_order;
mod declarations_extra;
mod default_comes_last;
mod design_for_extension;
mod empty_block;
mod empty_catch_block;
mod empty_statement;
mod equals_avoid_null;
mod equals_hash_code;
mod exceptions;
mod explicit_initialization;
mod fall_through;
mod file_length;
mod file_tab_character;
mod final_class;
mod final_parameters;
mod google_naming;
mod hidden_field;
mod hide_utility_class_constructor;
mod illegal_import;
mod illegal_symbol;
mod illegal_token_text;
mod illegal_type;
mod import_control;
mod import_order;
mod indentation;
mod inner_assignment;
mod interface_is_type;
mod invalid_javadoc_position;
mod javadoc_asterisks;
mod javadoc_inline_tags;
mod javadoc_line_width;
mod javadoc_links;
mod javadoc_method;
mod javadoc_package;
mod javadoc_paragraph;
mod javadoc_regexp;
mod javadoc_tag_order;
mod javadoc_tag_use;
mod javadoc_tags;
mod javadoc_type;
mod jdk_usage;
mod junit;
mod line_ending;
mod line_length;
mod literal_use;
mod literals;
mod logging;
mod loops;
mod magic_number;
mod member_grouping;
mod method_length;
mod metrics;
mod missing_deprecated;
mod missing_javadoc;
mod missing_override;
mod missing_switch_default;
mod modifier_order;
mod multiple_string_literals;
mod multiple_variable_declarations;
mod names;
mod naming;
mod naming_conventions;
mod need_braces;
mod needless;
mod newline_at_end_of_file;
mod non_exhaustive_switch;
mod numerical_case;
mod one_statement_per_line;
mod one_top_level_class;
mod operators;
mod outer_type_filename;
mod package_declaration;
mod padding;
mod parameter_number;
mod patterns;
mod permits_clause;
mod private_fields;
mod qualified_types;
mod record_accessors;
mod redundant_import;
mod redundant_modifier;
mod regexp;
mod regexp_singleline;
mod rethrown_exceptions;
mod risky_calls;
mod simplify_boolean_expression;
mod simplify_boolean_return;
mod sizes;
mod statements_extra;
mod string_literal_equality;
mod strings;
mod summary_javadoc;
mod super_calls;
mod switch_style;
mod text_block_format;
mod this_usage;
mod todo_comment;
mod trailing_comment;
mod type_body_padding;
mod uncommented_empty;
mod unnamed_resource;
mod unnecessary;
mod unnecessary_import;
mod unnecessary_modifier;
mod unnecessary_parentheses;
mod unnecessary_qualifier;
mod unnecessary_semicolon;
mod unused;
mod unused_imports;
mod upper_ell;
mod usage_distance;
mod useless_parentheses;
mod util;
mod utility_class;
mod visibility_modifier;
mod whitespace;
mod wrap;

use crate::Rule;

/// Every rule, sorted by id.
pub(crate) static ALL: &[&dyn Rule] = &[
    &naming::AbbreviationAsWordInName,
    &declarations_extra::AbstractClassName,
    &class_design::AbstractClassWithoutAbstractMethod,
    &class_design::AbstractClassWithoutAnyMethod,
    &operators::AddEmptyString,
    &annotation_location::AnnotationLocation,
    &annotation_same_line::AnnotationOnSameLine,
    &annotation_style::AnnotationUseStyle,
    &sizes::AnonInnerLength,
    &strings::AppendCharacterWithChar,
    &whitespace::ArrayBracketNoWhitespace,
    &jdk_usage::ArrayIsStoredDirectly,
    &declarations_extra::ArrayTrailingComma,
    &array_type_style::ArrayTypeStyle,
    &assignments::AssignmentInOperand,
    &construction::AssignmentToNonFinalStatic,
    &class_design::AtLeastOneConstructor,
    &javadoc_tags::AtclauseOrder,
    &jdk_usage::AvoidAccessibilityAlteration,
    &loops::AvoidArrayLoops,
    &loops::AvoidBranchingStatementAsLastInLoop,
    &clone_finalize::AvoidCallingFinalize,
    &exceptions::AvoidCatchingGenericException,
    &literals::AvoidDecimalLiteralsInBigDecimalConstructor,
    &metrics::AvoidDeeplyNestedIfStmts,
    &names::AvoidDollarSigns,
    &declarations_extra::AvoidDoubleBraceInitialization,
    &literal_use::AvoidDuplicateLiterals,
    &avoid_escaped_unicode_characters::AvoidEscapedUnicodeCharacters,
    &class_design::AvoidFieldNameMatchingMethodName,
    &class_design::AvoidFieldNameMatchingTypeName,
    &jdk_usage::AvoidFileStream,
    &avoid_inline_conditionals::AvoidInlineConditionals,
    &exceptions::AvoidInstanceofChecksInCatchClause,
    &loops::AvoidInstantiatingObjectsInLoops,
    &operators::AvoidLiteralsInIfCondition,
    &class_design::AvoidMessageDigestField,
    &operators::AvoidMultipleUnaryOperators,
    &avoid_nested_blocks::AvoidNestedBlocks,
    &declarations_extra::AvoidNoArgumentSuperConstructorCall,
    &exceptions::AvoidPrintStackTrace,
    &operators::AvoidReassigningCatchVariables,
    &operators::AvoidReassigningLoopVariables,
    &operators::AvoidReassigningParameters,
    &exceptions::AvoidRethrowingException,
    &avoid_star_import::AvoidStarImport,
    &avoid_static_import::AvoidStaticImport,
    &class_design::AvoidStringBufferField,
    &class_design::AvoidSynchronizedAtMethodLevel,
    &class_design::AvoidSynchronizedStatement,
    &jdk_usage::AvoidThreadGroup,
    &exceptions::AvoidThrowingNewInstanceOfSameException,
    &exceptions::AvoidThrowingNullPointerException,
    &exceptions::AvoidThrowingRawExceptionTypes,
    &literals::AvoidUsingHardCodedIp,
    &names::AvoidUsingNativeCode,
    &literals::AvoidUsingOctalValues,
    &class_design::AvoidUsingVolatile,
    &jdk_usage::BigIntegerInstantiation,
    &metrics::BooleanExpressionComplexity,
    &names::BooleanGetMethodName,
    &operators::BrokenNullCheck,
    &class_design::CallSuperInConstructor,
    &naming::CATCH_PARAMETER_NAME,
    &risky_calls::CheckResultSet,
    &risky_calls::CheckSkipResult,
    &jdk_usage::ClassCastExceptionWithToArray,
    &metrics::ClassDataAbstractionCoupling,
    &metrics::ClassFanOutComplexity,
    &declarations_extra::ClassMemberImpliedModifier,
    &naming_conventions::ClassNamingConventions,
    &naming::CLASS_TYPE_PARAMETER_NAME,
    &final_class::ClassWithOnlyPrivateConstructorsShouldBeFinal,
    &clone_finalize::CloneMethodMustBePublic,
    &clone_finalize::CloneMethodMustImplementCloneable,
    &clone_finalize::CloneMethodReturnTypeMustMatchClassName,
    &metrics::CognitiveComplexity,
    &operators::CollapsibleIfStatements,
    &class_design::CommentDefaultAccessModifier,
    &unnecessary::CommentSize,
    &comments_indentation::CommentsIndentation,
    &operators::ConfusingTernary,
    &strings::ConsecutiveAppendsShouldReuse,
    &strings::ConsecutiveLiteralAppends,
    &naming::CONSTANT_NAME,
    &class_design::ConstantsInInterface,
    &construction::ConstructorCallsOverridableMethod,
    &member_grouping::ConstructorsDeclarationGrouping,
    &covariant_equals::CovariantEquals,
    &import_order::CustomImportOrder,
    &metrics::CyclomaticComplexity,
    &metrics::CyclomaticComplexityPmd,
    &unnecessary::DanglingJavadoc,
    &declaration_order::DeclarationOrder,
    &default_comes_last::DefaultComesLast,
    &design_for_extension::DesignForExtension,
    &junit::DetachedTestCase,
    &jdk_usage::DoNotCallGarbageCollectionExplicitly,
    &exceptions::DoNotExtendJavaLangError,
    &exceptions::DoNotExtendJavaLangThrowable,
    &jdk_usage::DoNotTerminateVm,
    &exceptions::DoNotThrowExceptionInFinally,
    &risky_calls::DontCallThreadRun,
    &risky_calls::DontUseFloatTypeForLoopIndices,
    &class_design::DoubleBraceInitialization,
    &risky_calls::DoubleCheckedLocking,
    &empty_block::EmptyBlock,
    &empty_catch_block::EmptyCatchBlock,
    &empty_block::EmptyControlStatement,
    &clone_finalize::EmptyFinalizer,
    &padding::EmptyForInitializerPad,
    &padding::EmptyForIteratorPad,
    &blank_lines::EmptyLineSeparator,
    &class_design::EmptyMethodInAbstractClassShouldBeAbstract,
    &empty_statement::EmptyStatement,
    &equals_avoid_null::EqualsAvoidNull,
    &equals_hash_code::EqualsHashCode,
    &operators::EqualsNull,
    &metrics::ExcessiveImports,
    &parameter_number::ExcessiveParameterList,
    &metrics::ExcessivePublicCount,
    &sizes::ExecutableStatementCount,
    &explicit_initialization::ExplicitInitialization,
    &block_lambda::ExpressionOverBlockLambda,
    &needless::ExtendsObject,
    &fall_through::FallThrough,
    &class_design::FieldDeclarationsShouldBeAtStartOfClass,
    &naming_conventions::FieldNamingConventions,
    &file_length::FileLength,
    &file_tab_character::FileTabCharacter,
    &final_class::FinalClass,
    &class_design::FinalFieldCouldBeStatic,
    &unused::FinalLocalVariable,
    &class_design::FinalParameterInAbstractMethod,
    &final_parameters::FinalParameters,
    &patterns::FinalPatternVariable,
    &clone_finalize::FinalizeDoesNotCallSuperFinalize,
    &clone_finalize::FinalizeOnlyCallsSuperFinalize,
    &clone_finalize::FinalizeOverloaded,
    &clone_finalize::FinalizeShouldBeProtected,
    &loops::ForLoopCanBeForeach,
    &needless::ForLoopShouldBeWhileLoop,
    &loops::ForLoopVariableCount,
    &naming_conventions::FormalParameterNamingConventions,
    &whitespace::GenericWhitespace,
    &google_naming::GoogleMethodName,
    &google_naming::GoogleNonConstantFieldName,
    &braces::GoogleRightCurly,
    &logging::GuardLogStatement,
    &literal_use::HardCodedCryptoKey,
    &regexp::Header,
    &declarations_extra::HexLiteralCase,
    &hidden_field::HiddenField,
    &hide_utility_class_constructor::HideUtilityClassConstructor,
    &operators::IdempotentOperations,
    &exceptions::IdenticalCatchBranches,
    &javadoc_tag_use::IllegalBlockTag,
    &statements_extra::IllegalCatch,
    &naming::IllegalIdentifierName,
    &illegal_import::IllegalImport,
    &illegal_type::IllegalInstantiation,
    &illegal_symbol::IllegalSymbol,
    &statements_extra::IllegalThrows,
    &statements_extra::IllegalToken,
    &illegal_token_text::IllegalTokenText,
    &illegal_type::IllegalType,
    &assigned_values::ImmutableField,
    &import_control::ImportControl,
    &import_order::ImportOrder,
    &javadoc_tag_use::InappropriateJavadocBlockTagsOnField,
    &javadoc_tag_use::InappropriateJavadocBlockTagsOnPackage,
    &javadoc_tag_use::InappropriateJavadocBlockTagsOnType,
    &indentation::Indentation,
    &strings::InefficientEmptyStringCheck,
    &strings::InefficientStringBuffering,
    &inner_assignment::InnerAssignment,
    &declarations_extra::InnerTypeLast,
    &literal_use::InsecureCryptoIv,
    &utility_class::InstantiableUtilityClass,
    &jdk_usage::InstantiationToGetClass,
    &strings::InsufficientStringBufferDeclaration,
    &interface_is_type::InterfaceIsType,
    &declarations_extra::InterfaceMemberImpliedModifier,
    &naming::INTERFACE_TYPE_PARAMETER_NAME,
    &invalid_javadoc_position::InvalidJavadocPosition,
    &logging::InvalidLogMessageFormat,
    &metrics::JavaNcss,
    &javadoc_asterisks::JavadocBlockTagLocation,
    &javadoc_asterisks::JavadocContentLocation,
    &javadoc_asterisks::JavadocEndCommentDelimiter,
    &javadoc_asterisks::JavadocLeadingAsteriskAlign,
    &javadoc_links::JavadocLinkFirstOccurrence,
    &javadoc_links::JavadocLinkWellKnownApi,
    &javadoc_method::JavadocMethod,
    &javadoc_asterisks::JavadocMissingLeadingAsterisk,
    &javadoc_asterisks::JavadocMissingWhitespaceAfterAsterisk,
    &javadoc_tag_use::JavadocNoErrorInThrowsTag,
    &javadoc_package::JavadocPackage,
    &javadoc_paragraph::JavadocParagraph,
    &javadoc_tag_order::JavadocParamOrder,
    &javadoc_regexp::JavadocRegexp,
    &javadoc_tag_order::JavadocSeeTagOrder,
    &javadoc_tags::JavadocTagContinuationIndentation,
    &javadoc_tag_order::JavadocThrowsOrder,
    &javadoc_type::JavadocType,
    &javadoc_line_width::JavadocUtilizingTrailingSpace,
    &missing_javadoc::JavadocVariable,
    &operators::JumbledIncrementer,
    &junit::JUnitJupiterTestNoPrivateModifier,
    &junit::JUnitJupiterTestShouldBePackagePrivate,
    &junit::JUnit4SuitesShouldUseSuiteAnnotation,
    &junit::JUnitUseExpected,
    &loops::LabeledStatement,
    &sizes::LambdaBodyLength,
    &naming::LAMBDA_PARAMETER_NAME,
    &braces::LeftCurly,
    &line_ending::LineEnding,
    &line_length::LineLength,
    &names::LinguisticNaming,
    &comparisons::LiteralsFirstInComparisons,
    &naming::LOCAL_FINAL_VARIABLE_NAME,
    &unused::LocalVariableCouldBeFinal,
    &naming::LOCAL_VARIABLE_NAME,
    &naming_conventions::LocalVariableNamingConventions,
    &operators::LogicInversion,
    &names::LongVariable,
    &jdk_usage::LooseCoupling,
    &magic_number::MagicNumber,
    &naming::MEMBER_NAME,
    &unused::MethodArgumentCouldBeFinal,
    &sizes::MethodCount,
    &method_length::MethodLength,
    &naming::MethodName,
    &naming_conventions::MethodNamingConventions,
    &padding::MethodParamPad,
    &jdk_usage::MethodReturnsInternalArray,
    &naming::METHOD_TYPE_PARAMETER_NAME,
    &names::MethodWithSameNameAsEnclosingClass,
    &operators::MisplacedNullCheck,
    &declarations_extra::MissingCtor,
    &missing_deprecated::MissingDeprecated,
    &missing_javadoc::MissingJavadocMethod,
    &javadoc_package::MissingJavadocPackage,
    &missing_javadoc::MissingJavadocType,
    &switch_style::MissingNullCaseInSwitch,
    &missing_override::MissingOverride,
    &record_accessors::MissingOverrideOnRecordAccessor,
    &jdk_usage::MissingSerialVersionUid,
    &class_design::MissingStaticMethodInNonInstantiatableClass,
    &missing_switch_default::MissingSwitchDefault,
    &statements_extra::ModifiedControlVariable,
    &modifier_order::ModifierOrder,
    &logging::MoreThanOneLogger,
    &javadoc_asterisks::MultilineCommentLeadingAsteriskPresence,
    &multiple_string_literals::MultipleStringLiterals,
    &multiple_variable_declarations::MultipleVariableDeclarations,
    &statements_extra::MutableException,
    &class_design::MutableStaticState,
    &metrics::NcssCount,
    &need_braces::NeedBraces,
    &sizes::NestedForDepth,
    &sizes::NestedIfDepth,
    &sizes::NestedTryDepth,
    &newline_at_end_of_file::NewlineAtEndOfFile,
    &declarations_extra::NoArrayTrailingComma,
    &rethrown_exceptions::NoCauseGetMessageInExceptionConstructor,
    &super_calls::NoClone,
    &declarations_extra::NoCodeInFile,
    &declarations_extra::NoEnumTrailingComma,
    &super_calls::NoFinalizer,
    &wrap::NoLineWrap,
    &names::NoPackage,
    &whitespace::NoWhitespaceAfter,
    &whitespace::NoWhitespaceBefore,
    &whitespace::NoWhitespaceBeforeCaseDefaultColon,
    &javadoc_tags::NonEmptyAtclauseDescription,
    &non_exhaustive_switch::NonExhaustiveSwitch,
    &class_design::NonStaticInitializer,
    &class_design::NonThreadSafeSingleton,
    &metrics::NPathComplexity,
    &metrics::NPathComplexityPmd,
    &operators::NullAssignment,
    &numerical_case::NumericalPrefixesInfixesSuffixesCharacterCase,
    &multiple_variable_declarations::OneDeclarationPerLine,
    &one_statement_per_line::OneStatementPerLine,
    &one_top_level_class::OneTopLevelClass,
    &loops::OnlyOneReturn,
    &wrap::OperatorWrap,
    &jdk_usage::OptimizableToArrayCall,
    &outer_type_filename::OuterTypeFilename,
    &sizes::OuterTypeNumber,
    &member_grouping::OverloadMethodsDeclarationOrder,
    &equals_hash_code::OverrideBothEqualsAndHashcode,
    &jdk_usage::OverridingThreadRun,
    &annotation_style::PackageAnnotation,
    &package_declaration::PackageDeclaration,
    &naming::PackageName,
    &statements_extra::ParameterAssignment,
    &naming::PARAMETER_NAME,
    &parameter_number::ParameterNumber,
    &padding::ParenPad,
    &patterns::PatternVariableAssignment,
    &naming::PATTERN_VARIABLE_NAME,
    &javadoc_inline_tags::PreferCodeOrSnippetJavadocInlineTag,
    &javadoc_inline_tags::PreferLiteralJavadocInlineTag,
    &exceptions::PreserveStackTrace,
    &jdk_usage::PrimitiveWrapperInstantiation,
    &clone_finalize::ProperCloneImplementation,
    &logging::ProperLogger,
    &class_design::ProtectedMemberInFinalClass,
    &class_design::PublicMemberInNonPublicType,
    &naming::RECORD_COMPONENT_NAME,
    &sizes::RecordComponentNumber,
    &naming::RECORD_TYPE_PARAMETER_NAME,
    &explicit_initialization::RedundantFieldInitializer,
    &redundant_import::RedundantImport,
    &redundant_modifier::RedundantModifier,
    &this_usage::RedundantThis,
    &regexp::Regexp,
    &regexp::RegexpHeader,
    &regexp::RegexpMultiline,
    &regexp::RegexpOnFilename,
    &regexp_singleline::RegexpSingleline,
    &regexp_singleline::RegexpSinglelineJava,
    &jdk_usage::ReplaceHashtableWithMap,
    &jdk_usage::ReplaceJavaUtilCalendar,
    &jdk_usage::ReplaceJavaUtilDate,
    &jdk_usage::ReplaceJavaUtilVector,
    &javadoc_tags::RequireEmptyLineBeforeBlockTagGroup,
    &this_usage::RequireThis,
    &sizes::ReturnCount,
    &operators::ReturnEmptyCollectionRatherThanNull,
    &exceptions::ReturnFromFinallyBlock,
    &braces::RightCurly,
    &declarations_extra::SealedShouldHavePermitsList,
    &wrap::SeparatorWrap,
    &names::ShortClassName,
    &names::ShortMethodName,
    &names::ShortVariable,
    &exceptions::SignatureDeclareThrowsException,
    &strings::SimpleDateFormatNeedsLocale,
    &operators::SimplifiedTernary,
    &simplify_boolean_expression::SimplifyBooleanExpression,
    &simplify_boolean_return::SimplifyBooleanReturn,
    &boolean_returns::SimplifyBooleanReturns,
    &operators::SimplifyConditional,
    &javadoc_tags::SingleLineJavadoc,
    &class_design::SingleMethodSingleton,
    &whitespace::SingleSpaceSeparator,
    &class_design::SingletonClassReturningNewInstance,
    &assigned_values::SingularField,
    &naming::STATIC_VARIABLE_NAME,
    &strings::StringInstantiation,
    &string_literal_equality::StringLiteralEquality,
    &strings::StringToString,
    &summary_javadoc::SummaryJavadoc,
    &super_calls::SuperClone,
    &super_calls::SuperFinalize,
    &annotation_style::SuppressWarnings,
    &names::SuspiciousEqualsMethodName,
    &names::SuspiciousHashcodeMethodName,
    &literals::SuspiciousOctalEscape,
    &loops::SwitchDensity,
    &jdk_usage::SystemPrintln,
    &junit::TestClassWithoutTestCases,
    &text_block_format::TextBlockGoogleStyleFormatting,
    &sizes::ThrowsCount,
    &todo_comment::TodoComment,
    &loops::TooFewBranchesForSwitch,
    &metrics::TooManyFields,
    &metrics::TooManyMethods,
    &metrics::TooManyStaticImports,
    &trailing_comment::TrailingComment,
    &type_body_padding::TypeBodyPadding,
    &naming::TYPE_NAME,
    &class_design::TypeNameMismatch,
    &naming_conventions::TypeParameterNamingConventions,
    &padding::TypecastParenPad,
    &uncommented_empty::UncommentedEmptyConstructor,
    &uncommented_empty::UncommentedEmptyMethodBody,
    &declarations_extra::UncommentedMain,
    &operators::UnconditionalIfStatement,
    &junit::UnitTestContainsTooManyAsserts,
    &junit::UnitTestShouldIncludeAssert,
    &junit::UnitTestShouldUseTestAnnotation,
    &unnecessary::UnnecessaryAnnotationValueElement,
    &loops::UnnecessaryBlock,
    &junit::UnnecessaryBooleanAssertion,
    &class_design::UnnecessaryConstructor,
    &needless::UnnecessaryConversionTemporary,
    &unnecessary_qualifier::UnnecessaryFullyQualifiedName,
    &qualified_types::UnnecessaryFullyQualifiedType,
    &unnecessary_import::UnnecessaryImport,
    &unnecessary_modifier::UnnecessaryModifier,
    &patterns::UnnecessaryNullCheckWithInstanceOf,
    &unnecessary_parentheses::UnnecessaryParentheses,
    &permits_clause::UnnecessaryPermitsClause,
    &operators::UnnecessaryReturn,
    &unnecessary_semicolon::UnnecessarySemicolon,
    &declarations_extra::UnnecessarySemicolonAfterOuterTypeDeclaration,
    &declarations_extra::UnnecessarySemicolonAfterTypeMemberDeclaration,
    &declarations_extra::UnnecessarySemicolonInEnumeration,
    &declarations_extra::UnnecessarySemicolonInTryWithResources,
    &patterns::UnnecessaryTypeArgumentsWithRecordPattern,
    &assigned_values::UnusedAssignment,
    &unused::UnusedCatchParameterShouldBeUnnamed,
    &unused::UnusedFormalParameter,
    &unused_imports::UnusedImports,
    &loops::UnusedLabel,
    &unused::UnusedLambdaParameterShouldBeUnnamed,
    &unused::UnusedLocalVariable,
    &risky_calls::UnusedNullCheckInEquals,
    &unused::UnusedPrivateField,
    &private_fields::UnusedPrivateFieldCheckstyle,
    &unused::UnusedPrivateMethod,
    &unnamed_resource::UnusedTryResourceShouldBeUnnamed,
    &upper_ell::UpperEll,
    &loops::UseArraysAsList,
    &jdk_usage::UseConcurrentHashMap,
    &logging::UseCorrectExceptionLogging,
    &switch_style::UseEnhancedSwitch,
    &strings::UseEqualsToCompareStrings,
    &strings::UseIndexOfChar,
    &jdk_usage::UseProperClassLoader,
    &jdk_usage::UseShortArrayInitializer,
    &jdk_usage::UseStandardCharsets,
    &strings::UseStringBufferForStringAppends,
    &strings::UseStringBufferLength,
    &jdk_usage::UseTryWithResources,
    &literal_use::UseUnderscoresInNumericLiterals,
    &jdk_usage::UseVarargs,
    &needless::UselessOverridingMethod,
    &useless_parentheses::UselessParentheses,
    &unnecessary::UselessQualifiedThis,
    &strings::UselessStringValueOf,
    &loops::VariableCanBeInlined,
    &usage_distance::VariableDeclarationUsageDistance,
    &visibility_modifier::VisibilityModifier,
    &switch_style::WhenShouldBeUsed,
    &loops::WhileLoopWithLiteralBoolean,
    &whitespace::WhitespaceAfter,
    &whitespace::WhitespaceAround,
    &whitespace::WhitespaceBeforeEmptyBody,
    &javadoc_tag_use::WriteTag,
    &junit::WrongTestAnnotation,
];

#[cfg(test)]
mod tests {
    use crate::all_rules;

    #[test]
    fn rules_are_sorted_and_unique() {
        let ids: Vec<_> = all_rules().iter().map(|rule| rule.meta().id).collect();
        let mut sorted = ids.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(ids, sorted);
    }

    #[test]
    fn ids_are_kebab_case() {
        for rule in all_rules() {
            let id = rule.meta().id;
            assert!(
                id.chars().all(|c| c.is_ascii_lowercase() || c == '-'),
                "{id}"
            );
            assert_ne!(id, crate::SYNTAX_ERROR);
        }
    }
}
