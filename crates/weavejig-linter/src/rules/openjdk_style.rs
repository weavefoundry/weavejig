//! The rules about where the OpenJDK style guide breaks lines: in the
//! header of a type, between parameters, before `throws` and after
//! annotations.

use weavejig_syntax::{
    SyntaxKind, SyntaxKind::*, SyntaxNode, SyntaxToken, child_node, child_token, first_token,
    last_token, prev_significant_token,
};

use crate::layout::Cs;
use crate::options::{OptionDefault, OptionSpec};
use crate::rules::annotation_location::{annotated, leading_annotations};
use crate::rules::util::expanded_width;
use crate::{Context, Diagnostic, Rule, RuleMeta, ast};

/// How far a continued line is indented.
const CONTINUATION: usize = 8;

const TAB_WIDTH: OptionSpec = OptionSpec {
    name: "tab-width",
    default: OptionDefault::Int(8),
    help: "how many columns a tab character takes",
};

/// The line a token ends on.
fn end_line(token: &SyntaxToken, ctx: &Context<'_>) -> u32 {
    ctx.line(token.text_range().end())
}

/// The token before `token`, if it ends on another line: `token` then
/// starts a line, a comment before it aside.
fn starts_line(token: &SyntaxToken, ctx: &Context<'_>) -> bool {
    prev_significant_token(token).is_none_or(|before| end_line(&before, ctx) != ctx.line_of(token))
}

/// What is in a line before a token.
fn before<'a>(token: &SyntaxToken, ctx: &Context<'a>) -> &'a str {
    let line = ctx.line_text(ctx.line_of(token));
    let end = line
        .char_indices()
        .nth(characters_before(token, ctx))
        .map_or(line.len(), |(at, _)| at);
    &line[..end]
}

/// How many characters are in a line before a token.
fn characters_before(token: &SyntaxToken, ctx: &Context<'_>) -> usize {
    ctx.column(token.text_range().start()) as usize - 1
}

/// The columns before a token, which is not the same if there are tabs.
fn width_before(token: &SyntaxToken, ctx: &Context<'_>) -> usize {
    let tab_width = usize::try_from(ctx.options.int("tab-width")).unwrap_or(0);
    expanded_width(before(token, ctx), tab_width)
}

/// The header of a type is on one line if it fits in 80 columns, and else
/// `extends` and `implements` each start a line.
///
/// The second is asked of a clause whose types are on more than one line,
/// and of an `implements` that follows an `extends` with a line of its own.
/// A line break within type parameters, type arguments or the components of
/// a record asks for nothing more.
pub(crate) struct ClassHeaderWrapOpenjdk;

static HEADER_META: RuleMeta = RuleMeta::new(
    "class-header-wrap-openjdk",
    "the header of a type should only be wrapped if needed, before `extends` and `implements`",
)
.checkstyle("ClassHeaderWrapOpenjdk")
.opt_in();

/// How wide the header of a type may be on one line, with its `{`.
const HEADER_WIDTH: usize = 80;

/// How wide the lines from one to another are when joined to one.
fn joined_width(ctx: &Context<'_>, first: &SyntaxToken, open: &SyntaxToken) -> usize {
    let mut width = 0;
    for line in ctx.line_of(first)..=ctx.line_of(open) {
        let text = if line == ctx.line_of(open) {
            // `before` has all of the line up to the brace.
            format!("{}{{", before(open, ctx))
        } else {
            ctx.line_text(line).to_string()
        };
        let text = match width {
            // The first line keeps its indentation.
            0 => text.trim_end(),
            _ => text.trim(),
        };
        if !text.is_empty() {
            width += text.chars().count() + usize::from(width > 0);
        }
    }
    width
}

impl Rule for ClassHeaderWrapOpenjdk {
    fn meta(&self) -> &'static RuleMeta {
        &HEADER_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[CLASS_DECL, INTERFACE_DECL, ENUM_DECL, RECORD_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        // `class`, `record` and so on.
        let keyword = ast::tokens(node).find(|token| !token.kind().is_trivia());
        let open = child_node(node, CLASS_BODY).and_then(|body| child_token(&body, L_BRACE));
        let (Some(keyword), Some(open)) = (keyword, open) else {
            return;
        };
        let line = ctx.line_of(&keyword);
        if prev_significant_token(&open).is_none_or(|last| end_line(&last, ctx) == line) {
            return;
        }
        let mut is_wrapped = false;
        for clause in node.children() {
            if !matches!(clause.kind(), EXTENDS_CLAUSE | IMPLEMENTS_CLAUSE) {
                continue;
            }
            let Some(word) = first_token(&clause) else {
                continue;
            };
            let own_line = starts_line(&word, ctx);
            let mut types = clause.children().map(|ty| ctx.first_line(&ty));
            let is_list_wrapped = types
                .next()
                .is_some_and(|first| types.any(|line| line != first));
            if !own_line && (is_wrapped || is_list_wrapped) {
                out.push(Diagnostic::new(
                    &HEADER_META,
                    word.text_range(),
                    format!(
                        "`{}` should be on a line of its own, as the header is wrapped",
                        word.text()
                    ),
                ));
                return;
            }
            is_wrapped = own_line;
        }
        if joined_width(ctx, &keyword, &open) <= HEADER_WIDTH {
            out.push(Diagnostic::new(
                &HEADER_META,
                keyword.text_range(),
                format!("the header fits on one line of {HEADER_WIDTH} columns"),
            ));
        }
    }
}

/// The parameters of a method that are on more than one line are either
/// listed under each other, one to a line, or continue on lines indented
/// by eight columns.
pub(crate) struct OpenjdkMethodParameterAlignment;

static PARAMETERS_META: RuleMeta = RuleMeta::new(
    "openjdk-method-parameter-alignment",
    "wrapped parameters should be aligned one to a line or indented by eight columns",
)
.checkstyle("OpenjdkMethodParameterAlignment")
.opt_in()
.options(&[TAB_WIDTH]);

/// What stands for a parameter where it is asked how far it is indented:
/// the comma before it, in a list whose lines start with commas.
fn leading_token(parameter: &SyntaxToken, ctx: &Context<'_>) -> SyntaxToken {
    prev_significant_token(parameter)
        .filter(|comma| {
            comma.kind() == COMMA
                && ctx.line_of(comma) == ctx.line_of(parameter)
                && starts_line(comma, ctx)
        })
        .unwrap_or_else(|| parameter.clone())
}

impl Rule for OpenjdkMethodParameterAlignment {
    fn meta(&self) -> &'static RuleMeta {
        &PARAMETERS_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL, CONSTRUCTOR_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let params = ast::params(node);
        let starts: Vec<SyntaxToken> = params.iter().filter_map(first_token).collect();
        let (Some(first), Some(last)) = (starts.first(), starts.last()) else {
            return;
        };
        if ctx.line_of(first) == ctx.line_of(last) {
            return;
        }
        let (Some(name), Some(declaration)) = (ast::name(node), first_token(node)) else {
            return;
        };
        let columns: Vec<usize> = starts[1..]
            .iter()
            .map(|start| leading_token(start, ctx))
            .filter(|start| starts_line(start, ctx))
            .map(|start| width_before(&start, ctx))
            .collect();
        let continued = width_before(&declaration, ctx) + CONTINUATION;
        if !columns.is_empty() && columns.iter().all(|column| *column == continued) {
            return;
        }
        let listed = width_before(first, ctx);
        let message = if columns.iter().any(|column| *column != listed) {
            "the parameters should be aligned, or indented by eight columns"
        } else if params
            .windows(2)
            .any(|pair| ctx.last_line(&pair[0]) == ctx.first_line(&pair[1]))
        {
            "parameters that are aligned should each have a line of their own"
        } else {
            return;
        };
        out.push(Diagnostic::new(
            &PARAMETERS_META,
            name.text_range(),
            message,
        ));
    }
}

/// The `throws` of a method whose parameter list is on more than one line
/// starts a line, indented by eight columns more than the method or than
/// the line before, and not just as far as that line. A tab counts as one,
/// as it does for Checkstyle.
pub(crate) struct OpenjdkMethodThrowsAlignment;

static THROWS_META: RuleMeta = RuleMeta::new(
    "openjdk-method-throws-alignment",
    "`throws` after wrapped parameters should start a line, indented by eight columns",
)
.checkstyle("OpenjdkMethodThrowsAlignment")
.opt_in();

impl Rule for OpenjdkMethodThrowsAlignment {
    fn meta(&self) -> &'static RuleMeta {
        &THROWS_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[METHOD_DECL, CONSTRUCTOR_DECL]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(throws) = child_node(node, THROWS_CLAUSE)
            .as_ref()
            .and_then(first_token)
        else {
            return;
        };
        let Some((open, close)) = child_node(node, PARAM_LIST)
            .as_ref()
            .and_then(|list| first_token(list).zip(last_token(list)))
        else {
            return;
        };
        let line = ctx.line_of(&throws);
        if ctx.line_of(&open) == ctx.line_of(&close) {
            return;
        }
        let message = if line == ctx.line_of(&close) {
            "`throws` should be on a line of its own, as the parameters are wrapped"
        } else {
            // A line before that is blank is not indented.
            let above = ctx.line_text(line - 1);
            let above = match above.trim_start() {
                "" => 0,
                text => above.chars().count() - text.chars().count(),
            };
            let method = first_token(node).map_or(0, |first| characters_before(&first, ctx));
            let indent = characters_before(&throws, ctx);
            if indent != above
                && [method, above]
                    .map(|from| from + CONTINUATION)
                    .contains(&indent)
            {
                return;
            }
            "`throws` should be indented by eight columns from the method or the line before"
        };
        out.push(Diagnostic::new(&THROWS_META, throws.text_range(), message));
    }
}

/// The annotations of a declaration are all on one line or each on a line
/// of their own, and on lines before the declaration: unless all of it,
/// its body too, is on the same line as they are.
///
/// As for [`super::annotation_location::AnnotationLocation`], only those
/// before the first modifier are looked at.
pub(crate) struct OpenjdkAnnotationLocation;

static ANNOTATIONS_META: RuleMeta = RuleMeta::new(
    "openjdk-annotation-location",
    "annotations should be above what they annotate, on one line or each on its own",
)
.checkstyle("OpenjdkAnnotationLocation")
.opt_in()
.options(&[OptionSpec {
    name: "tokens",
    default: OptionDefault::List(&[
        "class-def",
        "interface-def",
        "package-def",
        "enum-constant-def",
        "enum-def",
        "method-def",
        "ctor-def",
        "variable-def",
        "annotation-def",
        "annotation-field-def",
        "record-def",
        "compact-ctor-def",
        "module-def",
    ]),
    help: "the declarations to check, by Checkstyle's names in lower case",
}]);

impl Rule for OpenjdkAnnotationLocation {
    fn meta(&self) -> &'static RuleMeta {
        &ANNOTATIONS_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        SyntaxKind::NODES
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let kind = match node.kind() {
            LOCAL_VAR_DECL => Cs::VariableDef,
            MODULE_DECL => Cs::ModuleDef,
            _ => match annotated(node) {
                Some(kind) => kind,
                None => return,
            },
        };
        if !ctx.checks(kind) {
            return;
        }
        let annotations = leading_annotations(node);
        let Some((_, target)) = annotations.last() else {
            return;
        };
        let lines: Vec<u32> = annotations
            .iter()
            .map(|(annotation, _)| ctx.first_line(annotation))
            .collect();
        let (first, last) = (lines[0], lines[lines.len() - 1]);
        let line = ctx.line_of(target);
        let message = if line == last && (first != last || ctx.last_line(node) != line) {
            "the annotations should be on lines before the declaration"
        } else if first != last && lines.windows(2).any(|pair| pair[0] == pair[1]) {
            "the annotations should be on one line, or each on a line of its own"
        } else {
            return;
        };
        out.push(Diagnostic::new(
            &ANNOTATIONS_META,
            target.text_range(),
            message,
        ));
    }
}
