# Rules

A rule mirrors a Checkstyle check unless marked as PMD's, and with default options reports what that check reports with its own. The rules about Javadoc read a comment as Checkstyle does: where it documents a declaration at all, and, like Checkstyle, they report nothing for a comment whose HTML does not add up (a `</p>` that closes nothing, `List<K, V>` outside `{@code}`). Three rules differ on purpose. `line-length` allows 100 columns, the formatter's width, where Checkstyle allows 80. `final-class` and `redundant-modifier` leave out a few cases where Checkstyle asks for a change that would not compile or would change what the code means.

Twenty-seven rules are about layout, for a project that keeps a style of its own instead of the formatter's: `indentation`, `comments-indentation`, `left-curly`, `right-curly`, `google-right-curly`, `whitespace-around`, `whitespace-after`, `no-whitespace-after`, `no-whitespace-before`, `no-whitespace-before-case-default-colon`, `generic-whitespace`, `array-bracket-no-whitespace`, `single-space-separator`, `whitespace-before-empty-body`, `paren-pad`, `typecast-paren-pad`, `method-param-pad`, `empty-for-initializer-pad`, `empty-for-iterator-pad`, `operator-wrap`, `separator-wrap`, `no-line-wrap`, `empty-line-separator`, `annotation-location`, `import-order`, `custom-import-order` and `text-block-google-style-formatting`. All are opt-in and all have fixes. A fix adds, removes or moves whitespace and line breaks, moves an operator or a separator to the other side of a line break, or puts imports in order: no token is added or dropped, and comments keep their text. A few diagnostics have no fix, where there is no one place to put a thing: a `;` that stands alone on a line, a text block whose opening quotes would have to move away from the `=`, or where a fix would do harm: `- -x`, which would become `--x`, and imports with a comment after the last, which would end up next to another import. `indentation` measures as Checkstyle does, by what a line is part of, so the same line can be right at more than one indentation; its fix moves a line to the nearest of them, and after one pass the lines inside follow in the next, which `--fix` runs until nothing changes.

<!-- `cargo xtask docs` writes what follows. -->

| Rule | Mirrors | Default | Fix |
|---|---|---|---|
| [`abbreviation-as-word-in-name`](#abbreviation-as-word-in-name) | Checkstyle AbbreviationAsWordInName |  |  |
| [`abstract-class-name`](#abstract-class-name) | Checkstyle AbstractClassName |  |  |
| [`abstract-class-without-abstract-method`](#abstract-class-without-abstract-method) | PMD AbstractClassWithoutAbstractMethod |  |  |
| [`abstract-class-without-any-method`](#abstract-class-without-any-method) | PMD AbstractClassWithoutAnyMethod |  |  |
| [`accessor-class-generation`](#accessor-class-generation) | PMD AccessorClassGeneration |  |  |
| [`accessor-method-generation`](#accessor-method-generation) | PMD AccessorMethodGeneration |  |  |
| [`add-empty-string`](#add-empty-string) | PMD AddEmptyString |  |  |
| [`annotated-declaration-visibility`](#annotated-declaration-visibility) | Checkstyle AnnotatedDeclarationVisibility |  |  |
| [`annotation-location`](#annotation-location) | Checkstyle AnnotationLocation |  | yes |
| [`annotation-on-same-line`](#annotation-on-same-line) | Checkstyle AnnotationOnSameLine |  | yes |
| [`annotation-use-style`](#annotation-use-style) | Checkstyle AnnotationUseStyle |  |  |
| [`anon-inner-length`](#anon-inner-length) | Checkstyle AnonInnerLength |  |  |
| [`append-character-with-char`](#append-character-with-char) | PMD AppendCharacterWithChar |  |  |
| [`array-bracket-no-whitespace`](#array-bracket-no-whitespace) | Checkstyle ArrayBracketNoWhitespace |  | yes |
| [`array-is-stored-directly`](#array-is-stored-directly) | PMD ArrayIsStoredDirectly |  |  |
| [`array-trailing-comma`](#array-trailing-comma) | Checkstyle ArrayTrailingComma |  |  |
| [`array-type-style`](#array-type-style) | Checkstyle ArrayTypeStyle, PMD CStyleArrayDeclaration | yes | yes |
| [`assert-equals-argument-order`](#assert-equals-argument-order) | PMD AssertEqualsArgumentOrder |  |  |
| [`assert-statement-in-test`](#assert-statement-in-test) | PMD AssertStatementInTest |  |  |
| [`assignment-in-operand`](#assignment-in-operand) | PMD AssignmentInOperand |  |  |
| [`assignment-to-non-final-static`](#assignment-to-non-final-static) | PMD AssignmentToNonFinalStatic |  |  |
| [`at-least-one-constructor`](#at-least-one-constructor) | PMD AtLeastOneConstructor |  |  |
| [`atclause-order`](#atclause-order) | Checkstyle AtclauseOrder |  |  |
| [`avoid-accessibility-alteration`](#avoid-accessibility-alteration) | PMD AvoidAccessibilityAlteration |  |  |
| [`avoid-array-loops`](#avoid-array-loops) | PMD AvoidArrayLoops |  |  |
| [`avoid-branching-statement-as-last-in-loop`](#avoid-branching-statement-as-last-in-loop) | PMD AvoidBranchingStatementAsLastInLoop |  |  |
| [`avoid-calendar-date-creation`](#avoid-calendar-date-creation) | PMD AvoidCalendarDateCreation |  |  |
| [`avoid-calling-finalize`](#avoid-calling-finalize) | PMD AvoidCallingFinalize |  |  |
| [`avoid-catching-generic-exception`](#avoid-catching-generic-exception) | PMD AvoidCatchingGenericException |  |  |
| [`avoid-decimal-literals-in-big-decimal-constructor`](#avoid-decimal-literals-in-big-decimal-constructor) | PMD AvoidDecimalLiteralsInBigDecimalConstructor |  |  |
| [`avoid-deeply-nested-if-stmts`](#avoid-deeply-nested-if-stmts) | PMD AvoidDeeplyNestedIfStmts |  |  |
| [`avoid-dollar-signs`](#avoid-dollar-signs) | PMD AvoidDollarSigns |  |  |
| [`avoid-double-brace-initialization`](#avoid-double-brace-initialization) | Checkstyle AvoidDoubleBraceInitialization |  |  |
| [`avoid-duplicate-literals`](#avoid-duplicate-literals) | PMD AvoidDuplicateLiterals |  |  |
| [`avoid-escaped-unicode-characters`](#avoid-escaped-unicode-characters) | Checkstyle AvoidEscapedUnicodeCharacters |  |  |
| [`avoid-field-name-matching-method-name`](#avoid-field-name-matching-method-name) | PMD AvoidFieldNameMatchingMethodName |  |  |
| [`avoid-field-name-matching-type-name`](#avoid-field-name-matching-type-name) | PMD AvoidFieldNameMatchingTypeName |  |  |
| [`avoid-file-stream`](#avoid-file-stream) | PMD AvoidFileStream |  |  |
| [`avoid-inline-conditionals`](#avoid-inline-conditionals) | Checkstyle AvoidInlineConditionals |  |  |
| [`avoid-instanceof-checks-in-catch-clause`](#avoid-instanceof-checks-in-catch-clause) | PMD AvoidInstanceofChecksInCatchClause |  |  |
| [`avoid-instantiating-objects-in-loops`](#avoid-instantiating-objects-in-loops) | PMD AvoidInstantiatingObjectsInLoops |  |  |
| [`avoid-literals-in-if-condition`](#avoid-literals-in-if-condition) | PMD AvoidLiteralsInIfCondition |  |  |
| [`avoid-message-digest-field`](#avoid-message-digest-field) | PMD AvoidMessageDigestField |  |  |
| [`avoid-module-import`](#avoid-module-import) | Checkstyle AvoidModuleImport |  |  |
| [`avoid-multiple-unary-operators`](#avoid-multiple-unary-operators) | PMD AvoidMultipleUnaryOperators |  |  |
| [`avoid-nested-blocks`](#avoid-nested-blocks) | Checkstyle AvoidNestedBlocks | yes |  |
| [`avoid-no-argument-super-constructor-call`](#avoid-no-argument-super-constructor-call) | Checkstyle AvoidNoArgumentSuperConstructorCall |  |  |
| [`avoid-print-stack-trace`](#avoid-print-stack-trace) | PMD AvoidPrintStackTrace |  |  |
| [`avoid-reassigning-catch-variables`](#avoid-reassigning-catch-variables) | PMD AvoidReassigningCatchVariables |  |  |
| [`avoid-reassigning-loop-variables`](#avoid-reassigning-loop-variables) | PMD AvoidReassigningLoopVariables |  |  |
| [`avoid-reassigning-parameters`](#avoid-reassigning-parameters) | PMD AvoidReassigningParameters |  |  |
| [`avoid-rethrowing-exception`](#avoid-rethrowing-exception) | PMD AvoidRethrowingException |  |  |
| [`avoid-star-import`](#avoid-star-import) | Checkstyle AvoidStarImport, PMD OnDemandImport | yes |  |
| [`avoid-static-import`](#avoid-static-import) | Checkstyle AvoidStaticImport |  |  |
| [`avoid-string-buffer-field`](#avoid-string-buffer-field) | PMD AvoidStringBufferField |  |  |
| [`avoid-synchronized-at-method-level`](#avoid-synchronized-at-method-level) | PMD AvoidSynchronizedAtMethodLevel |  |  |
| [`avoid-synchronized-statement`](#avoid-synchronized-statement) | PMD AvoidSynchronizedStatement |  |  |
| [`avoid-thread-group`](#avoid-thread-group) | PMD AvoidThreadGroup |  |  |
| [`avoid-throwing-new-instance-of-same-exception`](#avoid-throwing-new-instance-of-same-exception) | PMD AvoidThrowingNewInstanceOfSameException |  |  |
| [`avoid-throwing-null-pointer-exception`](#avoid-throwing-null-pointer-exception) | PMD AvoidThrowingNullPointerException |  |  |
| [`avoid-throwing-raw-exception-types`](#avoid-throwing-raw-exception-types) | PMD AvoidThrowingRawExceptionTypes |  |  |
| [`avoid-unchecked-exceptions-in-signatures`](#avoid-unchecked-exceptions-in-signatures) | PMD AvoidUncheckedExceptionsInSignatures |  |  |
| [`avoid-using-hard-coded-ip`](#avoid-using-hard-coded-ip) | PMD AvoidUsingHardCodedIP |  |  |
| [`avoid-using-native-code`](#avoid-using-native-code) | PMD AvoidUsingNativeCode |  |  |
| [`avoid-using-octal-values`](#avoid-using-octal-values) | PMD AvoidUsingOctalValues |  |  |
| [`avoid-using-volatile`](#avoid-using-volatile) | PMD AvoidUsingVolatile |  |  |
| [`big-integer-instantiation`](#big-integer-instantiation) | PMD BigIntegerInstantiation |  |  |
| [`block-comment-end-position`](#block-comment-end-position) | Checkstyle BlockCommentEndPosition |  | yes |
| [`boolean-expression-complexity`](#boolean-expression-complexity) | Checkstyle BooleanExpressionComplexity |  |  |
| [`boolean-get-method-name`](#boolean-get-method-name) | PMD BooleanGetMethodName |  |  |
| [`broken-null-check`](#broken-null-check) | PMD BrokenNullCheck |  |  |
| [`call-super-first`](#call-super-first) | PMD CallSuperFirst |  |  |
| [`call-super-in-constructor`](#call-super-in-constructor) | PMD CallSuperInConstructor |  |  |
| [`call-super-last`](#call-super-last) | PMD CallSuperLast |  |  |
| [`catch-parameter-name`](#catch-parameter-name) | Checkstyle CatchParameterName |  |  |
| [`check-result-set`](#check-result-set) | PMD CheckResultSet |  |  |
| [`check-skip-result`](#check-skip-result) | PMD CheckSkipResult |  |  |
| [`class-cast-exception-with-to-array`](#class-cast-exception-with-to-array) | PMD ClassCastExceptionWithToArray |  |  |
| [`class-data-abstraction-coupling`](#class-data-abstraction-coupling) | Checkstyle ClassDataAbstractionCoupling |  |  |
| [`class-fan-out-complexity`](#class-fan-out-complexity) | Checkstyle ClassFanOutComplexity |  |  |
| [`class-header-wrap-openjdk`](#class-header-wrap-openjdk) | Checkstyle ClassHeaderWrapOpenjdk |  |  |
| [`class-member-implied-modifier`](#class-member-implied-modifier) | Checkstyle ClassMemberImpliedModifier |  |  |
| [`class-naming-conventions`](#class-naming-conventions) | PMD ClassNamingConventions |  |  |
| [`class-type-parameter-name`](#class-type-parameter-name) | Checkstyle ClassTypeParameterName |  |  |
| [`class-with-only-private-constructors-should-be-final`](#class-with-only-private-constructors-should-be-final) | PMD ClassWithOnlyPrivateConstructorsShouldBeFinal |  |  |
| [`clone-method-must-be-public`](#clone-method-must-be-public) | PMD CloneMethodMustBePublic |  |  |
| [`clone-method-must-implement-cloneable`](#clone-method-must-implement-cloneable) | PMD CloneMethodMustImplementCloneable |  |  |
| [`clone-method-return-type-must-match-class-name`](#clone-method-return-type-must-match-class-name) | PMD CloneMethodReturnTypeMustMatchClassName |  |  |
| [`close-resource`](#close-resource) | PMD CloseResource |  |  |
| [`cognitive-complexity`](#cognitive-complexity) | PMD CognitiveComplexity |  |  |
| [`collapsible-if-statements`](#collapsible-if-statements) | PMD CollapsibleIfStatements |  |  |
| [`collection-type-mismatch`](#collection-type-mismatch) | PMD CollectionTypeMismatch |  |  |
| [`comment-content`](#comment-content) | PMD CommentContent |  |  |
| [`comment-default-access-modifier`](#comment-default-access-modifier) | PMD CommentDefaultAccessModifier |  |  |
| [`comment-required`](#comment-required) | PMD CommentRequired |  |  |
| [`comment-size`](#comment-size) | PMD CommentSize |  |  |
| [`comments-indentation`](#comments-indentation) | Checkstyle CommentsIndentation |  | yes |
| [`compare-objects-with-equals`](#compare-objects-with-equals) | PMD CompareObjectsWithEquals |  |  |
| [`comparison-with-nan`](#comparison-with-nan) | PMD ComparisonWithNaN |  |  |
| [`confusing-argument-to-varargs-method`](#confusing-argument-to-varargs-method) | PMD ConfusingArgumentToVarargsMethod |  |  |
| [`confusing-ternary`](#confusing-ternary) | PMD ConfusingTernary |  |  |
| [`consecutive-appends-should-reuse`](#consecutive-appends-should-reuse) | PMD ConsecutiveAppendsShouldReuse |  |  |
| [`consecutive-literal-appends`](#consecutive-literal-appends) | PMD ConsecutiveLiteralAppends |  |  |
| [`constant-name`](#constant-name) | Checkstyle ConstantName |  |  |
| [`constants-in-interface`](#constants-in-interface) | PMD ConstantsInInterface |  |  |
| [`constructor-calls-overridable-method`](#constructor-calls-overridable-method) | PMD ConstructorCallsOverridableMethod |  |  |
| [`constructors-declaration-grouping`](#constructors-declaration-grouping) | Checkstyle ConstructorsDeclarationGrouping |  |  |
| [`coupling-between-objects`](#coupling-between-objects) | PMD CouplingBetweenObjects |  |  |
| [`covariant-equals`](#covariant-equals) | Checkstyle CovariantEquals | yes |  |
| [`custom-import-order`](#custom-import-order) | Checkstyle CustomImportOrder |  | yes |
| [`cyclomatic-complexity`](#cyclomatic-complexity) | Checkstyle CyclomaticComplexity |  |  |
| [`cyclomatic-complexity-pmd`](#cyclomatic-complexity-pmd) | PMD CyclomaticComplexity |  |  |
| [`dangling-javadoc`](#dangling-javadoc) | PMD DanglingJavadoc |  |  |
| [`data-class`](#data-class) | PMD DataClass |  |  |
| [`declaration-order`](#declaration-order) | Checkstyle DeclarationOrder |  |  |
| [`default-comes-last`](#default-comes-last) | Checkstyle DefaultComesLast, PMD DefaultLabelNotLastInSwitch | yes |  |
| [`design-for-extension`](#design-for-extension) | Checkstyle DesignForExtension |  |  |
| [`detached-test-case`](#detached-test-case) | PMD DetachedTestCase |  |  |
| [`do-not-call-garbage-collection-explicitly`](#do-not-call-garbage-collection-explicitly) | PMD DoNotCallGarbageCollectionExplicitly |  |  |
| [`do-not-extend-java-lang-error`](#do-not-extend-java-lang-error) | PMD DoNotExtendJavaLangError |  |  |
| [`do-not-extend-java-lang-throwable`](#do-not-extend-java-lang-throwable) | PMD DoNotExtendJavaLangThrowable |  |  |
| [`do-not-hard-code-sd-card`](#do-not-hard-code-sd-card) | PMD DoNotHardCodeSDCard |  |  |
| [`do-not-terminate-vm`](#do-not-terminate-vm) | PMD DoNotTerminateVM |  |  |
| [`do-not-throw-exception-in-finally`](#do-not-throw-exception-in-finally) | PMD DoNotThrowExceptionInFinally |  |  |
| [`do-not-use-threads`](#do-not-use-threads) | PMD DoNotUseThreads |  |  |
| [`dont-call-thread-run`](#dont-call-thread-run) | PMD DontCallThreadRun |  |  |
| [`dont-use-float-type-for-loop-indices`](#dont-use-float-type-for-loop-indices) | PMD DontUseFloatTypeForLoopIndices |  |  |
| [`double-brace-initialization`](#double-brace-initialization) | PMD DoubleBraceInitialization |  |  |
| [`double-checked-locking`](#double-checked-locking) | PMD DoubleCheckedLocking |  |  |
| [`empty-block`](#empty-block) | Checkstyle EmptyBlock | yes |  |
| [`empty-catch-block`](#empty-catch-block) | Checkstyle EmptyCatchBlock, PMD EmptyCatchBlock | yes |  |
| [`empty-control-statement`](#empty-control-statement) | PMD EmptyControlStatement |  |  |
| [`empty-finalizer`](#empty-finalizer) | PMD EmptyFinalizer |  |  |
| [`empty-for-initializer-pad`](#empty-for-initializer-pad) | Checkstyle EmptyForInitializerPad |  | yes |
| [`empty-for-iterator-pad`](#empty-for-iterator-pad) | Checkstyle EmptyForIteratorPad |  | yes |
| [`empty-line-separator`](#empty-line-separator) | Checkstyle EmptyLineSeparator |  | yes |
| [`empty-line-wrapping-in-block`](#empty-line-wrapping-in-block) | Checkstyle EmptyLineWrappingInBlock |  | yes |
| [`empty-method-in-abstract-class-should-be-abstract`](#empty-method-in-abstract-class-should-be-abstract) | PMD EmptyMethodInAbstractClassShouldBeAbstract |  |  |
| [`empty-statement`](#empty-statement) | Checkstyle EmptyStatement | yes | yes |
| [`enum-comparison`](#enum-comparison) | PMD EnumComparison |  |  |
| [`equals-avoid-null`](#equals-avoid-null) | Checkstyle EqualsAvoidNull |  | yes |
| [`equals-hash-code`](#equals-hash-code) | Checkstyle EqualsHashCode | yes |  |
| [`equals-null`](#equals-null) | PMD EqualsNull |  |  |
| [`exception-as-flow-control`](#exception-as-flow-control) | PMD ExceptionAsFlowControl |  |  |
| [`exception-throw-should-use-context`](#exception-throw-should-use-context) | Checkstyle ExceptionThrowShouldUseContext |  |  |
| [`excessive-imports`](#excessive-imports) | PMD ExcessiveImports |  |  |
| [`excessive-parameter-list`](#excessive-parameter-list) | PMD ExcessiveParameterList |  |  |
| [`excessive-public-count`](#excessive-public-count) | PMD ExcessivePublicCount |  |  |
| [`executable-statement-count`](#executable-statement-count) | Checkstyle ExecutableStatementCount |  |  |
| [`exhaustive-switch-has-default`](#exhaustive-switch-has-default) | PMD ExhaustiveSwitchHasDefault |  |  |
| [`explicit-initialization`](#explicit-initialization) | Checkstyle ExplicitInitialization | yes | yes |
| [`expression-over-block-lambda`](#expression-over-block-lambda) | Checkstyle ExpressionOverBlockLambda |  | yes |
| [`extends-object`](#extends-object) | PMD ExtendsObject |  |  |
| [`fall-through`](#fall-through) | Checkstyle FallThrough, PMD ImplicitSwitchFallThrough | yes |  |
| [`field-declarations-should-be-at-start-of-class`](#field-declarations-should-be-at-start-of-class) | PMD FieldDeclarationsShouldBeAtStartOfClass |  |  |
| [`field-naming-conventions`](#field-naming-conventions) | PMD FieldNamingConventions |  |  |
| [`file-length`](#file-length) | Checkstyle FileLength |  |  |
| [`file-tab-character`](#file-tab-character) | Checkstyle FileTabCharacter |  |  |
| [`final-class`](#final-class) | Checkstyle FinalClass | yes |  |
| [`final-field-could-be-static`](#final-field-could-be-static) | PMD FinalFieldCouldBeStatic |  |  |
| [`final-local-variable`](#final-local-variable) | Checkstyle FinalLocalVariable |  |  |
| [`final-parameter-in-abstract-method`](#final-parameter-in-abstract-method) | PMD FinalParameterInAbstractMethod |  |  |
| [`final-parameters`](#final-parameters) | Checkstyle FinalParameters |  | yes |
| [`final-pattern-variable`](#final-pattern-variable) | Checkstyle FinalPatternVariable |  | yes |
| [`finalize-does-not-call-super-finalize`](#finalize-does-not-call-super-finalize) | PMD FinalizeDoesNotCallSuperFinalize |  |  |
| [`finalize-only-calls-super-finalize`](#finalize-only-calls-super-finalize) | PMD FinalizeOnlyCallsSuperFinalize |  |  |
| [`finalize-overloaded`](#finalize-overloaded) | PMD FinalizeOverloaded |  |  |
| [`finalize-should-be-protected`](#finalize-should-be-protected) | PMD FinalizeShouldBeProtected |  |  |
| [`for-loop-can-be-foreach`](#for-loop-can-be-foreach) | PMD ForLoopCanBeForeach |  |  |
| [`for-loop-should-be-while-loop`](#for-loop-should-be-while-loop) | PMD ForLoopShouldBeWhileLoop |  |  |
| [`for-loop-variable-count`](#for-loop-variable-count) | PMD ForLoopVariableCount |  |  |
| [`formal-parameter-naming-conventions`](#formal-parameter-naming-conventions) | PMD FormalParameterNamingConventions |  |  |
| [`generic-whitespace`](#generic-whitespace) | Checkstyle GenericWhitespace |  | yes |
| [`god-class`](#god-class) | PMD GodClass |  |  |
| [`google-method-name`](#google-method-name) | Checkstyle GoogleMethodName |  |  |
| [`google-non-constant-field-name`](#google-non-constant-field-name) | Checkstyle GoogleNonConstantFieldName |  |  |
| [`google-right-curly`](#google-right-curly) | Checkstyle GoogleRightCurly |  | yes |
| [`guard-log-statement`](#guard-log-statement) | PMD GuardLogStatement |  |  |
| [`hard-coded-crypto-key`](#hard-coded-crypto-key) | PMD HardCodedCryptoKey |  |  |
| [`header`](#header) | Checkstyle Header | yes |  |
| [`hex-literal-case`](#hex-literal-case) | Checkstyle HexLiteralCase |  |  |
| [`hidden-field`](#hidden-field) | Checkstyle HiddenField |  |  |
| [`hide-utility-class-constructor`](#hide-utility-class-constructor) | Checkstyle HideUtilityClassConstructor | yes |  |
| [`idempotent-operations`](#idempotent-operations) | PMD IdempotentOperations |  |  |
| [`identical-catch-branches`](#identical-catch-branches) | PMD IdenticalCatchBranches |  |  |
| [`identical-conditional-branches`](#identical-conditional-branches) | PMD IdenticalConditionalBranches |  |  |
| [`illegal-block-tag`](#illegal-block-tag) | Checkstyle IllegalBlockTag |  |  |
| [`illegal-catch`](#illegal-catch) | Checkstyle IllegalCatch |  |  |
| [`illegal-identifier-name`](#illegal-identifier-name) | Checkstyle IllegalIdentifierName |  |  |
| [`illegal-import`](#illegal-import) | Checkstyle IllegalImport | yes |  |
| [`illegal-instantiation`](#illegal-instantiation) | Checkstyle IllegalInstantiation |  |  |
| [`illegal-symbol`](#illegal-symbol) | Checkstyle IllegalSymbol |  |  |
| [`illegal-throws`](#illegal-throws) | Checkstyle IllegalThrows |  |  |
| [`illegal-token`](#illegal-token) | Checkstyle IllegalToken |  |  |
| [`illegal-token-text`](#illegal-token-text) | Checkstyle IllegalTokenText |  |  |
| [`illegal-type`](#illegal-type) | Checkstyle IllegalType |  |  |
| [`immutable-field`](#immutable-field) | PMD ImmutableField |  |  |
| [`implicit-functional-interface`](#implicit-functional-interface) | PMD ImplicitFunctionalInterface |  |  |
| [`import-control`](#import-control) | Checkstyle ImportControl, once configured |  |  |
| [`import-order`](#import-order) | Checkstyle ImportOrder |  | yes |
| [`inappropriate-javadoc-block-tags-on-field`](#inappropriate-javadoc-block-tags-on-field) | Checkstyle InappropriateJavadocBlockTagsOnField |  |  |
| [`inappropriate-javadoc-block-tags-on-package`](#inappropriate-javadoc-block-tags-on-package) | Checkstyle InappropriateJavadocBlockTagsOnPackage |  |  |
| [`inappropriate-javadoc-block-tags-on-type`](#inappropriate-javadoc-block-tags-on-type) | Checkstyle InappropriateJavadocBlockTagsOnType |  |  |
| [`indentation`](#indentation) | Checkstyle Indentation |  | yes |
| [`inefficient-empty-string-check`](#inefficient-empty-string-check) | PMD InefficientEmptyStringCheck |  |  |
| [`inefficient-string-buffering`](#inefficient-string-buffering) | PMD InefficientStringBuffering |  |  |
| [`inner-assignment`](#inner-assignment) | Checkstyle InnerAssignment | yes |  |
| [`inner-type-last`](#inner-type-last) | Checkstyle InnerTypeLast |  |  |
| [`insecure-crypto-iv`](#insecure-crypto-iv) | PMD InsecureCryptoIv |  |  |
| [`instantiable-utility-class`](#instantiable-utility-class) | PMD InstantiableUtilityClass |  |  |
| [`instantiation-to-get-class`](#instantiation-to-get-class) | PMD InstantiationToGetClass |  |  |
| [`insufficient-string-buffer-declaration`](#insufficient-string-buffer-declaration) | PMD InsufficientStringBufferDeclaration |  |  |
| [`interface-is-type`](#interface-is-type) | Checkstyle InterfaceIsType |  |  |
| [`interface-member-implied-modifier`](#interface-member-implied-modifier) | Checkstyle InterfaceMemberImpliedModifier |  |  |
| [`interface-type-parameter-name`](#interface-type-parameter-name) | Checkstyle InterfaceTypeParameterName |  |  |
| [`invalid-java-bean`](#invalid-java-bean) | PMD InvalidJavaBean |  |  |
| [`invalid-javadoc-position`](#invalid-javadoc-position) | Checkstyle InvalidJavadocPosition | yes |  |
| [`invalid-log-message-format`](#invalid-log-message-format) | PMD InvalidLogMessageFormat |  |  |
| [`java-ncss`](#java-ncss) | Checkstyle JavaNCSS |  |  |
| [`javadoc-block-tag-location`](#javadoc-block-tag-location) | Checkstyle JavadocBlockTagLocation |  |  |
| [`javadoc-content-location`](#javadoc-content-location) | Checkstyle JavadocContentLocation |  |  |
| [`javadoc-end-comment-delimiter`](#javadoc-end-comment-delimiter) | Checkstyle JavadocEndCommentDelimiter |  | yes |
| [`javadoc-leading-asterisk-align`](#javadoc-leading-asterisk-align) | Checkstyle JavadocLeadingAsteriskAlign |  |  |
| [`javadoc-link-first-occurrence`](#javadoc-link-first-occurrence) | Checkstyle JavadocLinkFirstOccurrence |  |  |
| [`javadoc-link-well-known-api`](#javadoc-link-well-known-api) | Checkstyle JavadocLinkWellKnownApi |  | yes |
| [`javadoc-method`](#javadoc-method) | Checkstyle JavadocMethod |  |  |
| [`javadoc-missing-leading-asterisk`](#javadoc-missing-leading-asterisk) | Checkstyle JavadocMissingLeadingAsterisk |  | yes |
| [`javadoc-missing-whitespace-after-asterisk`](#javadoc-missing-whitespace-after-asterisk) | Checkstyle JavadocMissingWhitespaceAfterAsterisk |  | yes |
| [`javadoc-no-error-in-throws-tag`](#javadoc-no-error-in-throws-tag) | Checkstyle JavadocNoErrorInThrowsTag |  |  |
| [`javadoc-package`](#javadoc-package) | Checkstyle JavadocPackage |  |  |
| [`javadoc-paragraph`](#javadoc-paragraph) | Checkstyle JavadocParagraph |  | yes |
| [`javadoc-param-order`](#javadoc-param-order) | Checkstyle JavadocParamOrder |  |  |
| [`javadoc-regexp`](#javadoc-regexp) | Checkstyle JavadocRegexp |  |  |
| [`javadoc-see-tag-order`](#javadoc-see-tag-order) | Checkstyle JavadocSeeTagOrder |  |  |
| [`javadoc-tag-continuation-indentation`](#javadoc-tag-continuation-indentation) | Checkstyle JavadocTagContinuationIndentation |  |  |
| [`javadoc-throws-order`](#javadoc-throws-order) | Checkstyle JavadocThrowsOrder |  |  |
| [`javadoc-type`](#javadoc-type) | Checkstyle JavadocType |  |  |
| [`javadoc-utilizing-trailing-space`](#javadoc-utilizing-trailing-space) | Checkstyle JavadocUtilizingTrailingSpace |  |  |
| [`javadoc-variable`](#javadoc-variable) | Checkstyle JavadocVariable |  |  |
| [`jumbled-incrementer`](#jumbled-incrementer) | PMD JumbledIncrementer |  |  |
| [`junit-jupiter-test-no-private-modifier`](#junit-jupiter-test-no-private-modifier) | PMD JUnitJupiterTestNoPrivateModifier |  |  |
| [`junit-jupiter-test-should-be-package-private`](#junit-jupiter-test-should-be-package-private) | PMD JUnitJupiterTestShouldBePackagePrivate |  |  |
| [`junit-spelling`](#junit-spelling) | PMD JUnitSpelling |  |  |
| [`junit-static-suite`](#junit-static-suite) | PMD JUnitStaticSuite |  |  |
| [`junit-suites-should-use-suite-annotation`](#junit-suites-should-use-suite-annotation) | PMD JUnit4SuitesShouldUseSuiteAnnotation |  |  |
| [`junit-use-expected`](#junit-use-expected) | PMD JUnitUseExpected |  |  |
| [`labeled-statement`](#labeled-statement) | PMD LabeledStatement |  |  |
| [`lambda-body-length`](#lambda-body-length) | Checkstyle LambdaBodyLength |  |  |
| [`lambda-can-be-method-reference`](#lambda-can-be-method-reference) | PMD LambdaCanBeMethodReference |  | yes |
| [`lambda-parameter-name`](#lambda-parameter-name) | Checkstyle LambdaParameterName | yes |  |
| [`left-curly`](#left-curly) | Checkstyle LeftCurly |  | yes |
| [`line-ending`](#line-ending) | Checkstyle LineEnding |  | yes |
| [`line-length`](#line-length) | Checkstyle LineLength |  |  |
| [`linguistic-naming`](#linguistic-naming) | PMD LinguisticNaming |  |  |
| [`literals-first-in-comparisons`](#literals-first-in-comparisons) | PMD LiteralsFirstInComparisons |  |  |
| [`local-final-variable-name`](#local-final-variable-name) | Checkstyle LocalFinalVariableName | yes |  |
| [`local-home-naming-convention`](#local-home-naming-convention) | PMD LocalHomeNamingConvention |  |  |
| [`local-interface-session-naming-convention`](#local-interface-session-naming-convention) | PMD LocalInterfaceSessionNamingConvention |  |  |
| [`local-variable-could-be-final`](#local-variable-could-be-final) | PMD LocalVariableCouldBeFinal |  |  |
| [`local-variable-declaration-should-be-at-start-of-block`](#local-variable-declaration-should-be-at-start-of-block) | PMD LocalVariableDeclarationShouldBeAtStartOfBlock |  |  |
| [`local-variable-name`](#local-variable-name) | Checkstyle LocalVariableName | yes |  |
| [`local-variable-naming-conventions`](#local-variable-naming-conventions) | PMD LocalVariableNamingConventions |  |  |
| [`logic-inversion`](#logic-inversion) | PMD LogicInversion |  |  |
| [`long-variable`](#long-variable) | PMD LongVariable |  |  |
| [`loose-coupling`](#loose-coupling) | PMD LooseCoupling |  |  |
| [`magic-number`](#magic-number) | Checkstyle MagicNumber |  |  |
| [`mdb-and-session-bean-naming-convention`](#mdb-and-session-bean-naming-convention) | PMD MDBAndSessionBeanNamingConvention |  |  |
| [`member-name`](#member-name) | Checkstyle MemberName | yes |  |
| [`method-argument-could-be-final`](#method-argument-could-be-final) | PMD MethodArgumentCouldBeFinal |  |  |
| [`method-count`](#method-count) | Checkstyle MethodCount |  |  |
| [`method-length`](#method-length) | Checkstyle MethodLength |  |  |
| [`method-name`](#method-name) | Checkstyle MethodName |  |  |
| [`method-naming-conventions`](#method-naming-conventions) | PMD MethodNamingConventions |  |  |
| [`method-param-pad`](#method-param-pad) | Checkstyle MethodParamPad |  | yes |
| [`method-returns-internal-array`](#method-returns-internal-array) | PMD MethodReturnsInternalArray |  |  |
| [`method-type-parameter-name`](#method-type-parameter-name) | Checkstyle MethodTypeParameterName |  |  |
| [`method-with-same-name-as-enclosing-class`](#method-with-same-name-as-enclosing-class) | PMD MethodWithSameNameAsEnclosingClass |  |  |
| [`misplaced-null-check`](#misplaced-null-check) | PMD MisplacedNullCheck |  |  |
| [`missing-ctor`](#missing-ctor) | Checkstyle MissingCtor |  |  |
| [`missing-deprecated`](#missing-deprecated) | Checkstyle MissingDeprecated | yes |  |
| [`missing-javadoc-method`](#missing-javadoc-method) | Checkstyle MissingJavadocMethod |  |  |
| [`missing-javadoc-package`](#missing-javadoc-package) | Checkstyle MissingJavadocPackage |  |  |
| [`missing-javadoc-type`](#missing-javadoc-type) | Checkstyle MissingJavadocType |  |  |
| [`missing-null-case-in-switch`](#missing-null-case-in-switch) | Checkstyle MissingNullCaseInSwitch |  |  |
| [`missing-override`](#missing-override) | Checkstyle MissingOverride | yes |  |
| [`missing-override-on-record-accessor`](#missing-override-on-record-accessor) | Checkstyle MissingOverrideOnRecordAccessor |  | yes |
| [`missing-override-pmd`](#missing-override-pmd) | PMD MissingOverride |  | yes |
| [`missing-serial-version-uid`](#missing-serial-version-uid) | PMD MissingSerialVersionUID |  |  |
| [`missing-static-method-in-non-instantiatable-class`](#missing-static-method-in-non-instantiatable-class) | PMD MissingStaticMethodInNonInstantiatableClass |  |  |
| [`missing-switch-default`](#missing-switch-default) | Checkstyle MissingSwitchDefault | yes |  |
| [`modified-control-variable`](#modified-control-variable) | Checkstyle ModifiedControlVariable |  |  |
| [`modifier-order`](#modifier-order) | Checkstyle ModifierOrder | yes | yes |
| [`modifier-order-pmd`](#modifier-order-pmd) | PMD ModifierOrder |  | yes |
| [`module-directive-order`](#module-directive-order) | Checkstyle ModuleDirectiveOrder |  | yes |
| [`module-import-order`](#module-import-order) | Checkstyle ModuleImportOrder |  |  |
| [`more-than-one-logger`](#more-than-one-logger) | PMD MoreThanOneLogger |  |  |
| [`multi-file-regexp-header`](#multi-file-regexp-header) | Checkstyle MultiFileRegexpHeader | yes |  |
| [`multiline-comment-leading-asterisk-presence`](#multiline-comment-leading-asterisk-presence) | Checkstyle MultilineCommentLeadingAsteriskPresence |  |  |
| [`multiple-string-literals`](#multiple-string-literals) | Checkstyle MultipleStringLiterals |  |  |
| [`multiple-variable-declarations`](#multiple-variable-declarations) | Checkstyle MultipleVariableDeclarations | yes |  |
| [`mutable-exception`](#mutable-exception) | Checkstyle MutableException |  |  |
| [`mutable-static-state`](#mutable-static-state) | PMD MutableStaticState |  |  |
| [`ncss-count`](#ncss-count) | PMD NcssCount |  |  |
| [`need-braces`](#need-braces) | Checkstyle NeedBraces, PMD ControlStatementBraces | yes | yes |
| [`nested-for-depth`](#nested-for-depth) | Checkstyle NestedForDepth |  |  |
| [`nested-if-depth`](#nested-if-depth) | Checkstyle NestedIfDepth |  |  |
| [`nested-try-depth`](#nested-try-depth) | Checkstyle NestedTryDepth |  |  |
| [`newline-at-end-of-file`](#newline-at-end-of-file) | Checkstyle NewlineAtEndOfFile | yes | yes |
| [`no-array-trailing-comma`](#no-array-trailing-comma) | Checkstyle NoArrayTrailingComma |  |  |
| [`no-cause-get-message-in-exception-constructor`](#no-cause-get-message-in-exception-constructor) | Checkstyle NoCauseGetMessageInExceptionConstructor |  |  |
| [`no-clone`](#no-clone) | Checkstyle NoClone |  |  |
| [`no-code-in-file`](#no-code-in-file) | Checkstyle NoCodeInFile |  |  |
| [`no-enum-trailing-comma`](#no-enum-trailing-comma) | Checkstyle NoEnumTrailingComma |  |  |
| [`no-finalizer`](#no-finalizer) | Checkstyle NoFinalizer | yes |  |
| [`no-line-wrap`](#no-line-wrap) | Checkstyle NoLineWrap |  | yes |
| [`no-package`](#no-package) | PMD NoPackage |  |  |
| [`no-whitespace-after`](#no-whitespace-after) | Checkstyle NoWhitespaceAfter |  | yes |
| [`no-whitespace-before`](#no-whitespace-before) | Checkstyle NoWhitespaceBefore |  | yes |
| [`no-whitespace-before-case-default-colon`](#no-whitespace-before-case-default-colon) | Checkstyle NoWhitespaceBeforeCaseDefaultColon |  | yes |
| [`non-case-label-in-switch`](#non-case-label-in-switch) | PMD NonCaseLabelInSwitch |  |  |
| [`non-empty-atclause-description`](#non-empty-atclause-description) | Checkstyle NonEmptyAtclauseDescription |  |  |
| [`non-exhaustive-switch`](#non-exhaustive-switch) | PMD NonExhaustiveSwitch |  |  |
| [`non-serializable-class`](#non-serializable-class) | PMD NonSerializableClass |  |  |
| [`non-static-initializer`](#non-static-initializer) | PMD NonStaticInitializer |  |  |
| [`non-thread-safe-singleton`](#non-thread-safe-singleton) | PMD NonThreadSafeSingleton |  |  |
| [`npath-complexity`](#npath-complexity) | Checkstyle NPathComplexity |  |  |
| [`npath-complexity-pmd`](#npath-complexity-pmd) | PMD NPathComplexity |  |  |
| [`null-assignment`](#null-assignment) | PMD NullAssignment |  |  |
| [`numerical-prefixes-infixes-suffixes-character-case`](#numerical-prefixes-infixes-suffixes-character-case) | Checkstyle NumericalPrefixesInfixesSuffixesCharacterCase |  | yes |
| [`one-declaration-per-line`](#one-declaration-per-line) | PMD OneDeclarationPerLine |  |  |
| [`one-statement-per-line`](#one-statement-per-line) | Checkstyle OneStatementPerLine | yes |  |
| [`one-top-level-class`](#one-top-level-class) | Checkstyle OneTopLevelClass | yes |  |
| [`only-one-return`](#only-one-return) | PMD OnlyOneReturn |  |  |
| [`openjdk-annotation-location`](#openjdk-annotation-location) | Checkstyle OpenjdkAnnotationLocation |  |  |
| [`openjdk-method-parameter-alignment`](#openjdk-method-parameter-alignment) | Checkstyle OpenjdkMethodParameterAlignment |  |  |
| [`openjdk-method-throws-alignment`](#openjdk-method-throws-alignment) | Checkstyle OpenjdkMethodThrowsAlignment |  |  |
| [`operator-wrap`](#operator-wrap) | Checkstyle OperatorWrap |  | yes |
| [`optimizable-to-array-call`](#optimizable-to-array-call) | PMD OptimizableToArrayCall |  |  |
| [`outer-type-filename`](#outer-type-filename) | Checkstyle OuterTypeFilename | yes |  |
| [`outer-type-number`](#outer-type-number) | Checkstyle OuterTypeNumber |  |  |
| [`overload-methods-declaration-order`](#overload-methods-declaration-order) | Checkstyle OverloadMethodsDeclarationOrder |  |  |
| [`override-both-equals-and-hash-code-on-comparable`](#override-both-equals-and-hash-code-on-comparable) | PMD OverrideBothEqualsAndHashCodeOnComparable |  |  |
| [`override-both-equals-and-hashcode`](#override-both-equals-and-hashcode) | PMD OverrideBothEqualsAndHashcode |  |  |
| [`overriding-thread-run`](#overriding-thread-run) | PMD OverridingThreadRun |  |  |
| [`package-annotation`](#package-annotation) | Checkstyle PackageAnnotation |  |  |
| [`package-case`](#package-case) | PMD PackageCase |  |  |
| [`package-declaration`](#package-declaration) | Checkstyle PackageDeclaration |  |  |
| [`package-name`](#package-name) | Checkstyle PackageName | yes |  |
| [`parameter-assignment`](#parameter-assignment) | Checkstyle ParameterAssignment |  |  |
| [`parameter-name`](#parameter-name) | Checkstyle ParameterName | yes |  |
| [`parameter-number`](#parameter-number) | Checkstyle ParameterNumber |  |  |
| [`paren-pad`](#paren-pad) | Checkstyle ParenPad |  | yes |
| [`pattern-variable-assignment`](#pattern-variable-assignment) | Checkstyle PatternVariableAssignment |  |  |
| [`pattern-variable-name`](#pattern-variable-name) | Checkstyle PatternVariableName | yes |  |
| [`prefer-code-or-snippet-javadoc-inline-tag`](#prefer-code-or-snippet-javadoc-inline-tag) | Checkstyle PreferCodeOrSnippetJavadocInlineTag |  | yes |
| [`prefer-literal-javadoc-inline-tag`](#prefer-literal-javadoc-inline-tag) | Checkstyle PreferLiteralJavadocInlineTag |  |  |
| [`premature-declaration`](#premature-declaration) | PMD PrematureDeclaration |  |  |
| [`preserve-stack-trace`](#preserve-stack-trace) | PMD PreserveStackTrace |  |  |
| [`primitive-wrapper-instantiation`](#primitive-wrapper-instantiation) | PMD PrimitiveWrapperInstantiation |  |  |
| [`proper-clone-implementation`](#proper-clone-implementation) | PMD ProperCloneImplementation |  |  |
| [`proper-logger`](#proper-logger) | PMD ProperLogger |  |  |
| [`protected-member-in-final-class`](#protected-member-in-final-class) | PMD ProtectedMemberInFinalClass |  |  |
| [`public-member-in-non-public-type`](#public-member-in-non-public-type) | PMD PublicMemberInNonPublicType |  |  |
| [`record-component-name`](#record-component-name) | Checkstyle RecordComponentName | yes |  |
| [`record-component-number`](#record-component-number) | Checkstyle RecordComponentNumber |  |  |
| [`record-type-parameter-name`](#record-type-parameter-name) | Checkstyle RecordTypeParameterName |  |  |
| [`redundant-field-initializer`](#redundant-field-initializer) | PMD RedundantFieldInitializer |  | yes |
| [`redundant-import`](#redundant-import) | Checkstyle RedundantImport | yes | yes |
| [`redundant-modifier`](#redundant-modifier) | Checkstyle RedundantModifier | yes | yes |
| [`redundant-modifier-compact-source`](#redundant-modifier-compact-source) | Checkstyle RedundantModifierCompactSource |  | yes |
| [`redundant-this`](#redundant-this) | Checkstyle RedundantThis |  | yes |
| [`regexp`](#regexp) | Checkstyle Regexp |  |  |
| [`regexp-header`](#regexp-header) | Checkstyle RegexpHeader | yes |  |
| [`regexp-multiline`](#regexp-multiline) | Checkstyle RegexpMultiline | yes |  |
| [`regexp-on-filename`](#regexp-on-filename) | Checkstyle RegexpOnFilename |  |  |
| [`regexp-singleline`](#regexp-singleline) | Checkstyle RegexpSingleline | yes |  |
| [`regexp-singleline-java`](#regexp-singleline-java) | Checkstyle RegexpSinglelineJava | yes |  |
| [`reliance-on-default-charset`](#reliance-on-default-charset) | PMD RelianceOnDefaultCharset |  |  |
| [`remote-interface-naming-convention`](#remote-interface-naming-convention) | PMD RemoteInterfaceNamingConvention |  |  |
| [`remote-session-interface-naming-convention`](#remote-session-interface-naming-convention) | PMD RemoteSessionInterfaceNamingConvention |  |  |
| [`replace-enumeration-with-iterator`](#replace-enumeration-with-iterator) | PMD ReplaceEnumerationWithIterator |  |  |
| [`replace-hashtable-with-map`](#replace-hashtable-with-map) | PMD ReplaceHashtableWithMap |  |  |
| [`replace-java-util-calendar`](#replace-java-util-calendar) | PMD ReplaceJavaUtilCalendar |  |  |
| [`replace-java-util-date`](#replace-java-util-date) | PMD ReplaceJavaUtilDate |  |  |
| [`replace-java-util-vector`](#replace-java-util-vector) | PMD ReplaceJavaUtilVector |  |  |
| [`require-empty-line-before-block-tag-group`](#require-empty-line-before-block-tag-group) | Checkstyle RequireEmptyLineBeforeBlockTagGroup |  | yes |
| [`require-this`](#require-this) | Checkstyle RequireThis |  | yes |
| [`return-count`](#return-count) | Checkstyle ReturnCount |  |  |
| [`return-empty-collection-rather-than-null`](#return-empty-collection-rather-than-null) | PMD ReturnEmptyCollectionRatherThanNull |  |  |
| [`return-from-finally-block`](#return-from-finally-block) | PMD ReturnFromFinallyBlock |  |  |
| [`right-curly`](#right-curly) | Checkstyle RightCurly |  | yes |
| [`sealed-should-have-permits-list`](#sealed-should-have-permits-list) | Checkstyle SealedShouldHavePermitsList |  |  |
| [`separator-wrap`](#separator-wrap) | Checkstyle SeparatorWrap |  | yes |
| [`short-class-name`](#short-class-name) | PMD ShortClassName |  |  |
| [`short-method-name`](#short-method-name) | PMD ShortMethodName |  |  |
| [`short-variable`](#short-variable) | PMD ShortVariable |  |  |
| [`signature-declare-throws-exception`](#signature-declare-throws-exception) | PMD SignatureDeclareThrowsException |  |  |
| [`simple-date-format-needs-locale`](#simple-date-format-needs-locale) | PMD SimpleDateFormatNeedsLocale |  |  |
| [`simplifiable-test-assertion`](#simplifiable-test-assertion) | PMD SimplifiableTestAssertion |  |  |
| [`simplified-ternary`](#simplified-ternary) | PMD SimplifiedTernary |  |  |
| [`simplify-boolean-expression`](#simplify-boolean-expression) | Checkstyle SimplifyBooleanExpression | yes |  |
| [`simplify-boolean-expressions`](#simplify-boolean-expressions) | PMD SimplifyBooleanExpressions |  |  |
| [`simplify-boolean-return`](#simplify-boolean-return) | Checkstyle SimplifyBooleanReturn | yes |  |
| [`simplify-boolean-returns`](#simplify-boolean-returns) | PMD SimplifyBooleanReturns |  |  |
| [`simplify-conditional`](#simplify-conditional) | PMD SimplifyConditional |  |  |
| [`single-line-javadoc`](#single-line-javadoc) | Checkstyle SingleLineJavadoc |  |  |
| [`single-method-singleton`](#single-method-singleton) | PMD SingleMethodSingleton |  |  |
| [`single-space-separator`](#single-space-separator) | Checkstyle SingleSpaceSeparator |  | yes |
| [`singleton-class-returning-new-instance`](#singleton-class-returning-new-instance) | PMD SingletonClassReturningNewInstance |  |  |
| [`singular-field`](#singular-field) | PMD SingularField |  |  |
| [`static-ejb-field-should-be-final`](#static-ejb-field-should-be-final) | PMD StaticEJBFieldShouldBeFinal |  |  |
| [`static-variable-name`](#static-variable-name) | Checkstyle StaticVariableName | yes |  |
| [`string-buffer-instantiation-with-char`](#string-buffer-instantiation-with-char) | PMD StringBufferInstantiationWithChar |  |  |
| [`string-instantiation`](#string-instantiation) | PMD StringInstantiation |  |  |
| [`string-literal-equality`](#string-literal-equality) | Checkstyle StringLiteralEquality | yes |  |
| [`string-to-string`](#string-to-string) | PMD StringToString |  |  |
| [`summary-javadoc`](#summary-javadoc) | Checkstyle SummaryJavadoc |  |  |
| [`super-clone`](#super-clone) | Checkstyle SuperClone | yes |  |
| [`super-finalize`](#super-finalize) | Checkstyle SuperFinalize | yes |  |
| [`suppress-warnings`](#suppress-warnings) | Checkstyle SuppressWarnings |  |  |
| [`suspicious-equals-method-name`](#suspicious-equals-method-name) | PMD SuspiciousEqualsMethodName |  |  |
| [`suspicious-hashcode-method-name`](#suspicious-hashcode-method-name) | PMD SuspiciousHashcodeMethodName |  |  |
| [`suspicious-octal-escape`](#suspicious-octal-escape) | PMD SuspiciousOctalEscape |  |  |
| [`switch-density`](#switch-density) | PMD SwitchDensity |  |  |
| [`system-println`](#system-println) | PMD SystemPrintln |  |  |
| [`test-class-without-test-cases`](#test-class-without-test-cases) | PMD TestClassWithoutTestCases |  |  |
| [`text-block-google-style-formatting`](#text-block-google-style-formatting) | Checkstyle TextBlockGoogleStyleFormatting |  | yes |
| [`throws-count`](#throws-count) | Checkstyle ThrowsCount |  |  |
| [`todo-comment`](#todo-comment) | Checkstyle TodoComment |  |  |
| [`too-few-branches-for-switch`](#too-few-branches-for-switch) | PMD TooFewBranchesForSwitch |  |  |
| [`too-many-fields`](#too-many-fields) | PMD TooManyFields |  |  |
| [`too-many-methods`](#too-many-methods) | PMD TooManyMethods |  |  |
| [`too-many-static-imports`](#too-many-static-imports) | PMD TooManyStaticImports |  |  |
| [`trailing-comment`](#trailing-comment) | Checkstyle TrailingComment |  |  |
| [`type-body-padding`](#type-body-padding) | Checkstyle TypeBodyPadding |  | yes |
| [`type-name`](#type-name) | Checkstyle TypeName | yes |  |
| [`type-name-mismatch`](#type-name-mismatch) | PMD TypeNameMismatch |  |  |
| [`type-parameter-naming-conventions`](#type-parameter-naming-conventions) | PMD TypeParameterNamingConventions |  |  |
| [`typecast-paren-pad`](#typecast-paren-pad) | Checkstyle TypecastParenPad |  | yes |
| [`uncommented-empty-constructor`](#uncommented-empty-constructor) | PMD UncommentedEmptyConstructor |  |  |
| [`uncommented-empty-method-body`](#uncommented-empty-method-body) | PMD UncommentedEmptyMethodBody |  |  |
| [`uncommented-main`](#uncommented-main) | Checkstyle UncommentedMain |  |  |
| [`unconditional-if-statement`](#unconditional-if-statement) | PMD UnconditionalIfStatement |  |  |
| [`unit-test-assertions-should-include-message`](#unit-test-assertions-should-include-message) | PMD UnitTestAssertionsShouldIncludeMessage |  |  |
| [`unit-test-contains-too-many-asserts`](#unit-test-contains-too-many-asserts) | PMD UnitTestContainsTooManyAsserts |  |  |
| [`unit-test-should-include-assert`](#unit-test-should-include-assert) | PMD UnitTestShouldIncludeAssert |  |  |
| [`unit-test-should-use-after-annotation`](#unit-test-should-use-after-annotation) | PMD UnitTestShouldUseAfterAnnotation |  |  |
| [`unit-test-should-use-before-annotation`](#unit-test-should-use-before-annotation) | PMD UnitTestShouldUseBeforeAnnotation |  |  |
| [`unit-test-should-use-test-annotation`](#unit-test-should-use-test-annotation) | PMD UnitTestShouldUseTestAnnotation |  |  |
| [`unnecessary-annotation-value-element`](#unnecessary-annotation-value-element) | PMD UnnecessaryAnnotationValueElement |  |  |
| [`unnecessary-block`](#unnecessary-block) | PMD UnnecessaryBlock |  |  |
| [`unnecessary-boolean-assertion`](#unnecessary-boolean-assertion) | PMD UnnecessaryBooleanAssertion |  |  |
| [`unnecessary-boxing`](#unnecessary-boxing) | PMD UnnecessaryBoxing |  | yes |
| [`unnecessary-case-change`](#unnecessary-case-change) | PMD UnnecessaryCaseChange |  |  |
| [`unnecessary-cast`](#unnecessary-cast) | PMD UnnecessaryCast |  | yes |
| [`unnecessary-constructor`](#unnecessary-constructor) | PMD UnnecessaryConstructor |  |  |
| [`unnecessary-conversion-temporary`](#unnecessary-conversion-temporary) | PMD UnnecessaryConversionTemporary |  |  |
| [`unnecessary-fully-qualified-name`](#unnecessary-fully-qualified-name) | PMD UnnecessaryFullyQualifiedName |  |  |
| [`unnecessary-fully-qualified-type`](#unnecessary-fully-qualified-type) | Checkstyle UnnecessaryFullyQualifiedType |  |  |
| [`unnecessary-import`](#unnecessary-import) | PMD UnnecessaryImport |  | yes |
| [`unnecessary-interface-declaration`](#unnecessary-interface-declaration) | PMD UnnecessaryInterfaceDeclaration |  |  |
| [`unnecessary-modifier`](#unnecessary-modifier) | PMD UnnecessaryModifier |  |  |
| [`unnecessary-null-check-with-instance-of`](#unnecessary-null-check-with-instance-of) | Checkstyle UnnecessaryNullCheckWithInstanceOf |  | yes |
| [`unnecessary-parentheses`](#unnecessary-parentheses) | Checkstyle UnnecessaryParentheses |  | yes |
| [`unnecessary-permits-clause`](#unnecessary-permits-clause) | Checkstyle UnnecessaryPermitsClause |  | yes |
| [`unnecessary-return`](#unnecessary-return) | PMD UnnecessaryReturn |  |  |
| [`unnecessary-semicolon`](#unnecessary-semicolon) | PMD UnnecessarySemicolon |  |  |
| [`unnecessary-semicolon-after-outer-type-declaration`](#unnecessary-semicolon-after-outer-type-declaration) | Checkstyle UnnecessarySemicolonAfterOuterTypeDeclaration |  |  |
| [`unnecessary-semicolon-after-type-member-declaration`](#unnecessary-semicolon-after-type-member-declaration) | Checkstyle UnnecessarySemicolonAfterTypeMemberDeclaration |  |  |
| [`unnecessary-semicolon-in-enumeration`](#unnecessary-semicolon-in-enumeration) | Checkstyle UnnecessarySemicolonInEnumeration |  |  |
| [`unnecessary-semicolon-in-try-with-resources`](#unnecessary-semicolon-in-try-with-resources) | Checkstyle UnnecessarySemicolonInTryWithResources |  |  |
| [`unnecessary-type-arguments-with-record-pattern`](#unnecessary-type-arguments-with-record-pattern) | Checkstyle UnnecessaryTypeArgumentsWithRecordPattern |  |  |
| [`unnecessary-varargs-array-creation`](#unnecessary-varargs-array-creation) | PMD UnnecessaryVarargsArrayCreation |  | yes |
| [`unsynchronized-static-formatter`](#unsynchronized-static-formatter) | PMD UnsynchronizedStaticFormatter |  |  |
| [`unused-assignment`](#unused-assignment) | PMD UnusedAssignment |  |  |
| [`unused-catch-parameter-should-be-unnamed`](#unused-catch-parameter-should-be-unnamed) | Checkstyle UnusedCatchParameterShouldBeUnnamed |  |  |
| [`unused-formal-parameter`](#unused-formal-parameter) | PMD UnusedFormalParameter |  |  |
| [`unused-imports`](#unused-imports) | Checkstyle UnusedImports | yes | yes |
| [`unused-label`](#unused-label) | PMD UnusedLabel |  | yes |
| [`unused-lambda-parameter-should-be-unnamed`](#unused-lambda-parameter-should-be-unnamed) | Checkstyle UnusedLambdaParameterShouldBeUnnamed |  |  |
| [`unused-local-variable`](#unused-local-variable) | Checkstyle UnusedLocalVariable, once configured, PMD UnusedLocalVariable |  |  |
| [`unused-null-check-in-equals`](#unused-null-check-in-equals) | PMD UnusedNullCheckInEquals |  |  |
| [`unused-private-field`](#unused-private-field) | PMD UnusedPrivateField |  |  |
| [`unused-private-field-checkstyle`](#unused-private-field-checkstyle) | Checkstyle UnusedPrivateField |  |  |
| [`unused-private-method`](#unused-private-method) | PMD UnusedPrivateMethod |  |  |
| [`unused-return-value`](#unused-return-value) | PMD UnusedReturnValue |  |  |
| [`unused-try-resource-should-be-unnamed`](#unused-try-resource-should-be-unnamed) | Checkstyle UnusedTryResourceShouldBeUnnamed |  |  |
| [`upper-ell`](#upper-ell) | Checkstyle UpperEll, PMD LongLiteralEndingWithLowercaseL | yes | yes |
| [`use-arrays-as-list`](#use-arrays-as-list) | PMD UseArraysAsList |  |  |
| [`use-collection-is-empty`](#use-collection-is-empty) | PMD UseCollectionIsEmpty |  | yes |
| [`use-concurrent-hash-map`](#use-concurrent-hash-map) | PMD UseConcurrentHashMap |  |  |
| [`use-correct-exception-logging`](#use-correct-exception-logging) | PMD UseCorrectExceptionLogging |  |  |
| [`use-diamond-operator`](#use-diamond-operator) | PMD UseDiamondOperator |  | yes |
| [`use-enhanced-switch`](#use-enhanced-switch) | Checkstyle UseEnhancedSwitch |  |  |
| [`use-enum-collections`](#use-enum-collections) | PMD UseEnumCollections |  |  |
| [`use-equals-to-compare-strings`](#use-equals-to-compare-strings) | PMD UseEqualsToCompareStrings |  |  |
| [`use-explicit-types`](#use-explicit-types) | PMD UseExplicitTypes |  |  |
| [`use-index-of-char`](#use-index-of-char) | PMD UseIndexOfChar |  |  |
| [`use-io-streams-with-apache-commons-file-item`](#use-io-streams-with-apache-commons-file-item) | PMD UseIOStreamsWithApacheCommonsFileItem |  |  |
| [`use-locale-with-case-conversions`](#use-locale-with-case-conversions) | PMD UseLocaleWithCaseConversions |  |  |
| [`use-notify-all-instead-of-notify`](#use-notify-all-instead-of-notify) | PMD UseNotifyAllInsteadOfNotify |  |  |
| [`use-proper-class-loader`](#use-proper-class-loader) | PMD UseProperClassLoader |  |  |
| [`use-short-array-initializer`](#use-short-array-initializer) | PMD UseShortArrayInitializer |  |  |
| [`use-standard-charsets`](#use-standard-charsets) | PMD UseStandardCharsets |  |  |
| [`use-string-buffer-for-string-appends`](#use-string-buffer-for-string-appends) | PMD UseStringBufferForStringAppends |  |  |
| [`use-string-buffer-length`](#use-string-buffer-length) | PMD UseStringBufferLength |  |  |
| [`use-try-with-resources`](#use-try-with-resources) | PMD UseTryWithResources |  |  |
| [`use-underscores-in-numeric-literals`](#use-underscores-in-numeric-literals) | PMD UseUnderscoresInNumericLiterals |  |  |
| [`use-varargs`](#use-varargs) | PMD UseVarargs |  |  |
| [`useless-overriding-method`](#useless-overriding-method) | PMD UselessOverridingMethod |  |  |
| [`useless-parentheses`](#useless-parentheses) | PMD UselessParentheses |  |  |
| [`useless-qualified-this`](#useless-qualified-this) | PMD UselessQualifiedThis |  |  |
| [`useless-string-value-of`](#useless-string-value-of) | PMD UselessStringValueOf |  |  |
| [`variable-can-be-inlined`](#variable-can-be-inlined) | PMD VariableCanBeInlined |  |  |
| [`variable-declaration-usage-distance`](#variable-declaration-usage-distance) | Checkstyle VariableDeclarationUsageDistance |  |  |
| [`variable-declaration-usage-distance-pmd`](#variable-declaration-usage-distance-pmd) | PMD VariableDeclarationUsageDistance |  |  |
| [`visibility-modifier`](#visibility-modifier) | Checkstyle VisibilityModifier |  |  |
| [`when-should-be-used`](#when-should-be-used) | Checkstyle WhenShouldBeUsed |  |  |
| [`while-loop-with-literal-boolean`](#while-loop-with-literal-boolean) | PMD WhileLoopWithLiteralBoolean |  |  |
| [`whitespace-after`](#whitespace-after) | Checkstyle WhitespaceAfter |  | yes |
| [`whitespace-around`](#whitespace-around) | Checkstyle WhitespaceAround |  | yes |
| [`whitespace-before-empty-body`](#whitespace-before-empty-body) | Checkstyle WhitespaceBeforeEmptyBody |  | yes |
| [`write-tag`](#write-tag) | Checkstyle WriteTag |  |  |
| [`wrong-test-annotation`](#wrong-test-annotation) | PMD WrongTestAnnotation |  |  |

### abbreviation-as-word-in-name

Names should not contain long runs of capital letters.

| Option | Default | |
|---|---|---|
| `tokens` | `["class", "interface", "enum", "annotation", "annotation-field", "parameter", "variable", "method", "pattern-variable", "record", "record-component"]` | the kinds of declaration that are checked; `enum-constant` is one more |
| `allowed-abbreviation-length` | `3` | how many capitals may follow one another, not counting the one that starts the next word |
| `allowed-abbreviations` | `[]` | abbreviations that may be written in capitals whatever their length |
| `ignore-final` | `true` | do not check final variables that are not static |
| `ignore-static` | `true` | do not check static variables that are not final |
| `ignore-static-final` | `true` | do not check constants |
| `ignore-overridden-methods` | `true` | do not check methods annotated `@Override` |

### abstract-class-name

Abstract classes, and only they, should be named as such.

| Option | Default | |
|---|---|---|
| `format` | `"^Abstract.+$"` | the names of abstract classes |
| `ignore-modifier` | `false` | whether a class with such a name need not be abstract |
| `ignore-name` | `false` | whether an abstract class may have another name |

### abstract-class-without-abstract-method

An abstract class should have an abstract method.

### abstract-class-without-any-method

An abstract class should have methods.

### accessor-class-generation

A constructor that another class of the file calls should not be private (Java 10 and older).

### accessor-method-generation

A member that another class of the file uses should not be private (Java 10 and older).

### add-empty-string

Values should not be turned into strings by adding `""`.

### annotated-declaration-visibility

What is annotated with `@VisibleForTesting` should not be public.

| Option | Default | |
|---|---|---|
| `annotations` | `["com.google.common.annotations.VisibleForTesting"]` | the annotations, written in full |
| `tokens` | `["class", "interface", "enum", "record", "method", "constructor", "variable", "annotation"]` | the kinds of declarations to check, where `variable` is a field |
| `visibility` | `["protected", "package"]` | what they may be: `public`, `protected`, `package` or `private` |

### annotation-location

An annotation should be on a line of its own, above what it annotates.

| Option | Default | |
|---|---|---|
| `allow-sameline-multiple-annotations` | `false` | accept any annotations on the line of what they annotate |
| `allow-sameline-parameterized-annotation` | `false` | accept one annotation with arguments on the line of what it annotates |
| `allow-sameline-single-parameterless-annotation` | `true` | accept one annotation without arguments on the line of what it annotates |
| `tokens` | `["class-def", "interface-def", "package-def", "enum-constant-def", "enum-def", "method-def", "ctor-def", "variable-def", "record-def", "compact-ctor-def"]` | the declarations to check, by Checkstyle's names in lower case; `annotation-def` and `annotation-field-def` can be added |

### annotation-on-same-line

An annotation should be on the same line as what it annotates.

| Option | Default | |
|---|---|---|
| `tokens` | `["class", "interface", "enum", "method", "constructor", "variable", "record", "compact-constructor"]` | the kinds of declarations to check; `annotation`, `annotation-field` and `parameter` can be added, and for types that are annotated `cast`, `implements`, `new`, `qualified-name`, `throws` and `type-argument` |

### annotation-use-style

Annotations should be written in one style.

| Option | Default | |
|---|---|---|
| `element-style` | `"compact-no-array"` | how a lone value is written: `compact-no-array`, `compact`, `expanded` or `ignore` |
| `closing-parens` | `"never"` | whether an annotation without values has parentheses: `never`, `always` or `ignore` |
| `trailing-array-comma` | `"never"` | whether an array in an annotation ends with a comma: `never`, `always` or `ignore` |

### anon-inner-length

Anonymous classes should not be too long.

| Option | Default | |
|---|---|---|
| `max` | `20` | the most lines the body of an anonymous class may span, from brace to brace |

### append-character-with-char

A single character should be appended to a string builder as a `char`.

### array-bracket-no-whitespace

Square brackets should have no whitespace inside or before them, and some after.

### array-is-stored-directly

An array parameter should be copied before it is stored in a field.

### array-trailing-comma

Multi-line array initializers should end with a comma.

| Option | Default | |
|---|---|---|
| `always-demand-trailing-comma` | `false` | whether every array initializer needs the comma, however it is laid out |

### array-type-style

Array brackets should be on the type, not the variable name.

| Option | Default | |
|---|---|---|
| `java-style` | `true` | whether the brackets belong on the type (`int[] a`); when false, on the name (`int a[]`) |

### assert-equals-argument-order

`assertEquals` should get the expected value as such, not as the actual one.

### assert-statement-in-test

A test should use the assertions of its framework rather than `assert`.

### assignment-in-operand

Assignments and increments should not be part of a larger expression.

| Option | Default | |
|---|---|---|
| `allow-if` | `false` | allow them in the condition of an `if` |
| `allow-for` | `false` | allow them in the condition of a `for` |
| `allow-while` | `false` | allow them in the condition of a `while` |
| `allow-do-while` | `false` | allow them in the condition of a `do`…`while` |
| `allow-switch` | `false` | allow them in what a `switch` switches on |
| `allow-increment-decrement` | `false` | allow `++` and `--` anywhere |

### assignment-to-non-final-static

Constructors should not assign to static fields.

### at-least-one-constructor

A class should declare a constructor.

| Option | Default | |
|---|---|---|
| `ignored-annotations` | `["lombok.Data", "lombok.Value", "lombok.Builder", "lombok.NoArgsConstructor", "lombok.RequiredArgsConstructor", "lombok.AllArgsConstructor"]` | annotations of a class that give it constructors |

### atclause-order

Javadoc block tags should appear in a fixed order.

| Option | Default | |
|---|---|---|
| `tag-order` | `["@author", "@version", "@param", "@return", "@throws", "@exception", "@see", "@since", "@serial", "@serialField", "@serialData", "@deprecated"]` | the tags, in the order they should appear |
| `target` | `["class", "interface", "enum", "record", "method", "constructor", "field"]` | the declarations whose comments are checked: `class`, `interface`, `enum`, `record`, `annotation`, `method`, `constructor`, `field`, `enum-constant`, `annotation-element` or `package` |

### avoid-accessibility-alteration

Do not change the accessibility of members with `setAccessible`.

### avoid-array-loops

Arrays should be copied with `System.arraycopy` or `Arrays.copyOf`, not in a loop.

### avoid-branching-statement-as-last-in-loop

A loop body should not end in `break`, `continue` or `return`.

| Option | Default | |
|---|---|---|
| `check-break-loop-types` | `["for", "do", "while"]` | the loops in which a last `break` is reported: `for`, `do`, `while` |
| `check-continue-loop-types` | `["for", "do", "while"]` | the loops in which a last `continue` is reported: `for`, `do`, `while` |
| `check-return-loop-types` | `["for", "do", "while"]` | the loops in which a last `return` is reported: `for`, `do`, `while` |

### avoid-calendar-date-creation

A `Calendar` should not be made only to ask for the current time.

### avoid-calling-finalize

`finalize()` should not be called.

### avoid-catching-generic-exception

`catch` clauses should not catch exceptions as general as `Exception`.

| Option | Default | |
|---|---|---|
| `types-that-should-not-be-caught` | `["java.lang.NullPointerException", "java.lang.Exception", "java.lang.RuntimeException", "java.lang.Throwable", "java.lang.Error"]` | the exception classes that a `catch` should not name |

### avoid-decimal-literals-in-big-decimal-constructor

`BigDecimal` should be made from a string, not from a floating-point literal.

### avoid-deeply-nested-if-stmts

`if` statements should not be nested too deep.

| Option | Default | |
|---|---|---|
| `problem-depth` | `3` | the depth of nesting at which an `if` is reported; the ones nested deeper in it are not |

### avoid-dollar-signs

Names should not contain `$`.

### avoid-double-brace-initialization

Anonymous classes should not be used only for their initializer.

### avoid-duplicate-literals

A string literal should not be repeated many times in a file.

| Option | Default | |
|---|---|---|
| `max-duplicate-literals` | `4` | how many times a literal must appear to be reported |
| `minimum-length` | `3` | the shortest string to look at |
| `skip-annotations` | `false` | leave literals in annotations alone |
| `exception-list` | `[]` | strings that may be repeated |

### avoid-escaped-unicode-characters

String and character literals should not use Unicode escapes.

| Option | Default | |
|---|---|---|
| `allow-escapes-for-control-characters` | `false` | whether a literal may escape control characters |
| `allow-by-tail-comment` | `false` | whether a literal may use escapes when a comment ends its line, to say what they are |
| `allow-if-all-characters-escaped` | `false` | whether a literal may use escapes when it is made of nothing else |
| `allow-non-printable-escapes` | `false` | whether a literal may escape characters that do not print, such as spaces of other widths |

### avoid-field-name-matching-method-name

A field should not have the name of a method of its class.

### avoid-field-name-matching-type-name

A field should not have the name of its class.

### avoid-file-stream

Use `Files.newInputStream` and its kin, not the `java.io` file streams.

### avoid-inline-conditionals

Conditional expressions (`a ? b : c`) should not be used.

### avoid-instanceof-checks-in-catch-clause

Caught exceptions should be told apart by `catch` clauses, not `instanceof`.

### avoid-instantiating-objects-in-loops

Objects should not be created on every turn of a loop.

### avoid-literals-in-if-condition

`if` conditions should compare with named constants, not literals.

| Option | Default | |
|---|---|---|
| `ignore-magic-numbers` | `["-1", "0"]` | the numbers that may be written into a condition, as they are written |
| `ignore-expressions` | `true` | look only at literals that are an operand of the condition itself, not at ones deeper in it |

### avoid-message-digest-field

`MessageDigest` should not be a field.

### avoid-module-import

Imports should name types or packages, not a module.

| Option | Default | |
|---|---|---|
| `excludes` | `[]` | modules that may be imported |
| `max-allowed-module-imports` | `0` | how many module imports a file may have before they are reported |

### avoid-multiple-unary-operators

Unary operators should not be applied one on top of another.

### avoid-nested-blocks

Blocks should not be nested directly inside other blocks.

| Option | Default | |
|---|---|---|
| `allow-in-switch-case` | `false` | allow a block that is all there is to a `case` |

### avoid-no-argument-super-constructor-call

Constructors should not call `super()` without arguments.

### avoid-print-stack-trace

Exceptions should be logged, not printed with `printStackTrace()`.

### avoid-reassigning-catch-variables

Caught exceptions should not be assigned to.

### avoid-reassigning-loop-variables

Loop variables should not be assigned to in the loop body.

| Option | Default | |
|---|---|---|
| `foreach-reassign` | `"deny"` | what a for-each loop may do to its variable: `deny` any assignment, `allow` all, or `firstOnly` to allow one as the first statement of the body |
| `for-reassign` | `"deny"` | what a `for` loop may do to its variable outside its update: `deny` any assignment, `allow` all, or `skip` to allow `++`, `--`, `+=` and `-=` under a condition |

### avoid-reassigning-parameters

Parameters of methods and constructors should not be assigned to.

### avoid-rethrowing-exception

A `catch` should do more than rethrow what it caught.

### avoid-star-import

Imports should name a single type or member, not `*`.

| Option | Default | |
|---|---|---|
| `allow-static-imports-from` | `[]` | packages and classes whose static members may be imported with `*`, nested ones included |
| `allow-class-imports` | `false` | whether types may be imported with `*` |
| `allow-static-member-imports` | `false` | whether static members may be imported with `*` |
| `excludes` | `[]` | packages whose types, and classes whose static members, may be imported with `*`: these and no others, not their subpackages or nested classes |
| `max-allowed-star-imports` | `0` | how many imports with `*` a file may have before they are reported |
| `allow-type-imports-from` | `[]` | packages whose types may be imported with `*`, subpackages included |

### avoid-static-import

Static imports should be avoided.

| Option | Default | |
|---|---|---|
| `excludes` | `[]` | members that may be imported statically: `a.B.member`, or `a.B.*` for all of a class |

### avoid-string-buffer-field

`StringBuffer` and `StringBuilder` should not be fields.

### avoid-synchronized-at-method-level

Methods should lock the code that needs it, not be `synchronized`.

### avoid-synchronized-statement

`synchronized` blocks should be locks from `java.util.concurrent`.

### avoid-thread-group

Avoid `java.lang.ThreadGroup`, which is not thread safe.

### avoid-throwing-new-instance-of-same-exception

A `catch` should not only wrap the exception in a new one of the same class.

### avoid-throwing-null-pointer-exception

`NullPointerException` should not be thrown by hand.

### avoid-throwing-raw-exception-types

`RuntimeException`, `Exception`, `Throwable` and `Error` should not be thrown as they are.

### avoid-unchecked-exceptions-in-signatures

Methods and constructors should not declare unchecked exceptions.

### avoid-using-hard-coded-ip

IP addresses should not be written into the code.

| Option | Default | |
|---|---|---|
| `check-address-types` | `["ipv4", "ipv6", "ipv4-mapped-ipv6"]` | the kinds of address to look for: `ipv4`, `ipv6`, `ipv4-mapped-ipv6` |

### avoid-using-native-code

Native libraries should not be loaded.

### avoid-using-octal-values

Integer literals should not start with `0`, which makes them octal.

| Option | Default | |
|---|---|---|
| `strict` | `false` | report `00` to `07` too, which mean the same in octal and decimal |

### avoid-using-volatile

Fields should not be `volatile`.

### big-integer-instantiation

Use the `ZERO`, `ONE` and `TEN` constants of `BigInteger` and `BigDecimal`.

### block-comment-end-position

The `*/` of a Javadoc comment should be on a line of its own.

| Option | Default | |
|---|---|---|
| `strategy` | `"alone_or_singleline"` | `alone_or_singleline`, or `alone` to have even `/** Text. */` on two lines |

### boolean-expression-complexity

Expressions should not have too many boolean operators.

| Option | Default | |
|---|---|---|
| `max` | `3` | the most boolean operators an expression may have |
| `tokens` | `["land", "band", "lor", "bor", "bxor"]` | the operators to count: `land` (`&&`), `band` (`&`), `lor` (`\|\|`), `bor` (`\|`), `bxor` (`^`) |

### boolean-get-method-name

A `get` method that returns a boolean should be named `is…`.

| Option | Default | |
|---|---|---|
| `check-parameterized-methods` | `false` | check methods that take parameters too |
| `include-wrapped-type` | `true` | check methods that return `Boolean` too |

### broken-null-check

A null check should not lead to a use of the value when it is null.

### call-super-first

A method that starts an Android component should call `super` first.

### call-super-in-constructor

A constructor of a subclass should call `super()` or `this()`.

### call-super-last

A method that ends an Android component should call `super` last.

### catch-parameter-name

`catch` parameters should be named `e`, `t`, `ex`, or a camel-case word of three letters or more.

| Option | Default | |
|---|---|---|
| `format` | `"^(e\|t\|ex\|[a-z][a-z][a-zA-Z]+\|_)$"` | what the name must match |

### check-result-set

The result of moving through a `ResultSet` should be checked.

### check-skip-result

The result of `InputStream.skip` should be checked.

### class-cast-exception-with-to-array

Casting the result of `toArray()` throws a `ClassCastException`.

### class-data-abstraction-coupling

Classes should not create objects of too many other classes.

| Option | Default | |
|---|---|---|
| `max` | `7` | the most classes a class may create objects of |
| `excluded-classes` | `["ArrayIndexOutOfBoundsException", "ArrayList", "Boolean", "Byte", "Character", "Class", "Collection", "Deprecated", "Deque", "Double", "DoubleStream", "EnumSet", "Exception", "Float", "FunctionalInterface", "HashMap", "HashSet", "IllegalArgumentException", "IllegalStateException", "IndexOutOfBoundsException", "IntStream", "Integer", "LinkedHashMap", "LinkedHashSet", "LinkedList", "List", "Long", "LongStream", "Map", "NullPointerException", "Object", "Optional", "OptionalDouble", "OptionalInt", "OptionalLong", "Override", "Queue", "RuntimeException", "SafeVarargs", "SecurityException", "Set", "Short", "SortedMap", "SortedSet", "Stream", "String", "StringBuffer", "StringBuilder", "SuppressWarnings", "Throwable", "TreeMap", "TreeSet", "UnsupportedOperationException", "Void", "boolean", "byte", "char", "double", "float", "int", "long", "short", "var", "void"]` | classes not counted, by the name they are written with |
| `excluded-packages` | `[]` | packages whose classes are not counted |
| `exclude-classes-regexps` | `["^$"]` | patterns for the names of classes not counted |

### class-fan-out-complexity

Classes should not depend on too many other classes.

| Option | Default | |
|---|---|---|
| `max` | `20` | the most classes a class may name |
| `excluded-classes` | `["ArrayIndexOutOfBoundsException", "ArrayList", "Boolean", "Byte", "Character", "Class", "Collection", "Deprecated", "Deque", "Double", "DoubleStream", "EnumSet", "Exception", "Float", "FunctionalInterface", "HashMap", "HashSet", "IllegalArgumentException", "IllegalStateException", "IndexOutOfBoundsException", "IntStream", "Integer", "LinkedHashMap", "LinkedHashSet", "LinkedList", "List", "Long", "LongStream", "Map", "NullPointerException", "Object", "Optional", "OptionalDouble", "OptionalInt", "OptionalLong", "Override", "Queue", "RuntimeException", "SafeVarargs", "SecurityException", "Set", "Short", "SortedMap", "SortedSet", "Stream", "String", "StringBuffer", "StringBuilder", "SuppressWarnings", "Throwable", "TreeMap", "TreeSet", "UnsupportedOperationException", "Void", "boolean", "byte", "char", "double", "float", "int", "long", "short", "var", "void"]` | classes not counted, by the name they are written with |
| `excluded-packages` | `[]` | packages whose classes are not counted |
| `exclude-classes-regexps` | `["^$"]` | patterns for the names of classes not counted |

### class-header-wrap-openjdk

The header of a type should only be wrapped if needed, before `extends` and `implements`.

### class-member-implied-modifier

Nested enums, interfaces and records should say `static`.

| Option | Default | |
|---|---|---|
| `violate-implied-static-on-nested-enum` | `true` | whether nested enums must say `static` |
| `violate-implied-static-on-nested-interface` | `true` | whether nested interfaces must say `static` |
| `violate-implied-static-on-nested-record` | `true` | whether nested records must say `static` |

### class-naming-conventions

Types should be named in Pascal case, and test classes as tests.

| Option | Default | |
|---|---|---|
| `class-pattern` | `"^[A-Z][a-zA-Z0-9]*$"` | what a concrete class's name must match |
| `abstract-class-pattern` | `"^[A-Z][a-zA-Z0-9]*$"` | what an abstract class's name must match |
| `interface-pattern` | `"^[A-Z][a-zA-Z0-9]*$"` | what an interface's name must match |
| `enum-pattern` | `"^[A-Z][a-zA-Z0-9]*$"` | what an enum's name must match |
| `annotation-pattern` | `"^[A-Z][a-zA-Z0-9]*$"` | what an annotation type's name must match |
| `utility-class-pattern` | `"^[A-Z][a-zA-Z0-9]*$"` | what the name of a class with only static members must match |
| `test-class-pattern` | `"^(Test\|IT).*$\|^[A-Z][a-zA-Z0-9]*(Test\|Tests\|TestCase\|IT\|ITCase)$"` | what a test class's name must match |

### class-type-parameter-name

Type parameters of classes should be a single capital letter.

| Option | Default | |
|---|---|---|
| `format` | `"^[A-Z]$"` | what the name must match |

### class-with-only-private-constructors-should-be-final

Classes with only private constructors should be declared `final`.

### clone-method-must-be-public

`clone()` should be public.

### clone-method-must-implement-cloneable

A class with `clone()` should implement `Cloneable`.

### clone-method-return-type-must-match-class-name

`clone()` should return the class it is declared in.

### close-resource

Resources should be closed in a `finally` block, or by a `try` with resources.

| Option | Default | |
|---|---|---|
| `types` | `["java.lang.AutoCloseable", "java.sql.Connection", "java.sql.Statement", "java.sql.ResultSet"]` | the classes whose objects have to be closed; their subclasses count too |
| `allowed-resource-types` | `["java.io.ByteArrayOutputStream", "java.io.ByteArrayInputStream", "java.io.StringWriter", "java.io.CharArrayWriter", "java.util.stream.Stream", "java.util.stream.IntStream", "java.util.stream.LongStream", "java.util.stream.DoubleStream"]` | the classes that need not be closed, nor what is made around one |
| `allowed-resource-method-patterns` | `["javax.servlet.ServletRequest#getReader()", "javax.servlet.ServletResponse#getWriter()", "javax.servlet.ServletResponse#getOutputStream()", "jakarta.servlet.ServletRequest#getReader()", "jakarta.servlet.ServletResponse#getWriter()", "jakarta.servlet.ServletResponse#getOutputStream()", "org.mockito.Mockito#mock(_*)"]` | methods whose results others close, as `package.Class#method(_*)`; `_` stands for any class |
| `close-targets` | `[]` | the names of methods that close what they are given |
| `close-as-default-target` | `true` | take every method called `close` to close what it is given |

### cognitive-complexity

Methods should not be too hard to understand.

| Option | Default | |
|---|---|---|
| `report-level` | `15` | the cognitive complexity at which a method is reported |

### collapsible-if-statements

An `if` that is all another `if` contains should be joined to it with `&&`.

### collection-type-mismatch

A collection should not be asked for something it cannot contain.

### comment-content

Comments should not have words in them that a project does not want.

| Option | Default | |
|---|---|---|
| `forbidden-regex` | `"idiot\|jerk"` | what no line of a comment should match |

### comment-default-access-modifier

Package-private members should say so in a comment.

| Option | Default | |
|---|---|---|
| `regex` | `'^/\*\s*(default\|package)\s*\*/$'` | what the comment must match |
| `check-top-level-types` | `false` | ask for the comment on top-level types too |
| `ignored-annotations` | `["com.google.common.annotations.VisibleForTesting", "android.support.annotation.VisibleForTesting", "co.elastic.clients.util.VisibleForTesting", "org.junit.jupiter.api.Test", "org.junit.jupiter.api.extension.RegisterExtension", "org.junit.jupiter.params.ParameterizedTest", "org.junit.jupiter.api.RepeatedTest", "org.junit.jupiter.api.TestFactory", "org.junit.jupiter.api.TestTemplate", "org.junit.jupiter.api.BeforeEach", "org.junit.jupiter.api.BeforeAll", "org.junit.jupiter.api.AfterEach", "org.junit.jupiter.api.AfterAll", "org.testng.annotations.Test", "org.testng.annotations.AfterClass", "org.testng.annotations.AfterGroups", "org.testng.annotations.AfterMethod", "org.testng.annotations.AfterSuite", "org.testng.annotations.AfterTest", "org.testng.annotations.BeforeClass", "org.testng.annotations.BeforeGroups", "org.testng.annotations.BeforeMethod", "org.testng.annotations.BeforeSuite", "org.testng.annotations.BeforeTest"]` | annotations of a member that explain why it is package-private |

### comment-required

Classes, fields and methods should have a Javadoc comment, or should not.

| Option | Default | |
|---|---|---|
| `class-comment-requirement` | `"required"` | for classes and interfaces: `required`, `ignored` or `unwanted` |
| `enum-comment-requirement` | `"required"` | for enums |
| `field-comment-requirement` | `"required"` | for fields |
| `public-method-comment-requirement` | `"required"` | for public methods and constructors |
| `protected-method-comment-requirement` | `"required"` | for protected methods and constructors |
| `accessor-comment-requirement` | `"ignored"` | for the getters and setters of fields |
| `method-with-override-comment-requirement` | `"ignored"` | for methods that override or implement another |
| `serial-version-uid-comment-required` | `"ignored"` | for `serialVersionUID` |
| `serial-persistent-fields-comment-required` | `"ignored"` | for `serialPersistentFields` |

### comment-size

Comments should not have too many lines or lines that are too long.

| Option | Default | |
|---|---|---|
| `max-lines` | `6` | the most lines a comment may have, from its first line of text to its last |
| `max-line-length` | `80` | the most characters a line of a comment may have, without the comment markers |

### comments-indentation

A comment on its own line should be indented like the code around it.

| Option | Default | |
|---|---|---|
| `tokens` | `["single-line-comment", "block-comment-begin"]` | the comments to check: `single-line-comment` and `block-comment-begin` |
| `tab-width` | `8` | how many columns a tab reaches to, when indentation is measured |

### compare-objects-with-equals

Objects should be compared with `equals`, not `==`.

| Option | Default | |
|---|---|---|
| `types-that-compare-by-reference` | `[]` | classes, by their full names, whose objects may be compared with `==`, and those of their subclasses |

### comparison-with-nan

Use `Double.isNaN` or `Float.isNaN`: nothing compares equal to `NaN`.

### confusing-argument-to-varargs-method

An array or `null` for a varargs method should be cast to say what is meant.

### confusing-ternary

A condition with an `else` should not be a negation.

| Option | Default | |
|---|---|---|
| `ignore-else-if` | `false` | allow a negated condition in a chain of `else if` |
| `null-check-branch` | `"any"` | which branch a null check should lead to: `any` allows `x == null` and `x != null`, `then` wants `x == null`, `else` wants `x != null` |

### consecutive-appends-should-reuse

Consecutive `append` calls on a string builder should be chained.

### consecutive-literal-appends

Literals appended to a string builder one after another should be one literal.

| Option | Default | |
|---|---|---|
| `threshold` | `1` | how many literals may be appended in a row |

### constant-name

Constants (`static final` fields) should be named in upper case with underscores.

| Option | Default | |
|---|---|---|
| `format` | `"^[A-Z][A-Z0-9]*(_[A-Z0-9]+)*$"` | what the name must match |
| `apply-to-public` | `true` | whether public ones are checked |
| `apply-to-protected` | `true` | whether protected ones are checked |
| `apply-to-package` | `true` | whether ones without an access modifier are checked |
| `apply-to-private` | `true` | whether private ones are checked |

### constants-in-interface

Interfaces should not hold constants.

| Option | Default | |
|---|---|---|
| `ignore-if-has-methods` | `true` | allow constants in an interface that also declares methods |

### constructor-calls-overridable-method

Constructors should not call methods that a subclass can override.

### constructors-declaration-grouping

Constructors should be declared next to each other.

| Option | Default | |
|---|---|---|
| `order-by-increasing-parameter-count` | `false` | whether each should also have at least as many parameters as the one before it |

### coupling-between-objects

A class should not use too many other types.

| Option | Default | |
|---|---|---|
| `threshold` | `20` | the most types that the fields, local variables, parameters and return types of a class may have, not counting primitive types and those of `java.lang` |

### covariant-equals

Classes that define `equals` for their own type should also override `equals(Object)`.

### custom-import-order

Imports should be in the groups the rules name, in that order.

| Option | Default | |
|---|---|---|
| `custom-import-order-rules` | `[]` | the groups in order: `static`, `same-package(n)` for the imports that share the first n parts of the file's package, `third-party-package`, `standard-java-package` and `special-imports` |
| `standard-package-reg-exp` | `'^(java\|javax)\.'` | what an import of the `standard-java-package` group matches |
| `third-party-package-reg-exp` | `".*"` | what an import of the `third-party-package` group matches, when no other group takes it |
| `special-imports-reg-exp` | `"^$"` | what an import of the `special-imports` group matches |
| `separate-line-between-groups` | `true` | whether one empty line must separate the groups |
| `sort-imports-in-group-alphabetically` | `false` | whether the imports of a group must be in ASCII order |

### cyclomatic-complexity

Methods should not have too many branches.

| Option | Default | |
|---|---|---|
| `max` | `10` | the highest complexity a method may have |
| `switch-block-as-single-decision-point` | `false` | count a `switch` once, however many cases it has |
| `tokens` | `["while", "do", "for", "if", "switch", "case", "catch", "conditional", "and", "or", "when"]` | what counts as a branch: `while`, `do`, `for`, `if`, `switch`, `case`, `catch`, `conditional` (`?:`), `and` (`&&`), `or` (`\|\|`), `when` |

### cyclomatic-complexity-pmd

Methods should not have too many branches, nor the methods of a class together.

| Option | Default | |
|---|---|---|
| `class-report-level` | `80` | the total complexity of its methods at which a class is reported |
| `method-report-level` | `10` | the complexity at which a method is reported |
| `cyclo-options` | `[]` | `consider-assert` to count `assert` statements, `ignore-boolean-paths` not to count `&&` and `\|\|` |

### dangling-javadoc

A Javadoc comment should document a declaration.

### data-class

A class should do something with the data it holds.

### declaration-order

Class members should be ordered: static variables, instance variables, constructors, methods.

| Option | Default | |
|---|---|---|
| `ignore-constructors` | `false` | do not check where constructors are |
| `ignore-modifiers` | `false` | do not check the order of variables by `static` and by visibility |

### default-comes-last

`default` should be the last branch of a `switch`.

| Option | Default | |
|---|---|---|
| `skip-if-last-and-shared-with-case` | `false` | whether a `default` that is the last label of a group it shares with `case` labels may be anywhere in the `switch` |

### design-for-extension

Overridable methods of public classes should document how to override them, or be final.

| Option | Default | |
|---|---|---|
| `ignored-annotations` | `["After", "AfterClass", "Before", "BeforeClass", "Test"]` | annotations whose methods are not checked |
| `required-javadoc-phrase` | `".*"` | what the method's Javadoc comment must contain to count |

### detached-test-case

A test class should not have a method shaped like a test that is not one.

### do-not-call-garbage-collection-explicitly

Do not trigger a garbage collection explicitly.

### do-not-extend-java-lang-error

Classes should not extend `Error`.

### do-not-extend-java-lang-throwable

Classes should not extend `Throwable` directly.

### do-not-hard-code-sd-card

The path of an Android device's external storage should not be written into the code.

### do-not-terminate-vm

Only a `main` method should call `System.exit` or stop the runtime.

### do-not-throw-exception-in-finally

`finally` blocks should not throw.

### do-not-use-threads

A web application should leave threads to its container.

### dont-call-thread-run

A `Thread` should be started, not have `run` called.

### dont-use-float-type-for-loop-indices

A `for` loop should not count in `float`.

### double-brace-initialization

Objects should not be filled by an anonymous class's initializer.

### double-checked-locking

Double-checked locking needs a `volatile` field.

### empty-block

Blocks of control statements and initializers should not be empty.

| Option | Default | |
|---|---|---|
| `option` | `"statement"` | what a block must have: `statement`, or `text` to accept a comment as well |
| `tokens` | `["while", "try", "finally", "do", "if", "else", "for", "instance-init", "static-init", "switch", "synchronized"]` | the blocks to check: those of the default, `catch`, `case` or `default` |

### empty-catch-block

`catch` blocks should handle the exception or say why not.

| Option | Default | |
|---|---|---|
| `exception-variable-name` | `"^$"` | names of exception variables whose `catch` block may be empty |
| `comment-format` | `".*"` | what the first line of the block's first comment must match for the block to be allowed |

### empty-control-statement

Control statements, initializers and blocks should not be empty.

| Option | Default | |
|---|---|---|
| `allow-commented-blocks` | `false` | accept a body that has a comment in it |

### empty-finalizer

`finalize()` should not be empty.

### empty-for-initializer-pad

An empty `for` initializer should not be padded with whitespace.

| Option | Default | |
|---|---|---|
| `option` | `"nospace"` | `nospace` for no whitespace, `space` for some |

### empty-for-iterator-pad

An empty `for` update should not be padded with whitespace.

| Option | Default | |
|---|---|---|
| `option` | `"nospace"` | `nospace` for no whitespace, `space` for some |

### empty-line-separator

Declarations should be separated by an empty line.

| Option | Default | |
|---|---|---|
| `allow-multiple-empty-lines` | `true` | accept more than one empty line between declarations |
| `allow-multiple-empty-lines-inside-class-members` | `true` | accept more than one empty line inside a method, a constructor or an initializer |
| `allow-no-empty-line-between-fields` | `false` | accept fields that follow each other with no empty line between them |
| `tokens` | `["package-def", "import", "static-import", "module-import", "class-def", "interface-def", "enum-def", "enum-constant-def", "static-init", "instance-init", "method-def", "ctor-def", "variable-def", "record-def", "compact-ctor-def"]` | the declarations to check, by Checkstyle's names in lower case |

### empty-line-wrapping-in-block

One blank line should be after the opening brace and before the closing one.

| Option | Default | |
|---|---|---|
| `bottom-separator` | `"empty_line"` | what is before the `}`: one blank line (`empty_line`), none (`no_empty_line`), or either (`empty_line_allowed`) |
| `tokens` | `["class-def", "interface-def", "annotation-def", "enum-def", "enum-constant-def"]` | whose blocks to check, by Checkstyle's names in lower case |
| `top-separator` | `"empty_line"` | what is after the `{`: one blank line (`empty_line`), none (`no_empty_line`), or either (`empty_line_allowed`) |

### empty-method-in-abstract-class-should-be-abstract

An empty method of an abstract class should be abstract.

### empty-statement

Empty statements (a lone `;`) should be removed.

### enum-comparison

Compare enum constants with `==`, not `equals`.

### equals-avoid-null

String literals should be on the left side of `equals`.

| Option | Default | |
|---|---|---|
| `ignore-equals-ignore-case` | `false` | whether `equalsIgnoreCase` is left alone |

### equals-hash-code

Classes that override `equals` or `hashCode` should override both.

### equals-null

`null` should be tested for with `==`, not `equals`.

### exception-as-flow-control

Exceptions should not be thrown just to be caught in the same method.

### exception-throw-should-use-context

An exception thrown in a `catch` block should say which values led to it.

### excessive-imports

Files should not have too many imports.

| Option | Default | |
|---|---|---|
| `minimum` | `30` | the number of imports from which a file is reported |

### excessive-parameter-list

Methods and constructors should not have long parameter lists.

| Option | Default | |
|---|---|---|
| `minimum` | `10` | the number of parameters from which a method or constructor is reported |

### excessive-public-count

Classes should not have too many public members.

| Option | Default | |
|---|---|---|
| `minimum` | `45` | the number of public members from which a class is reported |

### executable-statement-count

Methods should not have too many statements.

| Option | Default | |
|---|---|---|
| `max` | `30` | the most statements a method, constructor, initializer or lambda may have |
| `tokens` | `["constructor", "method", "instance-init", "static-init", "compact-constructor", "lambda"]` | what to check: `constructor`, `method`, `instance-init`, `static-init`, `compact-constructor`, `lambda` |

### exhaustive-switch-has-default

A `switch` that covers every case should have no `default`.

### explicit-initialization

Fields should not be explicitly initialized to their type's default value.

| Option | Default | |
|---|---|---|
| `only-object-references` | `false` | report only `null` initializers, not those of primitive types |

### expression-over-block-lambda

A lambda with one statement on one line should be an expression.

### extends-object

A class need not say that it extends `Object`.

### fall-through

A `case` should not fall through to the next without a comment saying so.

| Option | Default | |
|---|---|---|
| `relief-pattern` | `"falls?[ -]?thr(u\|ough)"` | what a comment must match to allow falling through |
| `check-last-case-group` | `false` | also require the last group of a `switch` not to run off its end |

### field-declarations-should-be-at-start-of-class

Fields should be declared before methods, constructors and nested types.

| Option | Default | |
|---|---|---|
| `ignore-anonymous-class-declarations` | `true` | allow a field set to an anonymous class anywhere |
| `ignore-interface-declarations` | `false` | allow fields after a nested interface |
| `ignore-enum-declarations` | `true` | allow fields after a nested enum |

### field-naming-conventions

Constants should be named in capitals, and other fields in camel case.

| Option | Default | |
|---|---|---|
| `public-constant-pattern` | `"^[A-Z][A-Z_0-9]*$"` | what a public constant's name must match |
| `constant-pattern` | `"^[A-Z][A-Z_0-9]*$"` | what the name of a `static final` field that is not public must match |
| `enum-constant-pattern` | `"^[A-Z][A-Z_0-9]*$"` | what an enum constant's name must match |
| `final-field-pattern` | `"^[a-z][a-zA-Z0-9]*$"` | what the name of a final field that is not static must match |
| `static-field-pattern` | `"^[a-z][a-zA-Z0-9]*$"` | what the name of a static field that is not final must match |
| `default-field-pattern` | `"^[a-z][a-zA-Z0-9]*$"` | what any other field's name must match |
| `exclusions` | `["serialVersionUID", "serialPersistentFields"]` | names of fields that are not checked |

### file-length

Files should not be too long.

| Option | Default | |
|---|---|---|
| `max` | `2000` | the most lines a file may have |

### file-tab-character

Files should not contain tab characters.

| Option | Default | |
|---|---|---|
| `each-line` | `false` | report every line with a tab, not only the first |

### final-class

Classes that cannot be subclassed should be declared `final`.

### final-field-could-be-static

A final field set to a constant should be static.

### final-local-variable

Local variables whose value never changes should be `final`.

| Option | Default | |
|---|---|---|
| `validate-enhanced-for-loop-variable` | `false` | check the variables of for-each loops too |
| `validate-unnamed-variables` | `false` | check variables named `_` too |
| `tokens` | `["variable"]` | what is checked: `variable` (local variables), `parameter` (parameters) |

### final-parameter-in-abstract-method

Parameters of a method without a body should not be `final`.

### final-parameters

Parameters of methods and constructors should be `final`.

| Option | Default | |
|---|---|---|
| `ignore-primitive-types` | `false` | do not require `final` on parameters of primitive types |
| `ignore-unnamed-parameters` | `true` | do not require `final` on parameters named `_` |
| `tokens` | `["method", "constructor"]` | what is checked: `method`, `constructor`, `catch`, `for-each`, `pattern-variable` |

### final-pattern-variable

Pattern variables that are not assigned to should be `final`.

### finalize-does-not-call-super-finalize

`finalize()` should end by calling `super.finalize()`.

### finalize-only-calls-super-finalize

`finalize()` should do more than call `super.finalize()`.

### finalize-overloaded

Methods named `finalize` should not take parameters.

### finalize-should-be-protected

`finalize()` should be protected.

### for-loop-can-be-foreach

A `for` loop that only reads each element should be a for-each loop.

### for-loop-should-be-while-loop

A `for` loop with only a condition should be a `while` loop.

### for-loop-variable-count

A `for` loop should not declare more than one control variable.

| Option | Default | |
|---|---|---|
| `maximum-variables` | `1` | the most variables a `for` loop may declare |

### formal-parameter-naming-conventions

Parameters of methods and lambdas should be named in camel case.

| Option | Default | |
|---|---|---|
| `method-parameter-pattern` | `"^[a-z][a-zA-Z0-9]*$"` | what a parameter's name must match |
| `final-method-parameter-pattern` | `"^[a-z][a-zA-Z0-9]*$"` | what a final parameter's name must match |
| `lambda-parameter-pattern` | `"^[a-z][a-zA-Z0-9]*$"` | what the name of a lambda parameter without a type must match |
| `explicit-lambda-parameter-pattern` | `"^[a-z][a-zA-Z0-9]*$"` | what the name of a lambda parameter with a type must match |

### generic-whitespace

The angle brackets of generics should be spaced the conventional way.

### god-class

A class should not do the work of others besides much of its own.

### google-method-name

Method names should be lower camel case, as the Google Java Style Guide has it.

### google-non-constant-field-name

Non-constant field names should be lower camel case, as the Google Java Style Guide has it.

### google-right-curly

A closing brace should be where the Google Java Style Guide puts it.

### guard-log-statement

Log messages should only be built when their level is on.

| Option | Default | |
|---|---|---|
| `log-levels` | `["trace", "debug", "info", "warn", "error", "log", "finest", "finer", "fine", "info", "warning", "severe"]` | the methods that log, by name |
| `guards-methods` | `["isTraceEnabled", "isDebugEnabled", "isInfoEnabled", "isWarnEnabled", "isErrorEnabled", "isLoggable"]` | the methods that tell whether a level is on, each for the level at the same place in `log-levels`; the last one is for the levels after it too |

### hard-coded-crypto-key

Encryption keys should not be written into the code.

### header

Files should start with the header.

| Option | Default | |
|---|---|---|
| `header` | `""` | the lines every file starts with |
| `ignore-lines` | `[]` | the numbers of the header's lines that a file may have differently |

### hex-literal-case

Hexadecimal literals should use upper-case letters.

### hidden-field

Local variables and parameters should not have the name of a field.

| Option | Default | |
|---|---|---|
| `tokens` | `["variable", "parameter", "pattern-variable", "lambda", "record-component"]` | what is checked: `variable` (local variables), `parameter`, `pattern-variable`, `lambda` (parameters written without a type) |
| `ignore-constructor-parameter` | `false` | allow constructor parameters to have the names of the fields they set |
| `ignore-setter` | `false` | allow the parameter of a setter (`void setX(T x)`) to have the name of its field |
| `setter-can-return-its-class` | `false` | with `ignore-setter`, also treat methods that return their own class as setters |
| `ignore-abstract-methods` | `false` | allow the parameters of methods without a body to have the names of fields |
| `ignore-format` | `"^$"` | names that may hide fields |

### hide-utility-class-constructor

Classes with only static members should not have a public or default constructor.

| Option | Default | |
|---|---|---|
| `ignore-annotated-by` | `[]` | annotations, as they are written on the class, that exempt it: `UtilityClass`, `SpringBootApplication` |

### idempotent-operations

A variable should not be assigned to itself.

### identical-catch-branches

`catch` clauses that do the same should be one multi-catch.

### identical-conditional-branches

The branches of an `if` or `?:` should not be the same.

### illegal-block-tag

Javadoc comments should not have a tag of the project's choice.

| Option | Default | |
|---|---|---|
| `tag` | `""` | the tag, with its `@` |
| `tag-text-pattern` | `"^$"` | a tag whose text matches this is allowed |
| `tokens` | `["interface", "class", "enum", "annotation", "method", "constructor", "enum-constant", "annotation-field", "record", "compact-constructor"]` | the kinds of declarations to check |

### illegal-catch

The broadest exception types should not be caught.

| Option | Default | |
|---|---|---|
| `illegal-class-names` | `["Error", "Exception", "RuntimeException", "Throwable", "java.lang.Error", "java.lang.Exception", "java.lang.RuntimeException", "java.lang.Throwable"]` | the exception types that may not be caught |

### illegal-identifier-name

Names should not be words the language has a use for.

| Option | Default | |
|---|---|---|
| `format` | `'^(?!var$\|\S*\$)\S+$'` | what a name must match |
| `tokens` | `["class", "interface", "enum", "annotation", "annotation-field", "parameter", "variable", "method", "enum-constant", "pattern-variable", "record", "record-component", "lambda"]` | what is checked; `lambda` is the parameters of lambdas that are written without a type |

### illegal-import

Imports from forbidden packages (by default `sun.*`) should be avoided.

| Option | Default | |
|---|---|---|
| `packages` | `["sun"]` | packages whose members, and those of their subpackages, must not be imported |
| `classes` | `[]` | fully qualified names that must not be imported |
| `regexp` | `false` | whether `packages` and `classes` are regular expressions: one for a package must match the start of the import up to a `.`, one for a class the whole of it |

### illegal-instantiation

Particular classes should not be created with `new`.

| Option | Default | |
|---|---|---|
| `classes` | `[]` | the qualified names of classes that should not be instantiated |

### illegal-symbol

Comments should not have arrows, emoji and other symbols.

| Option | Default | |
|---|---|---|
| `symbol-codes` | `["0x2190-0x27BF", "0x1F600-0x1F64F", "0x1F680-0x1F6FF", "0x1F700-0x10FFFF"]` | the characters to report, as Unicode code points and ranges of them |
| `tokens` | `["comment"]` | where to look: `comment`, `identifier`, `string-literal`, `char-literal` or `text-block` |

### illegal-throws

Methods should not declare that they throw the broadest exception types.

| Option | Default | |
|---|---|---|
| `illegal-class-names` | `["Error", "RuntimeException", "Throwable", "java.lang.Error", "java.lang.RuntimeException", "java.lang.Throwable"]` | the exception types that may not be declared |
| `ignored-method-names` | `["finalize"]` | the methods that may declare them |
| `ignore-overridden-methods` | `true` | whether methods marked `@Override` may declare them |

### illegal-token

The configured words and signs of the language should not be used.

| Option | Default | |
|---|---|---|
| `tokens` | `["label"]` | what may not be used: keywords, `label`, `post-increment`, `post-decrement`, `increment`, `decrement`, `conditional` |

### illegal-token-text

Tokens of chosen kinds should not match a pattern.

| Option | Default | |
|---|---|---|
| `tokens` | `[]` | the kinds of token to check: `string-literal`, `char-literal`, `text-block`, `int-literal`, `long-literal`, `float-literal`, `double-literal`, `identifier` or `comment` |
| `format` | `"^$"` | what the text of a token must not match |
| `ignore-case` | `false` | whether upper and lower case are the same to `format` |
| `message` | `""` | what to report, instead of the pattern |

### illegal-type

Declarations should not use particular classes as types.

| Option | Default | |
|---|---|---|
| `tokens` | `["annotation-field", "class", "interface", "method-call", "method", "method-ref", "parameter", "variable", "pattern-variable", "record", "record-component", "record-pattern"]` | where types are looked at: `variable`, `parameter` (of methods), `method` (what it returns and its type parameters), `annotation-field`, `method-call` (its type arguments), `pattern-variable`, `class`, `interface`, `record`, `record-component` |
| `illegal-class-names` | `["HashMap", "HashSet", "LinkedHashMap", "LinkedHashSet", "TreeMap", "TreeSet", "java.util.HashMap", "java.util.HashSet", "java.util.LinkedHashMap", "java.util.LinkedHashSet", "java.util.TreeMap", "java.util.TreeSet"]` | classes that should not be used as types, by simple or qualified name |
| `ignored-method-names` | `["getEnvironment", "getInitialContext"]` | methods whose return and parameter types are not checked |
| `member-modifiers` | `[]` | check only declarations that have one of these modifiers, such as `public`; all of them when empty |
| `validate-abstract-class-names` | `false` | whether classes named as abstract classes are, by `illegal-abstract-class-name-format`, are reported too |
| `illegal-abstract-class-name-format` | `"^(.*[.])?Abstract.*$"` | what the name of an abstract class looks like |
| `legal-abstract-class-names` | `[]` | abstract classes that may be used as types all the same |

### immutable-field

A private field that never changes once the object is constructed should be final.

### implicit-functional-interface

An interface with one abstract method should be annotated `@FunctionalInterface`.

### import-control

Imports should be ones the project's import rules allow.

| Option | Default | |
|---|---|---|
| `file` | `""` | the file of import rules, in the XML format of Checkstyle's `ImportControl`; a path from the directory of the configuration |
| `path` | `".*"` | the files that are checked, by a pattern found in their paths |

### import-order

Imports should be in the configured groups, in order within each group.

| Option | Default | |
|---|---|---|
| `option` | `"under"` | where static imports go: `top` or `bottom` of all imports, `above` or `under` the other imports of their group, or `inflow` among them |
| `groups` | `[]` | the groups in order, each a package prefix, a regular expression between `/`, or `*` for the imports no other group takes |
| `ordered` | `true` | whether the imports of a group must be in ASCII order |
| `separated` | `false` | whether an empty line must separate the groups, and nothing else |
| `separated-static-groups` | `false` | whether an empty line must separate the groups of static imports, when they are at the top or the bottom |
| `case-sensitive` | `true` | whether the order tells upper case from lower case |
| `static-groups` | `[]` | the groups of static imports in order, when they are at the top or the bottom |
| `sort-static-imports-alphabetically` | `false` | whether static imports at the top or the bottom must be in order within their group |
| `use-container-ordering-for-static` | `false` | whether static imports are ordered by the class they import from first, and then by the member |

### inappropriate-javadoc-block-tags-on-field

The Javadoc of a field should have no tags for methods or types.

### inappropriate-javadoc-block-tags-on-package

The Javadoc of a package should have no tags for methods or modules.

### inappropriate-javadoc-block-tags-on-type

The Javadoc of a type should have no `@return` or `@throws`.

### indentation

Code should be indented by how deeply it is nested.

| Option | Default | |
|---|---|---|
| `basic-offset` | `4` | how far a new level of nesting is indented |
| `brace-adjustment` | `0` | how far a brace on a line of its own is indented from what it belongs to |
| `case-indent` | `4` | how far the labels of a `switch` are indented from it |
| `throws-indent` | `4` | how far a `throws` clause on a line of its own is indented from its method |
| `array-init-indent` | `4` | how far the elements of an array initializer are indented |
| `line-wrapping-indentation` | `4` | how far the lines a statement runs on to are indented from its first line, at least |
| `force-strict-condition` | `false` | whether the lines a statement runs on to must be indented by exactly `line-wrapping-indentation` |
| `tab-width` | `8` | how many columns a tab reaches to |

### inefficient-empty-string-check

A string should not be trimmed only to see whether it is blank.

### inefficient-string-buffering

Strings should not be concatenated in the argument of a string builder's `append` or constructor.

### inner-assignment

Assignments should not be buried in other expressions.

### inner-type-last

Nested types should come after the other members.

### insecure-crypto-iv

Initialization vectors should be random, not written into the code.

### instantiable-utility-class

Classes with only static members should have a private constructor and no other.

### instantiation-to-get-class

Use `.class`, not an instance made to call `getClass()`.

### insufficient-string-buffer-declaration

A string builder should be made big enough for what is known to be appended to it.

### interface-is-type

Interfaces should declare methods, not only constants.

| Option | Default | |
|---|---|---|
| `allow-marker-interfaces` | `true` | allow interfaces with no members at all |

### interface-member-implied-modifier

Members of interfaces should spell out their implied modifiers.

| Option | Default | |
|---|---|---|
| `violate-implied-public-field` | `true` | whether fields must say `public` |
| `violate-implied-static-field` | `true` | whether fields must say `static` |
| `violate-implied-final-field` | `true` | whether fields must say `final` |
| `violate-implied-public-method` | `true` | whether methods must say `public` |
| `violate-implied-abstract-method` | `true` | whether methods without a body must say `abstract` |
| `violate-implied-public-nested` | `true` | whether nested types must say `public` |
| `violate-implied-static-nested` | `true` | whether nested types must say `static` |

### interface-type-parameter-name

Type parameters of interfaces should be a single capital letter.

| Option | Default | |
|---|---|---|
| `format` | `"^[A-Z]$"` | what the name must match |

### invalid-java-bean

Beans should have a getter and a setter for each property, and a constructor without parameters.

| Option | Default | |
|---|---|---|
| `packages` | `[]` | the packages whose classes are beans, each by its full name |
| `ensure-serialization` | `false` | report beans that do not implement `java.io.Serializable` |

### invalid-javadoc-position

Javadoc comments should be placed where Javadoc reads them.

### invalid-log-message-format

Log messages should have as many placeholders as arguments.

### java-ncss

Methods, classes and files should not have too many statements.

| Option | Default | |
|---|---|---|
| `method-maximum` | `50` | the most statements a method, constructor or initializer may have |
| `class-maximum` | `1500` | the most statements a class may have |
| `record-maximum` | `150` | the most statements a record may have |
| `file-maximum` | `2000` | the most statements a file may have |

### javadoc-block-tag-location

The block tags of a Javadoc comment should start their lines.

| Option | Default | |
|---|---|---|
| `tags` | `["author", "deprecated", "exception", "hidden", "param", "provides", "return", "see", "serial", "serialData", "serialField", "since", "throws", "uses", "version"]` | the block tags that are looked for |

### javadoc-content-location

The text of a multi-line Javadoc comment should start on its second line.

| Option | Default | |
|---|---|---|
| `location` | `"second-line"` | where the text starts: `second-line` or `first-line` |

### javadoc-end-comment-delimiter

A Javadoc comment should end with a single asterisk.

### javadoc-leading-asterisk-align

The asterisks that start the lines of a Javadoc comment should be lined up.

| Option | Default | |
|---|---|---|
| `indentation` | `1` | how many columns to the right of the `/` of `/**` the asterisks stand (negative: to the left) |

### javadoc-link-first-occurrence

Javadoc should link to something only where it is first mentioned.

### javadoc-link-well-known-api

Javadoc should not link to classes everyone knows.

| Option | Default | |
|---|---|---|
| `well-known-qualified-packages` | `["java.lang"]` | packages whose classes should not be linked to by their full name |
| `well-known-simple-names` | `["String"]` | names of classes that should not be linked to |

### javadoc-method

The Javadoc tags of a method should match its parameters and return type.

| Option | Default | |
|---|---|---|
| `tokens` | `["method", "constructor", "annotation-field", "compact-constructor"]` | what is checked: `method`, `constructor`, `annotation-field`, `compact-constructor` |
| `access-modifiers` | `["public", "protected", "package", "private"]` | which methods are checked, by how they and the types around them are declared |
| `allowed-annotations` | `["Override"]` | annotations whose methods are not checked |
| `allow-missing-param-tags` | `false` | whether a parameter may go without a `@param` tag |
| `allow-missing-return-tag` | `false` | whether a method that returns a value may go without a `@return` tag |
| `allow-inline-return` | `false` | whether `{@return ...}` in the description counts as the `@return` tag |
| `validate-throws` | `false` | whether each exception the method declares or throws needs a `@throws` tag |

### javadoc-missing-leading-asterisk

Each line of a Javadoc comment should start with an asterisk.

### javadoc-missing-whitespace-after-asterisk

The asterisk that starts a Javadoc line should be followed by a space.

### javadoc-no-error-in-throws-tag

`@throws` should not document errors.

### javadoc-package

Each package should have a `package-info.java` file.

| Option | Default | |
|---|---|---|
| `allow-legacy` | `false` | whether a `package.html` file will do instead |

### javadoc-paragraph

Javadoc paragraphs should be separated by an empty line and start with `<p>`.

| Option | Default | |
|---|---|---|
| `allow-newline-paragraph` | `true` | whether `<p>` may be on a line of its own, before the paragraph's text |

### javadoc-param-order

`@param` tags should be in the order of the parameters.

### javadoc-regexp

Javadoc comments should not match a pattern of the project's choice.

| Option | Default | |
|---|---|---|
| `format` | `"^$"` | the pattern no comment should match |
| `ignore-case` | `false` | match letters of either case |
| `ignore-markup` | `false` | match only the text a reader sees, without tags |

### javadoc-see-tag-order

`@see` tags should go from near to far.

### javadoc-tag-continuation-indentation

Continuation lines of Javadoc block tags should be indented.

| Option | Default | |
|---|---|---|
| `offset` | `4` | how many spaces a continuation line is indented by, at least |

### javadoc-throws-order

`@throws` tags should be in alphabetical order.

### javadoc-type

The Javadoc tags of a type should match its type parameters and be known tags.

| Option | Default | |
|---|---|---|
| `tokens` | `["class", "interface", "enum", "annotation", "record"]` | the kinds of type that are checked |
| `scope` | `"private"` | how visible a type must be to be checked: `public`, `protected`, `package`, `private` or `anoninner`, each including the ones before it |
| `exclude-scope` | `""` | types this visible, in types this visible, are not checked; empty for none |
| `author-format` | `""` | what the `@author` tags of a top-level type must match; empty to not ask for one |
| `version-format` | `""` | what the `@version` tags of a top-level type must match; empty to not ask for one |
| `allow-missing-param-tags` | `false` | whether a type parameter or record component may go without a `@param` tag |
| `allow-unknown-tags` | `false` | whether tags that Javadoc does not define are allowed |
| `allowed-annotations` | `["Generated"]` | annotations whose types are not checked |

### javadoc-utilizing-trailing-space

Javadoc text should fill its lines up to a limit.

| Option | Default | |
|---|---|---|
| `line-limit` | `80` | how long a line may be |
| `ignore-pattern` | `'href\s*=\s*"[^"]*"\|http://\|https://\|ftp://'` | lines that match this may be longer |
| `ignore-too-short-pattern` | `"[.:,]$"` | lines that match this may stop early |
| `validate-only-joinable-lines` | `true` | allow a line to stop early unless all of the next one would fit |

### javadoc-variable

Fields and enum constants should have a Javadoc comment.

| Option | Default | |
|---|---|---|
| `tokens` | `["enum-constant", "variable"]` | what is checked besides fields: `enum-constant` |
| `access-modifiers` | `["public", "protected", "package", "private"]` | which fields need a comment, by how they are declared |
| `ignore-name-pattern` | `"^$"` | names of fields that need no comment |

### jumbled-incrementer

The update of a `for` loop should not change the variable of an outer loop.

### junit-jupiter-test-no-private-modifier

A JUnit Jupiter test and its class should not be private.

### junit-jupiter-test-should-be-package-private

A JUnit Jupiter test and its class should be package-private.

### junit-spelling

JUnit 3's methods are spelled `setUp` and `tearDown`.

### junit-static-suite

A JUnit 3 `suite()` method should be public and static.

### junit-suites-should-use-suite-annotation

A test suite should be declared with `@RunWith(Suite.class)`, not a `suite()` method.

### junit-use-expected

A test should expect an exception with `@Test(expected)` or `assertThrows`, not `try` and `fail`.

### labeled-statement

Statements should not be labeled for `break` or `continue` to jump to.

| Option | Default | |
|---|---|---|
| `allow-loops` | `true` | allow labels on loops |

### lambda-body-length

Lambdas should not be too long.

| Option | Default | |
|---|---|---|
| `max` | `10` | the most lines the body of a lambda may span |

### lambda-can-be-method-reference

A lambda that only calls a method should be a method reference.

| Option | Default | |
|---|---|---|
| `ignore-if-may-npe` | `false` | allow lambdas that call a method on something that may be null: the reference would fail right there, the lambda when it is run |
| `ignore-if-receiver-is-method` | `true` | allow lambdas that call a method on the result of another: the reference would call that other method only once |

### lambda-parameter-name

Lambda parameters should be named in camel case.

| Option | Default | |
|---|---|---|
| `format` | `"^([a-z][a-zA-Z0-9]*\|_)$"` | what the name must match |

### left-curly

An opening brace should be where the style puts it: at the end of its line by default.

| Option | Default | |
|---|---|---|
| `ignore-enums` | `true` | with `eol`, accept an `enum` whose constants follow the brace on its line |
| `option` | `"eol"` | `eol` for the end of the line, `nl` for a line of its own, `nlow` for a line of its own where the header is wrapped |
| `tokens` | `["annotation-def", "class-def", "ctor-def", "enum-constant-def", "enum-def", "interface-def", "lambda", "literal-case", "literal-catch", "literal-default", "literal-do", "literal-else", "literal-finally", "literal-for", "literal-if", "literal-switch", "literal-synchronized", "literal-try", "literal-while", "method-def", "objblock", "static-init", "record-def", "compact-ctor-def", "switch-rule"]` | whose braces to check, by Checkstyle's names in lower case |

### line-ending

Lines should all end the same way.

| Option | Default | |
|---|---|---|
| `line-ending` | `"lf"` | what lines should end with: `lf`, `crlf` or `cr` |

### line-length

Lines should not be too long.

| Option | Default | |
|---|---|---|
| `max` | `100` | the most columns a line may have |
| `ignore-pattern` | `"^(package\|import) .*"` | lines that may be any length |
| `tab-width` | `8` | the distance between tab stops, for lines that contain tabs |

### linguistic-naming

Names should agree with the types they suggest.

| Option | Default | |
|---|---|---|
| `ignored-annotations` | `["java.lang.Override"]` | annotations of a method that has no say in its name |
| `check-boolean-method` | `true` | check that methods named as questions return a boolean |
| `check-getters` | `true` | check that `get…` methods return something |
| `check-setters` | `true` | check that `set…` methods return nothing |
| `check-prefixed-transform-methods` | `true` | check that methods named `to…` or `as…` return something |
| `check-transform-methods` | `false` | check that methods with `To` or `As` inside their name return something |
| `boolean-method-prefixes` | `["is", "has", "can", "have", "will", "should"]` | the prefixes that make a method name a question |
| `transform-method-names` | `["to", "as"]` | the words that make a method name a conversion |
| `check-fields` | `true` | check that fields named as questions are booleans |
| `check-variables` | `true` | check that local variables named as questions are booleans |
| `boolean-field-prefixes` | `["is", "has", "can", "have", "will", "should"]` | the prefixes that make a field or variable name a question |

### literals-first-in-comparisons

String comparisons should be called on the literal, which is never null.

### local-final-variable-name

Final local variables, and the resources of a `try`, should be named in camel case.

| Option | Default | |
|---|---|---|
| `format` | `"^([a-z][a-zA-Z0-9]*\|_)$"` | what the name must match |
| `tokens` | `["variable", "parameter", "resource"]` | what is checked: `variable`, `parameter` (of a `catch`), `resource` |

### local-home-naming-convention

Names of local home interfaces of beans should end in `LocalHome`.

### local-interface-session-naming-convention

Names of local interfaces of beans should end in `Local`.

### local-variable-could-be-final

Local variables that are assigned once should be `final`.

| Option | Default | |
|---|---|---|
| `ignore-for-each-decl` | `false` | leave the variables of for-each loops alone |

### local-variable-declaration-should-be-at-start-of-block

Local variables should be declared at the start of their block, without a value.

| Option | Default | |
|---|---|---|
| `sort-by` | `"none"` | the order of the declarations: `none`, `name`, or `type` and then name |
| `case-sensitive-sorting` | `false` | sort capital letters before small ones |
| `require-before-this-super` | `true` | declare them before `this(…)` and `super(…)`, as Java 25 allows, rather than after |

### local-variable-name

Local variables should be named in camel case.

| Option | Default | |
|---|---|---|
| `format` | `"^([a-z][a-zA-Z0-9]*\|_)$"` | what the name must match |
| `allow-one-char-var-in-for-loop` | `false` | whether the variable of a `for` loop may have a name of one character whatever `format` says |

### local-variable-naming-conventions

Local variables should be named in camel case.

| Option | Default | |
|---|---|---|
| `local-var-pattern` | `"^[a-z][a-zA-Z0-9]*$"` | what a local variable's name must match |
| `final-var-pattern` | `"^[a-z][a-zA-Z0-9]*$"` | what a final local variable's name must match |
| `catch-parameter-pattern` | `"^[a-z][a-zA-Z0-9]*$"` | what the name of a `catch` clause's parameter must match |

### logic-inversion

A negated comparison should use the opposite operator.

### long-variable

Variable names should not be very long.

| Option | Default | |
|---|---|---|
| `minimum` | `17` | the most characters a variable name may have |

### loose-coupling

Variables, parameters and return types should be collection interfaces, not implementations.

| Option | Default | |
|---|---|---|
| `allowed-types` | `["java.util.Properties"]` | implementation types that may be used as types, by qualified name |

### magic-number

Numbers other than -1, 0, 1 and 2 should be named constants.

| Option | Default | |
|---|---|---|
| `tokens` | `["num-double", "num-float", "num-int", "num-long"]` | the kinds of number that are checked: `num-int`, `num-long`, `num-float`, `num-double` |
| `constant-waiver-parent-token` | `["array-init", "assign", "band", "bnot", "bor", "bsr", "bxor", "colon", "div", "elist", "equal", "expr", "ge", "gt", "le", "literal-new", "lt", "method-call", "minus", "mod", "not-equal", "plus", "question", "rparen", "sl", "sr", "star", "typecast", "unary-minus", "unary-plus"]` | what may stand between a number and the constant it is part of the value of, by Checkstyle's names for tokens in lower case: `plus`, `typecast`, `method-call`, `elist` (arguments), `literal-new` and so on |
| `ignore-numbers` | `["-1", "0", "1", "2"]` | numbers that are never magic |
| `ignore-hash-code-method` | `false` | allow any number in a `hashCode` method |
| `ignore-annotation` | `false` | allow any number in an annotation |
| `ignore-field-declaration` | `false` | allow any number in the initializer of a field |
| `ignore-annotation-element-defaults` | `true` | allow any number as the default value of an annotation element |

### mdb-and-session-bean-naming-convention

Names of session and message-driven beans should end in `Bean`.

### member-name

Instance fields should be named in camel case.

| Option | Default | |
|---|---|---|
| `format` | `"^[a-z][a-zA-Z0-9]*$"` | what the name must match |
| `apply-to-public` | `true` | whether public ones are checked |
| `apply-to-protected` | `true` | whether protected ones are checked |
| `apply-to-package` | `true` | whether ones without an access modifier are checked |
| `apply-to-private` | `true` | whether private ones are checked |

### method-argument-could-be-final

Parameters that are never assigned should be `final`.

### method-count

Classes should not have too many methods.

| Option | Default | |
|---|---|---|
| `tokens` | `["class", "enum-constant", "enum", "interface", "annotation", "record"]` | the kinds of type whose methods are counted |
| `max-total` | `100` | the most methods a type may have |
| `max-private` | `100` | the most `private` methods a type may have |
| `max-package` | `100` | the most package-private methods a type may have |
| `max-protected` | `100` | the most `protected` methods a type may have |
| `max-public` | `100` | the most `public` methods a type may have |

### method-length

Methods and constructors should not be too long.

| Option | Default | |
|---|---|---|
| `tokens` | `["method", "constructor", "compact-constructor"]` | what is measured: `method`, `constructor`, `compact-constructor` |
| `max` | `150` | the most lines a method or constructor may have, from its `{` to its `}` |
| `count-empty` | `true` | count blank lines and lines with only a comment |

### method-name

Methods should be named in camel case, and not after their class.

| Option | Default | |
|---|---|---|
| `format` | `"^[a-z][a-zA-Z0-9]*$"` | what the name must match |
| `allow-class-name` | `false` | allow a method to have the name of its class |
| `apply-to-public` | `true` | whether public ones are checked |
| `apply-to-protected` | `true` | whether protected ones are checked |
| `apply-to-package` | `true` | whether ones without an access modifier are checked |
| `apply-to-private` | `true` | whether private ones are checked |

### method-naming-conventions

Methods should be named in camel case, and JUnit 3 tests `test...`.

| Option | Default | |
|---|---|---|
| `method-pattern` | `"^[a-z][a-zA-Z0-9]*$"` | what an instance method's name must match |
| `static-pattern` | `"^[a-z][a-zA-Z0-9]*$"` | what a static method's name must match |
| `native-pattern` | `"^[a-z][a-zA-Z0-9]*$"` | what a native method's name must match |
| `test-case-pattern` | `"^test[A-Z0-9][a-zA-Z0-9]*$"` | what the name of a JUnit 3 test, `test...` in a `TestCase`, must match |
| `junit-test-pattern` | `"^[a-z][a-zA-Z0-9]*$"` | what the name of a JUnit 4 test must match |
| `jupiter-test-pattern` | `"^[a-z][a-zA-Z0-9]*$"` | what the name of a JUnit Jupiter test must match |

### method-param-pad

No whitespace should come between a method's name and its `(`.

| Option | Default | |
|---|---|---|
| `allow-line-breaks` | `false` | accept a `(` that starts a line |
| `option` | `"nospace"` | `nospace` for no whitespace, `space` for some |
| `tokens` | `["ctor-def", "ctor-call", "literal-new", "method-call", "method-def", "super-ctor-call", "enum-constant-def", "record-def", "record-pattern-def"]` | whose `(` to check, by Checkstyle's names in lower case |

### method-returns-internal-array

A method should return a copy of an array field, not the array.

### method-type-parameter-name

Type parameters of methods should be a single capital letter.

| Option | Default | |
|---|---|---|
| `format` | `"^[A-Z]$"` | what the name must match |

### method-with-same-name-as-enclosing-class

A method should not have the name of its class.

### misplaced-null-check

A value should be checked for null before it is used, not after.

### missing-ctor

Classes should declare a constructor.

### missing-deprecated

`@Deprecated` and the `@deprecated` Javadoc tag should be used together.

### missing-javadoc-method

Methods and constructors should have a Javadoc comment.

| Option | Default | |
|---|---|---|
| `tokens` | `["method", "constructor", "annotation-field", "compact-constructor"]` | what is checked: `method`, `constructor`, `annotation-field`, `compact-constructor` |
| `scope` | `"public"` | how visible a declaration must be to need a comment: `public`, `protected`, `package`, `private` or `anoninner`, each including the ones before it |
| `exclude-scope` | `""` | a visibility that needs no comment; empty for none |
| `min-line-count` | `-1` | methods with no more lines than this in their body need no comment |
| `allowed-annotations` | `["Override"]` | annotations whose methods need no comment |
| `allow-missing-property-javadoc` | `false` | whether getters and setters need no comment |
| `ignore-method-names-regex` | `"^$"` | names of methods that need no comment |

### missing-javadoc-package

A `package-info.java` file should have a Javadoc comment.

### missing-javadoc-type

Types should have a Javadoc comment.

| Option | Default | |
|---|---|---|
| `tokens` | `["class", "interface", "enum", "annotation", "record"]` | the kinds of type that are checked |
| `scope` | `"public"` | how visible a declaration must be to need a comment: `public`, `protected`, `package`, `private` or `anoninner`, each including the ones before it |
| `exclude-scope` | `""` | a visibility that needs no comment; empty for none |
| `skip-annotations` | `["Generated"]` | annotations whose types need no comment |

### missing-null-case-in-switch

A `switch` over strings or patterns should have a `case null`.

### missing-override

Methods documented with `{@inheritDoc}` should be annotated `@Override`.

| Option | Default | |
|---|---|---|
| `java-five-compatibility` | `false` | as for Java 5, where `@Override` could not be put on a method that implements an interface's: leave alone the methods of anonymous classes and of types that extend or implement something |

### missing-override-on-record-accessor

Accessors a record declares itself should be annotated `@Override`.

### missing-override-pmd

Methods that override another should be annotated `@Override`.

### missing-serial-version-uid

A serializable class should declare its `serialVersionUID`.

### missing-static-method-in-non-instantiatable-class

A class with only private constructors needs a static method or field.

| Option | Default | |
|---|---|---|
| `annotations` | `["org.springframework.beans.factory.annotation.Autowired", "javax.inject.Inject", "com.google.inject.Inject", "lombok.Builder"]` | annotations of a constructor that mean something else calls it |

### missing-switch-default

`switch` statements should have a `default` branch.

### modified-control-variable

The control variable of a `for` loop should not be changed in its body.

| Option | Default | |
|---|---|---|
| `skip-enhanced-for-loop-variable` | `false` | whether the variable of a `for (… : …)` loop may be assigned to |

### modifier-order

Modifiers should follow the order suggested by the JLS.

| Option | Default | |
|---|---|---|
| `modifiers-order` | `["public", "protected", "private", "abstract", "default", "static", "sealed", "non-sealed", "final", "transient", "volatile", "synchronized", "native", "strictfp"]` | the order modifiers should be written in |

### modifier-order-pmd

Modifiers should follow the order suggested by the JLS, after the annotations.

| Option | Default | |
|---|---|---|
| `type-annotations` | `"anywhere"` | where type annotations go: `on-type`, next to the type; `on-decl`, before the keywords; or `anywhere`, for either |

### module-directive-order

The directives of a module should be in blocks by kind, in the usual order.

| Option | Default | |
|---|---|---|
| `order` | `["requires", "exports", "opens", "uses", "provides"]` | the kinds of directives, in the order of their blocks |
| `validate-block-separation` | `true` | whether one blank line has to be between blocks, and none within them |

### module-import-order

Module imports should be sorted, and before or after all other imports.

| Option | Default | |
|---|---|---|
| `option` | `"top"` | whether module imports come first (`top`) or last (`bottom`) |
| `separated` | `false` | whether a blank line or a comment is needed between them and the other imports |

### more-than-one-logger

A class should have one logger.

### multi-file-regexp-header

Files should start with lines that match one of the headers.

| Option | Default | |
|---|---|---|
| `headers` | `[]` | the headers, each a regular expression for each of its lines |

### multiline-comment-leading-asterisk-presence

Each line of a multi-line block comment should start with an asterisk.

### multiple-string-literals

A string literal should not be written more than once in a file.

| Option | Default | |
|---|---|---|
| `allowed-duplicates` | `1` | how many times a string may be written |
| `ignore-strings-regexp` | `"^\"\"$"` | strings, with their quotation marks, that may be written any number of times |
| `ignore-occurrence-context` | `["annotation"]` | where a string does not count, by Checkstyle's names for tokens in lower case: `annotation`, `plus`, `assign`, `method-call`, `literal-new`, `literal-return`, `literal-throw`, `literal-case`, `static-init`, `instance-init`, `variable-def`, `method-def`, `ctor-def`, `class-def`, `enum-constant-def`, `lambda`, `question`, `array-init` |

### multiple-variable-declarations

Each variable should be declared in its own statement, on its own line.

### mutable-exception

The fields of exception classes should be `final`.

| Option | Default | |
|---|---|---|
| `format` | `"^.*Exception$\|^.*Error$\|^.*Throwable$"` | the names of exception classes |
| `extended-class-name-format` | `"^.*Exception$\|^.*Error$\|^.*Throwable$"` | the names of the classes they extend |

### mutable-static-state

Static fields should be final or private.

### ncss-count

Methods and classes should not have too many statements.

| Option | Default | |
|---|---|---|
| `method-report-level` | `60` | the number of statements at which a method is reported |
| `class-report-level` | `1500` | the number of statements at which a class is reported |
| `ncss-options` | `[]` | `count-imports` to count the file's `package` and `import` declarations in each class |

### need-braces

`if`, `else`, `for`, `while` and `do` bodies should use braces.

| Option | Default | |
|---|---|---|
| `allow-single-line-statement` | `false` | accept a statement without braces that is all on one line |
| `allow-empty-loop-body` | `false` | accept a loop whose body is a lone `;` |
| `tokens` | `["do", "else", "for", "if", "while"]` | the constructs to check: `do`, `else`, `for`, `if`, `while`, `case`, `default` or `lambda` |

### nested-for-depth

`for` loops should not be nested too deep.

| Option | Default | |
|---|---|---|
| `max` | `1` | how many `for` loops a `for` loop may be nested in |

### nested-if-depth

`if` statements should not be nested too deep.

| Option | Default | |
|---|---|---|
| `max` | `1` | how many `if` statements an `if` may be nested in |

### nested-try-depth

`try` statements should not be nested too deep.

| Option | Default | |
|---|---|---|
| `max` | `1` | how many `try` statements a `try` may be nested in |

### newline-at-end-of-file

Files should end with a line terminator.

| Option | Default | |
|---|---|---|
| `line-separator` | `"lf-cr-crlf"` | the terminator the file must end with: `lf`, `cr`, `crlf`, `lf-cr-crlf` (any of them) or `system` |

### no-array-trailing-comma

Array initializers should not end with a comma.

### no-cause-get-message-in-exception-constructor

An exception should not repeat the message of a caught one of its type.

### no-clone

Classes should not define `clone`.

### no-code-in-file

Files should contain code.

### no-enum-trailing-comma

The constants of an enum should not end with a comma.

### no-finalizer

Classes should not define `finalize`.

### no-line-wrap

`package` and `import` statements should not be wrapped.

| Option | Default | |
|---|---|---|
| `skip-annotations` | `true` | measure a declaration that has annotations from after its modifiers |
| `tokens` | `["package-def", "import", "static-import", "module-import", "module-def"]` | what to check, by Checkstyle's names in lower case: `class-def`, `interface-def`, `enum-def`, `record-def`, `method-def`, `ctor-def` and `compact-ctor-def` can be added |

### no-package

Types should be declared in a named package.

### no-whitespace-after

Prefix operators, `.`, `@` and array brackets should not be followed by whitespace.

| Option | Default | |
|---|---|---|
| `allow-line-breaks` | `true` | accept a token that is the last on its line |
| `tokens` | `["array-init", "at", "inc", "dec", "unary-minus", "unary-plus", "bnot", "lnot", "dot", "array-declarator", "index-op"]` | the tokens to check, by Checkstyle's names in lower case; `typecast`, `literal-synchronized` and `method-ref` are three more. For `array-declarator` and `index-op` it is what comes before the `[` that is checked |

### no-whitespace-before

Commas, semicolons and postfix operators should not be preceded by whitespace.

| Option | Default | |
|---|---|---|
| `allow-line-breaks` | `false` | accept a token that is the first on its line |
| `tokens` | `["comma", "semi", "post-inc", "post-dec", "ellipsis", "labeled-stat"]` | the tokens to check, by Checkstyle's names in lower case; `dot`, `generic-start`, `generic-end` and `method-ref` are four more |

### no-whitespace-before-case-default-colon

The colon of a `case` or `default` should not be preceded by whitespace.

### non-case-label-in-switch

A `switch` should not contain labels that are not cases.

### non-empty-atclause-description

Javadoc block tags should have a description.

| Option | Default | |
|---|---|---|
| `javadoc-tokens` | `["param", "return", "throws", "exception", "deprecated", "since"]` | the block tags that need a description |

### non-exhaustive-switch

`switch` statements should cover every value or have a `default`.

### non-serializable-class

The fields of a serializable class should be serializable, or `transient`.

### non-static-initializer

Classes should not have instance initializer blocks.

### non-thread-safe-singleton

A static field should not be set after an unsynchronized null check.

| Option | Default | |
|---|---|---|
| `check-non-static-fields` | `false` | look at instance fields too, for lazily made values |

### npath-complexity

Methods should not have too many paths through them.

| Option | Default | |
|---|---|---|
| `max` | `200` | the most paths a method may have |

### npath-complexity-pmd

Methods should not have too many paths through them.

| Option | Default | |
|---|---|---|
| `report-level` | `200` | the number of paths at which a method is reported |

### null-assignment

Variables should not be assigned `null` after their declaration.

### numerical-prefixes-infixes-suffixes-character-case

The `0x`, `e` and `f` of numbers should be lower case.

### one-declaration-per-line

A declaration should not declare several variables on one line.

| Option | Default | |
|---|---|---|
| `strict-mode` | `false` | report a declaration of several variables even when each is on a line of its own |

### one-statement-per-line

Each statement should be on a line of its own.

| Option | Default | |
|---|---|---|
| `treat-try-resources-as-statement` | `false` | whether the resources a `try` declares are statements, each wanting a line of its own |

### one-top-level-class

Each top-level type should be in a file of its own.

### only-one-return

A method should have one `return`, at its end.

| Option | Default | |
|---|---|---|
| `ignored-method-names` | `["compareTo", "equals"]` | methods that may return in several places |
| `allow-guard-ifs` | `false` | allow `if (…) return …;` and `if (…) throw …;` at the start of a method |

### openjdk-annotation-location

Annotations should be above what they annotate, on one line or each on its own.

| Option | Default | |
|---|---|---|
| `tokens` | `["class-def", "interface-def", "package-def", "enum-constant-def", "enum-def", "method-def", "ctor-def", "variable-def", "annotation-def", "annotation-field-def", "record-def", "compact-ctor-def", "module-def"]` | the declarations to check, by Checkstyle's names in lower case |

### openjdk-method-parameter-alignment

Wrapped parameters should be aligned one to a line or indented by eight columns.

| Option | Default | |
|---|---|---|
| `tab-width` | `8` | how many columns a tab character takes |

### openjdk-method-throws-alignment

`throws` after wrapped parameters should start a line, indented by eight columns.

### operator-wrap

A line broken at an operator should break before it, or after it, as the style has it.

| Option | Default | |
|---|---|---|
| `option` | `"nl"` | `nl` to start the new line with the operator, `eol` to end the old line with it |
| `tokens` | `["question", "colon", "equal", "not-equal", "div", "plus", "minus", "star", "mod", "sr", "bsr", "ge", "gt", "sl", "le", "lt", "bxor", "bor", "lor", "band", "land", "type-extension-and", "literal-instanceof"]` | the operators to check, by Checkstyle's names in lower case; `assign`, the other assignment operators and `method-ref` can be added |

### optimizable-to-array-call

Pass `toArray` an array of size zero.

### outer-type-filename

The outer type should have the name of its file.

### outer-type-number

Files should not declare too many top-level types.

| Option | Default | |
|---|---|---|
| `max` | `1` | the most top-level types a file may declare |

### overload-methods-declaration-order

Overloaded methods should be declared next to each other.

| Option | Default | |
|---|---|---|
| `order-by-increasing-parameter-count` | `false` | whether each should also have at least as many parameters as the one before it |

### override-both-equals-and-hash-code-on-comparable

A class with a `compareTo` should override `equals` and `hashCode`.

### override-both-equals-and-hashcode

Classes that declare `equals` or `hashCode` should declare both.

### overriding-thread-run

Pass a `Runnable` to a `Thread`, not override `Thread.run`.

### package-annotation

Package annotations should be in `package-info.java`.

### package-case

Package names should be in lower case.

### package-declaration

Files should declare a package that matches their directory.

| Option | Default | |
|---|---|---|
| `match-directory-structure` | `true` | whether the file's directory must end with the package's name |

### package-name

Package names should be lower case.

| Option | Default | |
|---|---|---|
| `format` | `'^[a-z]+(\.[a-zA-Z_]\w*)*$'` | what the name must match |

### parameter-assignment

Parameters should not be assigned to.

### parameter-name

Parameters of methods and constructors should be named in camel case.

| Option | Default | |
|---|---|---|
| `format` | `"^[a-z][a-zA-Z0-9]*$"` | what the name must match |
| `access-modifiers` | `["public", "protected", "package", "private"]` | the visibilities of the methods whose parameters are checked |
| `ignore-overridden` | `false` | whether the parameters of methods marked `@Override` are let be |

### parameter-number

Methods and constructors should not have too many parameters.

| Option | Default | |
|---|---|---|
| `tokens` | `["method", "constructor"]` | what is checked: `method`, `constructor` |
| `ignore-annotated-by` | `[]` | annotations whose methods and constructors are not checked |
| `max` | `7` | the most parameters a method or constructor may have |
| `ignore-overridden-methods` | `false` | do not check methods annotated `@Override`, whose parameters are not theirs to choose |

### paren-pad

Parentheses should not be padded with whitespace.

| Option | Default | |
|---|---|---|
| `option` | `"nospace"` | `nospace` for no whitespace, `space` for some |
| `tokens` | `["annotation", "annotation-field-def", "ctor-call", "ctor-def", "dot", "enum-constant-def", "expr", "literal-catch", "literal-do", "literal-for", "literal-if", "literal-new", "literal-switch", "literal-synchronized", "literal-while", "method-call", "method-def", "question", "resource-specification", "super-ctor-call", "lambda", "record-def", "record-pattern-def"]` | whose parentheses to check, by Checkstyle's names in lower case; `expr` is for those around an expression |

### pattern-variable-assignment

The variables of `instanceof` patterns should not be assigned to.

### pattern-variable-name

Pattern variables should be named in camel case.

| Option | Default | |
|---|---|---|
| `format` | `"^([a-z][a-zA-Z0-9]*\|_)$"` | what the name must match |

### prefer-code-or-snippet-javadoc-inline-tag

Code in Javadoc should be in `{@code}` or `{@snippet}`, not in HTML elements.

### prefer-literal-javadoc-inline-tag

Javadoc should have `{@literal}` or `{@code}` rather than entities such as `&lt;`.

### premature-declaration

Variables should not be declared before a statement that may return without using them.

### preserve-stack-trace

An exception thrown from a `catch` should have the caught one as its cause.

### primitive-wrapper-instantiation

Use `valueOf`, not the constructor of a primitive wrapper.

### proper-clone-implementation

`clone()` should make its copy with `super.clone()`, not `new`.

### proper-logger

Loggers should be `private static final` and made for the class they are in.

| Option | Default | |
|---|---|---|
| `logger-class` | `"org.apache.commons.logging.Log"` | the class of the loggers to check, by qualified name |
| `static-logger-name` | `"LOG"` | what a static logger should be called |
| `logger-name` | `"log"` | what a logger that is given to the constructor should be called |

### protected-member-in-final-class

Members of a final class should not be `protected`.

### public-member-in-non-public-type

Members of a type that is not public should not be `public`.

### record-component-name

Record components should be named in camel case.

| Option | Default | |
|---|---|---|
| `format` | `"^[a-z][a-zA-Z0-9]*$"` | what the name must match |

### record-component-number

Records should not have too many components.

| Option | Default | |
|---|---|---|
| `max` | `8` | the most components a record may have |
| `access-modifiers` | `["public", "protected", "package", "private"]` | the access of the records to check: `public`, `protected`, `package`, `private` |

### record-type-parameter-name

Type parameters of records should be a single capital letter.

| Option | Default | |
|---|---|---|
| `format` | `"^[A-Z]$"` | what the name must match |

### redundant-field-initializer

Fields should not be initialized to their type's default value.

### redundant-import

Imports from `java.lang`, from the file's own package, or repeated, should be removed.

### redundant-modifier

Modifiers that the language already implies should be removed.

| Option | Default | |
|---|---|---|
| `jdk-version` | `22` | the version of Java the code is written for: `strictfp` is redundant from 17, `final` on an unnamed variable from 22 |
| `tokens` | `["method", "variable", "annotation-field", "interface", "constructor", "class", "enum", "resource", "annotation", "record", "pattern-variable", "catch", "lambda"]` | the kinds of declaration whose modifiers are checked; `catch` and `lambda` are their unnamed parameters |

### redundant-modifier-compact-source

The methods and fields of a compact source file need no visibility and no `static`.

### redundant-this

`this.` should only be written where a variable hides the field.

| Option | Default | |
|---|---|---|
| `allow-adjacent-to-required-this` | `true` | allow a `this.` that is not needed in the same statement as one that is, and in the statements right before and after it |
| `check-methods` | `false` | whether to look at calls of methods as well |

### regexp

Files should have, or not have, the configured pattern.

| Option | Default | |
|---|---|---|
| `format` | `"^$"` | what to look for |
| `message` | `""` | what to call the pattern in what is reported |
| `illegal-pattern` | `false` | whether the pattern is forbidden, not required |
| `duplicate-limit` | `-1` | how many more matches of a required pattern a file may have: 0 for none, a negative number for any number |
| `error-limit` | `100` | how many matches of a forbidden pattern are reported in a file |
| `ignore-comments` | `false` | whether a match in a comment does not count |

### regexp-header

Files should start with lines that match the header.

| Option | Default | |
|---|---|---|
| `header` | `""` | a regular expression for each line every file starts with |
| `multi-lines` | `[]` | the numbers of the header's lines that may repeat, or be missing |

### regexp-multiline

Files should not match the configured pattern.

| Option | Default | |
|---|---|---|
| `format` | `"$."` | what a file must not match |
| `message` | `""` | what to say about a match |
| `ignore-case` | `false` | whether upper and lower case are the same to `format` |
| `minimum` | `0` | how many matches a file must have, at least |
| `maximum` | `0` | how many matches a file may have before the rest are reported |
| `match-across-lines` | `false` | whether `.` matches a line break as well |

### regexp-on-filename

File names and directories should follow the configured patterns.

| Option | Default | |
|---|---|---|
| `folder-pattern` | `""` | what is looked for in the path of a file's directory |
| `file-name-pattern` | `""` | what is looked for in a file's name |
| `match` | `true` | whether what matches is reported, or what does not |
| `ignore-file-name-extensions` | `false` | whether a file's name is taken without its extension |

### regexp-singleline

Lines should not match the configured pattern.

| Option | Default | |
|---|---|---|
| `format` | `"$."` | what a line must not match |
| `message` | `""` | what to say about a line that matches |
| `ignore-case` | `false` | whether upper and lower case are the same to `format` |
| `maximum` | `0` | how many lines of a file may match before the rest are reported |
| `minimum` | `0` | how many lines of a file must match, at least |
| `ignore-comments` | `false` | whether a match inside a comment does not count |

### regexp-singleline-java

Lines of code should not match the configured pattern.

| Option | Default | |
|---|---|---|
| `format` | `"$."` | what a line must not match |
| `message` | `""` | what to say about a line that matches |
| `ignore-case` | `false` | whether upper and lower case are the same to `format` |
| `maximum` | `0` | how many lines of a file may match before the rest are reported |
| `minimum` | `0` | how many lines of a file must match, at least |
| `ignore-comments` | `false` | whether a match inside a comment does not count |

### reliance-on-default-charset

Text should be read and written with a character set that is named.

### remote-interface-naming-convention

Names of remote interfaces of beans should not end in `Session`, `EJB` or `Bean`.

### remote-session-interface-naming-convention

Names of remote home interfaces of beans should end in `Home`.

### replace-enumeration-with-iterator

Implement `Iterator` in place of `Enumeration`.

### replace-hashtable-with-map

Use a `Map`, not `Hashtable`.

### replace-java-util-calendar

`java.util.Calendar` should give way to the classes of `java.time`.

### replace-java-util-date

`java.util.Date` should give way to the classes of `java.time`.

### replace-java-util-vector

Use `ArrayList` or `ArrayDeque`, not `Vector` or `Stack`.

### require-empty-line-before-block-tag-group

The first Javadoc block tag should come after an empty line.

### require-this

Assignments that a variable catches in place of a field need `this.`.

| Option | Default | |
|---|---|---|
| `check-fields` | `true` | whether to look at fields |
| `check-methods` | `true` | whether to look at calls of methods; they are only reported with `validate-only-overlapping` off |
| `validate-only-overlapping` | `true` | report only assignments to a variable that has the name of a field; if off, every use of a field or a method without `this.` |

### return-count

Methods should not have too many `return` statements.

| Option | Default | |
|---|---|---|
| `max` | `2` | the most `return` statements a method or lambda that returns a value may have |
| `max-for-void` | `1` | the most `return` statements a method, constructor or lambda that returns nothing may have |
| `format` | `"^equals$"` | the names of methods not to check |
| `tokens` | `["constructor", "method", "lambda"]` | what to check: `constructor`, `method`, `lambda` |

### return-empty-collection-rather-than-null

Methods that return a collection or an array should not return `null`.

### return-from-finally-block

`finally` blocks should not return.

### right-curly

A closing brace should be where the style puts it: on the line of an `else` or `catch` by default.

| Option | Default | |
|---|---|---|
| `option` | `"same"` | `same` for the line of the `else`, `catch` or `finally` that follows, `alone` for a line of its own, `alone-or-singleline` to accept one-line blocks too |
| `tokens` | `["literal-try", "literal-catch", "literal-finally", "literal-if", "literal-else"]` | whose braces to check, by Checkstyle's names in lower case; the bodies of declarations, loops, `switch` and `case` can be added |

### sealed-should-have-permits-list

Sealed classes and interfaces should list what they permit.

### separator-wrap

A line broken at a separator should break after it, or before it, as the style has it.

| Option | Default | |
|---|---|---|
| `option` | `"eol"` | `eol` to end the old line with the separator, `nl` to start the new line with it |
| `tokens` | `["dot", "comma"]` | the separators to check, by Checkstyle's names in lower case: `semi`, `ellipsis`, `at`, `lparen`, `rparen`, `array-declarator`, `rbrack` and `method-ref` are the others |

### short-class-name

Class names should not be very short.

| Option | Default | |
|---|---|---|
| `minimum` | `5` | the fewest characters a class name may have |

### short-method-name

Method names should not be very short.

| Option | Default | |
|---|---|---|
| `minimum` | `3` | the fewest characters a method name may have |

### short-variable

Variable names should not be very short.

| Option | Default | |
|---|---|---|
| `minimum` | `3` | the fewest characters a variable name may have |

### signature-declare-throws-exception

Methods and constructors should not declare `throws Exception`.

| Option | Default | |
|---|---|---|
| `ignore-junit-completely` | `false` | allow every method of a JUnit test class to declare `throws Exception` |

### simple-date-format-needs-locale

A `SimpleDateFormat` should be made with a locale.

### simplifiable-test-assertion

A test should use the assertion that fits what it checks.

### simplified-ternary

`? :` with a boolean literal for a branch should be `&&` or `||`.

### simplify-boolean-expression

Boolean expressions should not contain `true` or `false` literals.

### simplify-boolean-expressions

Boolean expressions should not be compared with `true` or `false`.

### simplify-boolean-return

An `if` that only returns `true` or `false` should return its condition.

### simplify-boolean-returns

An `if` that chooses between boolean returns should be one `return`.

### simplify-conditional

A null check next to an `instanceof` of the same value should be left out.

### single-line-javadoc

A Javadoc comment with block tags should span several lines.

| Option | Default | |
|---|---|---|
| `ignored-tags` | `[]` | tags that may be in a single-line comment, written with their `@` |
| `ignore-inline-tags` | `true` | whether inline tags such as `{@code x}` may be in a single-line comment |

### single-method-singleton

A class should not overload `getInstance`.

### single-space-separator

Tokens on a line should be separated by a single space at most.

| Option | Default | |
|---|---|---|
| `validate-comments` | `false` | check the whitespace before and after comments too |

### singleton-class-returning-new-instance

`getInstance` should not return a new object on each call.

### singular-field

A private field that every method assigns before reading could be a local variable.

| Option | Default | |
|---|---|---|
| `ignored-annotations` | `["java.lang.Deprecated", "javafx.fxml.FXML", "lombok.Getter", "lombok.Setter", "lombok.experimental.Delegate"]` | annotations, by qualified name, of fields that should not be reported |

### static-ejb-field-should-be-final

Static fields of Enterprise JavaBeans should be final.

### static-variable-name

Static fields that are not constants should be named in camel case.

| Option | Default | |
|---|---|---|
| `format` | `"^[a-z][a-zA-Z0-9]*$"` | what the name must match |
| `apply-to-public` | `true` | whether public ones are checked |
| `apply-to-protected` | `true` | whether protected ones are checked |
| `apply-to-package` | `true` | whether ones without an access modifier are checked |
| `apply-to-private` | `true` | whether private ones are checked |

### string-buffer-instantiation-with-char

A `StringBuilder` made with a `char` does not start with it.

### string-instantiation

`new String(...)` should not copy a string.

### string-literal-equality

String literals should be compared with `equals`, not `==` or `!=`.

### string-to-string

`toString()` should not be called on a string.

### summary-javadoc

Javadoc comments should start with a summary sentence that ends in a period.

| Option | Default | |
|---|---|---|
| `forbidden-summary-fragments` | `"^$"` | what a summary must not match |
| `period` | `"."` | what a summary ends with |

### super-clone

`clone` should call `super.clone()`.

### super-finalize

`finalize` should call `super.finalize()`.

### suppress-warnings

The configured warnings should not be suppressed.

| Option | Default | |
|---|---|---|
| `format` | `'^\s*$'` | the warnings that may not be suppressed |
| `tokens` | `["class", "interface", "enum", "annotation", "annotation-field", "enum-constant", "parameter", "variable", "method", "constructor", "compact-constructor", "record", "pattern-variable"]` | the kinds of declarations whose annotations are checked |

### suspicious-equals-method-name

A method should not be almost, but not quite, `equals(Object)`.

### suspicious-hashcode-method-name

A method should not be named almost, but not quite, `hashCode`.

### suspicious-octal-escape

Octal escapes in strings should not be followed by a digit.

### switch-density

The branches of a `switch` should not hold many statements each.

| Option | Default | |
|---|---|---|
| `minimum` | `10` | the number of statements per label from which a `switch` is reported |

### system-println

Use a logger, not `System.out` or `System.err`.

### test-class-without-test-cases

A class named like a test should have tests.

| Option | Default | |
|---|---|---|
| `test-class-pattern` | `'^(?:.*\.)?Test[^\.]*$\|^(?:.*\.)?.*Tests?$\|^(?:.*\.)?.*TestCase$'` | a regex that the name of a class that should have tests matches; empty for none |

### text-block-google-style-formatting

A text block should have its quotes on lines of their own, one below the other.

### throws-count

Methods should not declare too many exceptions.

| Option | Default | |
|---|---|---|
| `max` | `4` | the most exceptions a `throws` clause may list |
| `ignore-private-methods` | `true` | leave `private` methods alone |

### todo-comment

Comments should not contain `TODO:`.

| Option | Default | |
|---|---|---|
| `format` | `"TODO:"` | what a comment must not match |

### too-few-branches-for-switch

A `switch` with very few branches should be an `if`.

| Option | Default | |
|---|---|---|
| `minimum-number-case-for-a-switch` | `3` | the fewest labels a `switch` should have |

### too-many-fields

Classes should not have too many fields.

| Option | Default | |
|---|---|---|
| `maxfields` | `15` | the most field declarations a class may have, not counting `static` or `final` ones |

### too-many-methods

Classes should not have too many methods.

| Option | Default | |
|---|---|---|
| `maxmethods` | `10` | the most methods a class or interface may have, not counting getters and setters |

### too-many-static-imports

Files should not have too many static imports.

| Option | Default | |
|---|---|---|
| `maximum-static-imports` | `4` | the most static imports a file may have |

### trailing-comment

Comments should not follow code on its line.

| Option | Default | |
|---|---|---|
| `format` | `'^[\s});]*$'` | what may come before a comment on its line |
| `legal-comment` | `""` | the text of comments that may follow code; comments of several lines are not looked at |

### type-body-padding

The body of a type should start and end with a blank line.

| Option | Default | |
|---|---|---|
| `allow-empty` | `true` | whether a body with nothing in it can do without |
| `at-start-of-body` | `true` | whether a blank line is needed after the `{` |
| `at-end-of-body` | `true` | whether a blank line is needed before the `}` |
| `skip-inner` | `true` | whether to leave alone the types that are members of others |
| `skip-local` | `true` | whether to leave alone the types that are declared in a block of code |
| `tokens` | `["class", "interface", "enum", "record", "annotation"]` | the kinds of types to check |

### type-name

Classes, interfaces, enums, records and annotation types should be named in upper camel case.

| Option | Default | |
|---|---|---|
| `format` | `"^[A-Z][a-zA-Z0-9]*$"` | what the name must match |
| `apply-to-public` | `true` | whether public ones are checked |
| `apply-to-protected` | `true` | whether protected ones are checked |
| `apply-to-package` | `true` | whether ones without an access modifier are checked |
| `apply-to-private` | `true` | whether private ones are checked |
| `tokens` | `["class", "interface", "enum", "annotation", "record"]` | the kinds of type that are checked |

### type-name-mismatch

A top-level type should be in a file of its name.

### type-parameter-naming-conventions

Type parameters should be named with one capital letter.

| Option | Default | |
|---|---|---|
| `type-parameter-name-pattern` | `"^[A-Z]$"` | what a type parameter's name must match |

### typecast-paren-pad

The parentheses of a cast should not be padded with whitespace.

| Option | Default | |
|---|---|---|
| `option` | `"nospace"` | `nospace` for no whitespace, `space` for some |

### uncommented-empty-constructor

Empty constructors should have a comment saying why they are there.

### uncommented-empty-method-body

Empty methods should have a comment saying why they are empty.

### uncommented-main

Classes should not have a `main` method unless they are meant to be run.

| Option | Default | |
|---|---|---|
| `excluded-classes` | `"^$"` | the full names of the classes that may have a `main` method |

### unconditional-if-statement

`if` conditions should not be `true` or `false`.

### unit-test-assertions-should-include-message

Test assertions should have a message that says what they check.

### unit-test-contains-too-many-asserts

A test should not make too many assertions.

| Option | Default | |
|---|---|---|
| `maximum-asserts` | `1` | the most assertions a test may make |
| `extra-assert-method-names` | `[]` | the names of more methods that assert |

### unit-test-should-include-assert

A test should make an assertion.

| Option | Default | |
|---|---|---|
| `extra-assert-method-names` | `[]` | the names of more methods that assert |

### unit-test-should-use-after-annotation

A `tearDown` method should be annotated to run after the tests.

### unit-test-should-use-before-annotation

A `setUp` method should be annotated to run before the tests.

### unit-test-should-use-test-annotation

A test method should be annotated as one.

| Option | Default | |
|---|---|---|
| `test-class-pattern` | `"Test"` | a regex that the name of a test class contains |

### unnecessary-annotation-value-element

An annotation's only element should not be named when it is `value`.

### unnecessary-block

A nested block should be needed for the scope of what it declares.

### unnecessary-boolean-assertion

An assertion should not assert a boolean literal.

### unnecessary-boxing

Boxing and unboxing that the compiler does by itself should be left to it.

### unnecessary-case-change

Compare with `equalsIgnoreCase`, not by changing the case first.

### unnecessary-cast

Casts that the compiler does not need should be left out.

### unnecessary-constructor

A constructor identical to the default one should be left out.

| Option | Default | |
|---|---|---|
| `ignored-annotations` | `["javax.inject.Inject", "com.google.inject.Inject", "org.springframework.beans.factory.annotation.Autowired"]` | annotations that give a constructor a purpose |

### unnecessary-conversion-temporary

A number should be made a string without a wrapper object in between.

### unnecessary-fully-qualified-name

A name should not be qualified with what is already in scope.

| Option | Default | |
|---|---|---|
| `report-static-methods` | `true` | whether a call of a static method that is in scope is reported |
| `report-static-fields` | `true` | whether a use of a static field that is in scope is reported |

### unnecessary-fully-qualified-type

Types should be imported, not written with their package.

### unnecessary-import

Imports that are unused, repeated or of what is in scope anyway should be removed.

### unnecessary-interface-declaration

A class should not name an interface that another of its supertypes has.

### unnecessary-modifier

Modifiers that the place of a declaration implies should be left out.

### unnecessary-null-check-with-instance-of

`x != null && x instanceof T` does not need the test for `null`.

### unnecessary-parentheses

Parentheses that change nothing should be removed.

| Option | Default | |
|---|---|---|
| `tokens` | `["expr", "ident", "num-double", "num-float", "num-int", "num-long", "string-literal", "literal-null", "literal-false", "literal-true", "assign", "band-assign", "bor-assign", "bsr-assign", "bxor-assign", "div-assign", "minus-assign", "mod-assign", "plus-assign", "sl-assign", "sr-assign", "star-assign", "lambda", "text-block-literal-begin", "land", "lor", "literal-instanceof", "gt", "lt", "ge", "le", "equal", "not-equal", "unary-minus", "unary-plus", "inc", "dec", "lnot", "bnot", "post-inc", "post-dec", "dot", "index-op", "typecast"]` | what parentheses are looked for around, by Checkstyle's names for tokens in lower case: `expr` (a whole expression), `ident`, the literals, the assignment operators (their right-hand sides), `lambda`, and the operators whose expressions need none as operands; `dot`, `index-op` and `typecast` are a member, an element and a cast; `bor`, `band`, `bxor` and `question` are four more |

### unnecessary-permits-clause

`permits` is not needed when every permitted type is in the same file.

### unnecessary-return

A `return` at the end of a method that returns nothing should be left out.

### unnecessary-semicolon

Semicolons that end nothing should be removed.

### unnecessary-semicolon-after-outer-type-declaration

Top-level types need no semicolon after them.

| Option | Default | |
|---|---|---|
| `tokens` | `["class", "interface", "enum", "annotation", "record"]` | the kinds of type a semicolon is looked for after |

### unnecessary-semicolon-after-type-member-declaration

Members of a type need no semicolon after them.

| Option | Default | |
|---|---|---|
| `tokens` | `["class", "interface", "enum", "annotation", "record", "variable", "annotation-field", "static-init", "instance-init", "constructor", "compact-constructor", "method", "enum-constant"]` | the kinds of member a semicolon is looked for after; one that starts the body of a type goes by the type, one after an enum's constants by `enum-constant` |

### unnecessary-semicolon-in-enumeration

An enum with only constants needs no semicolon after them.

### unnecessary-semicolon-in-try-with-resources

The last resource of a `try` needs no semicolon after it.

| Option | Default | |
|---|---|---|
| `allow-when-no-brace-after-semicolon` | `true` | whether the semicolon may stay when the closing parenthesis is on a later line |

### unnecessary-type-arguments-with-record-pattern

A record pattern does not need type arguments.

### unnecessary-varargs-array-creation

Arguments for a varargs method should not be put in an array first.

### unsynchronized-static-formatter

A `java.text` formatter in a static field should be used inside `synchronized`.

| Option | Default | |
|---|---|---|
| `allow-method-level-synchronization` | `false` | accept the use of a formatter in a method that is `static synchronized` |

### unused-assignment

A value given to a variable should be read before it is overwritten.

| Option | Default | |
|---|---|---|
| `check-unused-prefix-increment` | `false` | report `++x` too where only the value of the expression is used |
| `report-unused-variables` | `false` | report variables and parameters that are never used at all, too |

### unused-catch-parameter-should-be-unnamed

A `catch` parameter that is not used should be named `_`.

### unused-formal-parameter

Parameters should be used.

| Option | Default | |
|---|---|---|
| `check-all` | `false` | look at methods and constructors that are not private too |

### unused-imports

Imports that nothing uses should be removed.

| Option | Default | |
|---|---|---|
| `process-javadoc` | `true` | whether a reference in a Javadoc comment counts as a use |

### unused-label

A label should have a `break` or `continue` that jumps to it.

### unused-lambda-parameter-should-be-unnamed

A lambda parameter that is not used should be named `_`.

### unused-local-variable

Local variables should be used.

| Option | Default | |
|---|---|---|
| `ignored-names` | `"^(ignored\|unused)"` | names that say a variable is not meant to be used, by a pattern found in them |
| `allow-unnamed-variables` | `true` | whether a variable named `_` may go unused |
| `respect-suppress-warnings` | `true` | whether `@SuppressWarnings("unused")`, on the variable or around it, excuses it |
| `check-resources` | `true` | whether the resources of a `try` are checked |
| `compound-assignment-is-use` | `false` | whether `x += 1` uses `x`, as it does not by itself |

### unused-null-check-in-equals

`equals` should be called on the object that was checked for null.

### unused-private-field

Private fields should be used.

| Option | Default | |
|---|---|---|
| `ignored-field-names` | `["serialVersionUID", "serialPersistentFields"]` | names of fields that are used without being read |
| `report-for-annotations` | `[]` | annotations, by qualified name, that do not excuse a field or the fields of a class |

### unused-private-field-checkstyle

Private fields should be read or written somewhere.

| Option | Default | |
|---|---|---|
| `ignore-annotation-canonical-names` | `["java.io.Serial"]` | annotations, by qualified name, of fields that are used some other way |
| `ignored-field-pattern` | `"^serialVersionUID$"` | fields with a matching name are not reported |

### unused-private-method

Private methods should be called.

| Option | Default | |
|---|---|---|
| `ignored-annotations` | `["java.lang.Deprecated", "jakarta.annotation.PostConstruct", "jakarta.annotation.PreDestroy", "javax.annotation.PostConstruct", "javax.annotation.PreDestroy", "lombok.EqualsAndHashCode.Include"]` | annotations, by qualified name, of methods that are called some other way |

### unused-return-value

The result of a method that is called for its result should be used.

### unused-try-resource-should-be-unnamed

A `try` resource that is not used should be named `_`.

### upper-ell

Long literals should use an upper-case `L` suffix.

### use-arrays-as-list

Use `Arrays.asList`, not a loop, to make a list of an array.

### use-collection-is-empty

Ask a collection whether it is empty with `isEmpty()`, not `size()`.

### use-concurrent-hash-map

A `Map` that threads share should be a `ConcurrentHashMap`.

### use-correct-exception-logging

Exceptions should be logged as the second argument, not as the message.

### use-diamond-operator

Type arguments of `new` that can be inferred should be left out with `<>`.

### use-enhanced-switch

A `switch` that never falls through should be written with `->`.

### use-enum-collections

Sets and maps of enum constants should be an `EnumSet` or `EnumMap`.

### use-equals-to-compare-strings

Strings should be compared with `equals`, not `==` or `!=`.

### use-explicit-types

A local variable should have its type written out rather than `var`.

| Option | Default | |
|---|---|---|
| `allow-literals` | `false` | allow `var` for a variable that is given a literal: `var name = "x";` |
| `allow-ctors` | `false` | allow `var` for a variable that is given a new object: `var names = new Names();` |
| `allow-casts` | `false` | allow `var` for a variable that is given a cast: `var name = (String) value;` |
| `allow-loop-variable` | `false` | allow `var` for the variable of a `for (var name : names)` |
| `allow-long-type-names` | `0` | allow `var` for a type whose name, type arguments included, has at least this many characters; 0 for none |

### use-index-of-char

`indexOf` should be given a `char` when looking for one character.

### use-io-streams-with-apache-commons-file-item

Uploaded files should be read as a stream, not into memory.

### use-locale-with-case-conversions

`toLowerCase()` and `toUpperCase()` should be given a `Locale`.

### use-notify-all-instead-of-notify

Wake waiting threads with `notifyAll()`, not `notify()`.

### use-proper-class-loader

Use the thread's context class loader, not a class's own.

### use-short-array-initializer

An array variable should be initialized with `{…}`, without `new T[]`.

### use-standard-charsets

Use the constants of `StandardCharsets`, not charset names.

### use-string-buffer-for-string-appends

A string built up with `+=` should be a `StringBuilder`.

### use-string-buffer-length

The length of a string builder should be asked of the builder, not of its `toString()`.

### use-try-with-resources

Resources should be closed by a `try` with resources, not in a `finally`.

| Option | Default | |
|---|---|---|
| `close-methods` | `["close", "closeQuietly"]` | names of methods that close the object they are called on, or an argument |

### use-underscores-in-numeric-literals

Long decimal literals should group their digits in threes with underscores.

| Option | Default | |
|---|---|---|
| `acceptable-decimal-length` | `4` | how many digits a decimal literal may have without underscores |

### use-varargs

A last parameter that is an array should be declared as varargs.

### useless-overriding-method

A method should do more than call the method it overrides.

### useless-parentheses

Parentheses that change nothing and clarify nothing should be removed.

| Option | Default | |
|---|---|---|
| `ignore-clarifying` | `true` | allow parentheses that separate operators of different precedence |
| `ignore-balancing` | `true` | allow parentheses that balance a necessary pair on the other side of `==` or `!=` |

### useless-qualified-this

`this` should not be qualified with the class it is already in.

### useless-string-value-of

`String.valueOf` is not needed on an operand of a string concatenation.

### variable-can-be-inlined

A variable should not be declared only to be returned or thrown at once.

### variable-declaration-usage-distance

Local variables should be declared close to where they are first used.

| Option | Default | |
|---|---|---|
| `allowed-distance` | `3` | the greatest distance that is not reported, in statements |
| `ignore-variable-pattern` | `"^$"` | variables with a matching name are not checked |
| `validate-between-scopes` | `false` | also count the statements of the block a variable is first used in, where that is inside another |
| `ignore-final` | `true` | do not check `final` variables |

### variable-declaration-usage-distance-pmd

Local variables should be declared close to where they are first used, as PMD counts.

| Option | Default | |
|---|---|---|
| `max-distance` | `7` | the greatest distance that is not reported, in statements |

### visibility-modifier

Fields should be private unless they are `static final`.

| Option | Default | |
|---|---|---|
| `package-allowed` | `false` | allow package-private fields |
| `protected-allowed` | `false` | allow protected fields |
| `public-member-pattern` | `"^serialVersionUID$"` | names of fields that may be public |
| `allow-public-final-fields` | `false` | allow fields that are `final`, public ones included |
| `allow-public-immutable-fields` | `false` | allow `final` fields of a final class or an enum whose type is a primitive or one of `immutable-class-canonical-names` |
| `immutable-class-canonical-names` | `["java.io.File", "java.lang.Boolean", "java.lang.Byte", "java.lang.Character", "java.lang.Double", "java.lang.Float", "java.lang.Integer", "java.lang.Long", "java.lang.Short", "java.lang.StackTraceElement", "java.lang.String", "java.math.BigDecimal", "java.math.BigInteger", "java.net.Inet4Address", "java.net.Inet6Address", "java.net.InetSocketAddress", "java.net.URI", "java.net.URL", "java.util.Locale", "java.util.UUID"]` | fully qualified classes whose objects cannot change, for `allow-public-immutable-fields` |
| `ignore-annotations` | `["com.google.common.annotations.VisibleForTesting", "org.junit.Rule", "org.junit.ClassRule"]` | fully qualified annotations whose fields may have any visibility |

### when-should-be-used

A `case` that is one `if` should have its condition after `when`.

### while-loop-with-literal-boolean

A loop on a constant condition should be `while (true)` or not a loop.

### whitespace-after

Commas, semicolons, casts and keywords should be followed by whitespace.

| Option | Default | |
|---|---|---|
| `tokens` | `["comma", "semi", "typecast", "literal-if", "literal-else", "literal-while", "literal-do", "literal-for", "literal-finally", "literal-return", "literal-yield", "literal-catch", "do-while", "ellipsis", "literal-switch", "literal-synchronized", "literal-try", "literal-case", "lambda", "literal-when"]` | the tokens to check, by Checkstyle's names in lower case; a `typecast` is checked after its `)`. `annotations` and `single-line-comment` can be added |

### whitespace-around

Operators, braces and keywords should be surrounded by whitespace.

| Option | Default | |
|---|---|---|
| `allow-empty-catches` | `false` | accept `{}` as the body of a `catch` |
| `allow-empty-constructors` | `false` | accept `{}` as the body of a constructor |
| `allow-empty-lambdas` | `false` | accept `{}` as the body of a lambda |
| `allow-empty-loops` | `false` | accept `{}` as the body of a loop |
| `allow-empty-methods` | `false` | accept `{}` as the body of a method |
| `allow-empty-switch-block-statements` | `false` | accept `{}` as the body of a `case` |
| `allow-empty-types` | `false` | accept `{}` as the body of a class, interface, enum, record or annotation, and of a `switch` |
| `ignore-enhanced-for-colon` | `true` | leave the colon of `for (x : xs)` alone |
| `tokens` | `["assign", "band", "band-assign", "bor", "bor-assign", "bsr", "bsr-assign", "bxor", "bxor-assign", "colon", "div", "div-assign", "do-while", "equal", "ge", "gt", "lambda", "land", "lcurly", "le", "literal-catch", "literal-do", "literal-else", "literal-finally", "literal-for", "literal-if", "literal-return", "literal-switch", "literal-synchronized", "literal-try", "literal-while", "lor", "lt", "minus", "minus-assign", "mod", "mod-assign", "not-equal", "plus", "plus-assign", "question", "rcurly", "sl", "slist", "sl-assign", "sr", "sr-assign", "star", "star-assign", "literal-assert", "type-extension-and", "literal-when"]` | the tokens to check, by Checkstyle's names in lower case; `array-init`, `ellipsis`, `generic-start`, `generic-end` and `wildcard-type` are five more |

### whitespace-before-empty-body

The `{` of an empty body should be preceded by whitespace.

| Option | Default | |
|---|---|---|
| `tokens` | `["method-def", "ctor-def", "compact-ctor-def", "class-def", "interface-def", "record-def", "enum-def", "annotation-def", "literal-new", "literal-do", "literal-while", "literal-for", "literal-if", "literal-else", "static-init", "literal-try", "literal-catch", "literal-finally", "literal-synchronized", "literal-switch", "lambda"]` | whose bodies to check, by Checkstyle's names in lower case |

### write-tag

Javadoc comments should have a tag of the project's choice.

| Option | Default | |
|---|---|---|
| `tag` | `""` | the tag, with its `@` |
| `tag-format` | `""` | what the text of the tag should match |
| `tokens` | `["interface", "class", "enum", "annotation", "record"]` | the kinds of declarations to check; `annotation-field`, `compact-constructor`, `constructor`, `enum-constant` and `method` can be added |

### wrong-test-annotation

A test should use the annotations of the codebase's test framework.
