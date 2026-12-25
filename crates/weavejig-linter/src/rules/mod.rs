//! The lint rules. One module per rule, or per family of rules that share
//! their logic.
//!
//! To add a rule: create a module with a unit struct implementing
//! [`Rule`](crate::Rule) and a `static META`, then list it in [`ALL`].

mod accessors;
mod annotated_visibility;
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
mod block_padding;
mod boolean_returns;
mod braces;
mod class_design;
mod class_metrics;
mod clone_finalize;
mod collections;
mod comments_indentation;
mod comments_required;
mod comparisons;
mod complexity;
mod construction;
mod conversions;
mod covariant_equals;
mod declaration_order;
mod declarations_extra;
mod default_comes_last;
mod design_for_extension;
mod diamond;
mod early_declarations;
mod ejb;
mod empty_block;
mod empty_catch_block;
mod empty_statement;
mod enums;
mod equals_avoid_null;
mod equals_hash_code;
mod exceptions;
mod explicit_initialization;
mod fall_through;
mod file_length;
mod file_tab_character;
mod final_class;
mod final_parameters;
mod functional_interfaces;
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
mod java_beans;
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
mod local_variables;
mod logging;
mod loops;
mod magic_number;
mod member_grouping;
mod method_length;
mod method_references;
mod metrics;
mod missing_deprecated;
mod missing_javadoc;
mod missing_override;
mod missing_switch_default;
mod modifier_order;
mod module_directives;
mod module_imports;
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
mod openjdk_style;
mod operators;
mod outer_type_filename;
mod package_declaration;
mod padding;
mod parameter_number;
mod patterns;
mod permits_clause;
mod platform_defaults;
mod private_fields;
mod qualified_types;
mod record_accessors;
mod redundant_import;
mod redundant_modifier;
mod regexp;
mod regexp_singleline;
mod resources;
mod rethrown_exceptions;
mod risky_calls;
mod serialization;
mod simplify_boolean_expression;
mod simplify_boolean_return;
mod sizes;
mod statements_extra;
mod string_literal_equality;
mod strings;
mod summary_javadoc;
mod super_calls;
mod switch_style;
mod test_assertions;
mod text_block_format;
mod this_usage;
mod throw_context;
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
mod varargs;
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
    &accessors::AccessorClassGeneration,
    &accessors::AccessorMethodGeneration,
    &operators::AddEmptyString,
    &annotated_visibility::AnnotatedDeclarationVisibility,
    &annotation_location::AnnotationLocation,
    &annotation_same_line::AnnotationOnSameLine,
    &annotation_style::AnnotationUseStyle,
    &sizes::AnonInnerLength,
    &strings::AppendCharacterWithChar,
    &whitespace::ArrayBracketNoWhitespace,
    &jdk_usage::ArrayIsStoredDirectly,
    &declarations_extra::ArrayTrailingComma,
    &array_type_style::ArrayTypeStyle,
    &test_assertions::AssertEqualsArgumentOrder,
    &test_assertions::AssertStatementInTest,
    &assignments::AssignmentInOperand,
    &construction::AssignmentToNonFinalStatic,
    &class_design::AtLeastOneConstructor,
    &javadoc_tags::AtclauseOrder,
    &jdk_usage::AvoidAccessibilityAlteration,
    &loops::AvoidArrayLoops,
    &loops::AvoidBranchingStatementAsLastInLoop,
    &jdk_usage::AvoidCalendarDateCreation,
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
    &module_imports::AvoidModuleImport,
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
    &exceptions::AvoidUncheckedExceptionsInSignatures,
    &literals::AvoidUsingHardCodedIp,
    &names::AvoidUsingNativeCode,
    &literals::AvoidUsingOctalValues,
    &class_design::AvoidUsingVolatile,
    &jdk_usage::BigIntegerInstantiation,
    &javadoc_asterisks::BlockCommentEndPosition,
    &metrics::BooleanExpressionComplexity,
    &names::BooleanGetMethodName,
    &operators::BrokenNullCheck,
    &super_calls::CallSuperFirst,
    &class_design::CallSuperInConstructor,
    &super_calls::CallSuperLast,
    &naming::CATCH_PARAMETER_NAME,
    &risky_calls::CheckResultSet,
    &risky_calls::CheckSkipResult,
    &jdk_usage::ClassCastExceptionWithToArray,
    &metrics::ClassDataAbstractionCoupling,
    &metrics::ClassFanOutComplexity,
    &openjdk_style::ClassHeaderWrapOpenjdk,
    &declarations_extra::ClassMemberImpliedModifier,
    &naming_conventions::ClassNamingConventions,
    &naming::CLASS_TYPE_PARAMETER_NAME,
    &final_class::ClassWithOnlyPrivateConstructorsShouldBeFinal,
    &clone_finalize::CloneMethodMustBePublic,
    &clone_finalize::CloneMethodMustImplementCloneable,
    &clone_finalize::CloneMethodReturnTypeMustMatchClassName,
    &resources::CloseResource,
    &metrics::CognitiveComplexity,
    &operators::CollapsibleIfStatements,
    &collections::CollectionTypeMismatch,
    &comments_required::CommentContent,
    &class_design::CommentDefaultAccessModifier,
    &comments_required::CommentRequired,
    &unnecessary::CommentSize,
    &comments_indentation::CommentsIndentation,
    &comparisons::CompareObjectsWithEquals,
    &comparisons::ComparisonWithNaN,
    &varargs::ConfusingArgumentToVarargsMethod,
    &operators::ConfusingTernary,
    &strings::ConsecutiveAppendsShouldReuse,
    &strings::ConsecutiveLiteralAppends,
    &naming::CONSTANT_NAME,
    &class_design::ConstantsInInterface,
    &construction::ConstructorCallsOverridableMethod,
    &member_grouping::ConstructorsDeclarationGrouping,
    &class_metrics::CouplingBetweenObjects,
    &covariant_equals::CovariantEquals,
    &import_order::CustomImportOrder,
    &metrics::CyclomaticComplexity,
    &metrics::CyclomaticComplexityPmd,
    &unnecessary::DanglingJavadoc,
    &class_metrics::DataClass,
    &declaration_order::DeclarationOrder,
    &default_comes_last::DefaultComesLast,
    &design_for_extension::DesignForExtension,
    &junit::DetachedTestCase,
    &jdk_usage::DoNotCallGarbageCollectionExplicitly,
    &exceptions::DoNotExtendJavaLangError,
    &exceptions::DoNotExtendJavaLangThrowable,
    &literal_use::DoNotHardCodeSdCard,
    &jdk_usage::DoNotTerminateVm,
    &exceptions::DoNotThrowExceptionInFinally,
    &ejb::DoNotUseThreads,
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
    &block_padding::EmptyLineWrappingInBlock,
    &class_design::EmptyMethodInAbstractClassShouldBeAbstract,
    &empty_statement::EmptyStatement,
    &enums::EnumComparison,
    &equals_avoid_null::EqualsAvoidNull,
    &equals_hash_code::EqualsHashCode,
    &operators::EqualsNull,
    &exceptions::ExceptionAsFlowControl,
    &throw_context::ExceptionThrowShouldUseContext,
    &metrics::ExcessiveImports,
    &parameter_number::ExcessiveParameterList,
    &metrics::ExcessivePublicCount,
    &sizes::ExecutableStatementCount,
    &enums::ExhaustiveSwitchHasDefault,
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
    &class_metrics::GodClass,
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
    &needless::IdenticalConditionalBranches,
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
    &functional_interfaces::ImplicitFunctionalInterface,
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
    &java_beans::InvalidJavaBean,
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
    &junit::JUnitSpelling,
    &junit::JUnitStaticSuite,
    &junit::JUnit4SuitesShouldUseSuiteAnnotation,
    &junit::JUnitUseExpected,
    &loops::LabeledStatement,
    &sizes::LambdaBodyLength,
    &method_references::LambdaCanBeMethodReference,
    &naming::LAMBDA_PARAMETER_NAME,
    &braces::LeftCurly,
    &line_ending::LineEnding,
    &line_length::LineLength,
    &names::LinguisticNaming,
    &comparisons::LiteralsFirstInComparisons,
    &naming::LOCAL_FINAL_VARIABLE_NAME,
    &ejb::LocalHomeNaming,
    &ejb::LocalInterfaceNaming,
    &unused::LocalVariableCouldBeFinal,
    &local_variables::LocalVariableDeclarationShouldBeAtStartOfBlock,
    &naming::LOCAL_VARIABLE_NAME,
    &naming_conventions::LocalVariableNamingConventions,
    &operators::LogicInversion,
    &names::LongVariable,
    &jdk_usage::LooseCoupling,
    &magic_number::MagicNumber,
    &ejb::BeanNaming,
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
    &missing_override::MissingOverridePmd,
    &jdk_usage::MissingSerialVersionUid,
    &class_design::MissingStaticMethodInNonInstantiatableClass,
    &missing_switch_default::MissingSwitchDefault,
    &statements_extra::ModifiedControlVariable,
    &modifier_order::ModifierOrder,
    &modifier_order::ModifierOrderPmd,
    &module_directives::ModuleDirectiveOrder,
    &module_imports::ModuleImportOrder,
    &logging::MoreThanOneLogger,
    &regexp::MultiFileRegexpHeader,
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
    &loops::NonCaseLabelInSwitch,
    &javadoc_tags::NonEmptyAtclauseDescription,
    &non_exhaustive_switch::NonExhaustiveSwitch,
    &serialization::NonSerializableClass,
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
    &openjdk_style::OpenjdkAnnotationLocation,
    &openjdk_style::OpenjdkMethodParameterAlignment,
    &openjdk_style::OpenjdkMethodThrowsAlignment,
    &wrap::OperatorWrap,
    &jdk_usage::OptimizableToArrayCall,
    &outer_type_filename::OuterTypeFilename,
    &sizes::OuterTypeNumber,
    &member_grouping::OverloadMethodsDeclarationOrder,
    &equals_hash_code::OverrideBothEqualsAndHashCodeOnComparable,
    &equals_hash_code::OverrideBothEqualsAndHashcode,
    &jdk_usage::OverridingThreadRun,
    &annotation_style::PackageAnnotation,
    &names::PackageCase,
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
    &early_declarations::PrematureDeclaration,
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
    &redundant_modifier::RedundantModifierCompactSource,
    &this_usage::RedundantThis,
    &regexp::Regexp,
    &regexp::RegexpHeader,
    &regexp::RegexpMultiline,
    &regexp::RegexpOnFilename,
    &regexp_singleline::RegexpSingleline,
    &regexp_singleline::RegexpSinglelineJava,
    &platform_defaults::RelianceOnDefaultCharset,
    &ejb::RemoteInterfaceNaming,
    &ejb::RemoteHomeNaming,
    &collections::ReplaceEnumerationWithIterator,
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
    &test_assertions::SimplifiableTestAssertion,
    &operators::SimplifiedTernary,
    &simplify_boolean_expression::SimplifyBooleanExpression,
    &simplify_boolean_expression::SimplifyBooleanExpressions,
    &simplify_boolean_return::SimplifyBooleanReturn,
    &boolean_returns::SimplifyBooleanReturns,
    &operators::SimplifyConditional,
    &javadoc_tags::SingleLineJavadoc,
    &class_design::SingleMethodSingleton,
    &whitespace::SingleSpaceSeparator,
    &class_design::SingletonClassReturningNewInstance,
    &assigned_values::SingularField,
    &ejb::StaticEjbField,
    &naming::STATIC_VARIABLE_NAME,
    &strings::StringBufferInstantiationWithChar,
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
    &test_assertions::AssertionsShouldIncludeMessage,
    &junit::UnitTestContainsTooManyAsserts,
    &junit::UnitTestShouldIncludeAssert,
    &junit::UnitTestShouldUseAfterAnnotation,
    &junit::UnitTestShouldUseBeforeAnnotation,
    &junit::UnitTestShouldUseTestAnnotation,
    &unnecessary::UnnecessaryAnnotationValueElement,
    &loops::UnnecessaryBlock,
    &junit::UnnecessaryBooleanAssertion,
    &conversions::UnnecessaryBoxing,
    &strings::UnnecessaryCaseChange,
    &conversions::UnnecessaryCast,
    &class_design::UnnecessaryConstructor,
    &needless::UnnecessaryConversionTemporary,
    &unnecessary_qualifier::UnnecessaryFullyQualifiedName,
    &qualified_types::UnnecessaryFullyQualifiedType,
    &unnecessary_import::UnnecessaryImport,
    &class_design::UnnecessaryInterfaceDeclaration,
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
    &varargs::UnnecessaryVarargsArrayCreation,
    &jdk_usage::UnsynchronizedStaticFormatter,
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
    &risky_calls::UnusedReturnValue,
    &unnamed_resource::UnusedTryResourceShouldBeUnnamed,
    &upper_ell::UpperEll,
    &loops::UseArraysAsList,
    &collections::UseCollectionIsEmpty,
    &jdk_usage::UseConcurrentHashMap,
    &logging::UseCorrectExceptionLogging,
    &diamond::UseDiamondOperator,
    &switch_style::UseEnhancedSwitch,
    &collections::UseEnumCollections,
    &strings::UseEqualsToCompareStrings,
    &local_variables::UseExplicitTypes,
    &strings::UseIndexOfChar,
    &risky_calls::UseIoStreamsWithFileItem,
    &platform_defaults::UseLocaleWithCaseConversions,
    &jdk_usage::UseNotifyAllInsteadOfNotify,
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
    &early_declarations::VariableDeclarationUsageDistancePmd,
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
        let ids: Vec<&str> = all_rules().iter().map(|rule| rule.meta().id).collect();
        for pair in ids.windows(2) {
            assert!(pair[0] < pair[1], "`{}` before `{}`", pair[0], pair[1]);
        }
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
