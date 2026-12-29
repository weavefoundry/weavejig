use weavejig_syntax::{
    SyntaxKind, SyntaxKind::*, SyntaxNode, SyntaxToken, child_node, child_token,
};

use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Edit, Rule, RuleMeta, ast};

/// The body of a type starts and ends with a blank line.
pub(crate) struct TypeBodyPadding;

static META: RuleMeta = RuleMeta::new(
    "type-body-padding",
    "the body of a type should start and end with a blank line",
)
.checkstyle("TypeBodyPadding")
.opt_in()
.fixable()
.options(&[
    OptionSpec {
        name: "allow-empty",
        default: OptionDefault::Bool(true),
        help: "whether a body with nothing in it can do without",
    },
    OptionSpec {
        name: "at-start-of-body",
        default: OptionDefault::Bool(true),
        help: "whether a blank line is needed after the `{`",
    },
    OptionSpec {
        name: "at-end-of-body",
        default: OptionDefault::Bool(true),
        help: "whether a blank line is needed before the `}`",
    },
    OptionSpec {
        name: "skip-inner",
        default: OptionDefault::Bool(true),
        help: "whether to leave alone the types that are members of others",
    },
    OptionSpec {
        name: "skip-local",
        default: OptionDefault::Bool(true),
        help: "whether to leave alone the types that are declared in a block of code",
    },
    OptionSpec {
        name: "tokens",
        default: OptionDefault::List(&["class", "interface", "enum", "record", "annotation"]),
        help: "the kinds of types to check",
    },
]);

/// Whether a line of the file is there and blank.
pub(super) fn is_blank(ctx: &Context<'_>, line: u32) -> bool {
    (1..=ctx.line_count()).contains(&line) && ctx.line_text(line).trim().is_empty()
}

/// The line terminator the file uses.
pub(super) fn line_ending(ctx: &Context<'_>) -> &'static str {
    if ctx.text.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    }
}

fn missing(brace: &SyntaxToken, place: &str, edit: Option<Edit>) -> Diagnostic {
    let diagnostic = Diagnostic::new(
        &META,
        brace.text_range(),
        format!("a blank line is missing {place} `{}`", brace.text()),
    );
    match edit {
        Some(edit) => diagnostic.with_fix("add a blank line", vec![edit]),
        None => diagnostic,
    }
}

impl Rule for TypeBodyPadding {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        ast::TYPE_DECLS
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let Some(body) = child_node(node, CLASS_BODY) else {
            return;
        };
        let (Some(open), Some(close)) = (child_token(&body, L_BRACE), child_token(&body, R_BRACE))
        else {
            return;
        };
        let is_skipped = match node.parent().map(|parent| parent.kind()) {
            Some(COMPILATION_UNIT) | None => false,
            Some(CLASS_BODY) => ctx.options.bool("skip-inner"),
            Some(_) => ctx.options.bool("skip-local"),
        };
        let is_empty = body.children().next().is_none();
        if is_skipped
            || is_empty && ctx.options.bool("allow-empty")
            || !ast::in_tokens(ctx.options.list("tokens"), node)
        {
            return;
        }
        let newline = line_ending(ctx);
        let first = ctx.line_of(&open);
        if ctx.options.bool("at-start-of-body") && !is_blank(ctx, first + 1) {
            // With code after the brace there is no line to break after it.
            let end = ctx.line_range(first).end();
            let is_last = end == open.text_range().end();
            let edit = is_last.then(|| Edit::insert(end, newline));
            out.push(missing(&open, "after", edit));
        }
        let last = ctx.line_of(&close);
        if ctx.options.bool("at-end-of-body") && !is_blank(ctx, last - 1) {
            let start = ctx.line_range(last).start();
            let is_first = ctx.line_text(last).trim_start().starts_with('}');
            let edit = is_first.then(|| Edit::insert(start, newline));
            out.push(missing(&close, "before", edit));
        }
    }
}
