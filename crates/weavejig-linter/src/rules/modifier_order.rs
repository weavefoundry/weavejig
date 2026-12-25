use weavejig_syntax::{
    SyntaxKind, SyntaxKind::*, SyntaxNode, TextRange, child_node, child_token, significant_children,
};

use crate::{ast, classes};

use super::annotation_style::choice;
use crate::options::{OptionDefault, OptionSpec};
use crate::{Context, Diagnostic, Edit, Fix, Rule, RuleMeta};

/// Modifiers should appear in the order the Java Language Specification
/// suggests, with annotations before all keywords.
///
/// `modifier-order-pmd` is PMD's version, which draws other lines around
/// annotations.
pub(crate) struct ModifierOrder;

static META: RuleMeta = RuleMeta::new(
    "modifier-order",
    "modifiers should follow the order suggested by the JLS",
)
.checkstyle("ModifierOrder")
.fixable()
.options(&[OptionSpec {
    name: "modifiers-order",
    default: OptionDefault::List(&[
        "public",
        "protected",
        "private",
        "abstract",
        "default",
        "static",
        "sealed",
        "non-sealed",
        "final",
        "transient",
        "volatile",
        "synchronized",
        "native",
        "strictfp",
    ]),
    help: "the order modifiers should be written in",
}]);

struct Modifier {
    /// The keyword, or `None` for an annotation.
    keyword: Option<String>,
    range: TextRange,
}

fn modifiers(node: &SyntaxNode) -> Vec<Modifier> {
    let mut out: Vec<Modifier> = Vec::new();
    for element in significant_children(node) {
        let range = element.text_range();
        match element.as_token() {
            None => out.push(Modifier {
                keyword: None,
                range,
            }),
            // `non-sealed` is three tokens: `non`, `-`, `sealed`.
            Some(token) if token.kind() == MINUS => {}
            Some(token) => match out.last_mut() {
                Some(Modifier {
                    keyword: Some(last),
                    range: last_range,
                }) if last == "non" && token.text() == "sealed" => {
                    *last = "non-sealed".to_string();
                    *last_range = last_range.cover(range);
                }
                _ => out.push(Modifier {
                    keyword: Some(token.text().to_string()),
                    range,
                }),
            },
        }
    }
    out
}

/// The keywords in the order `rank` gives them, and the edits that put each
/// in its place.
fn reordered(keywords: &[&Modifier], rank: impl Fn(&str) -> usize) -> (Vec<String>, Vec<Edit>) {
    let text = |m: &Modifier| m.keyword.clone().unwrap_or_default();
    let mut sorted: Vec<String> = keywords.iter().map(|m| text(m)).collect();
    sorted.sort_by_key(|keyword| rank(keyword.as_ref()));
    let edits = keywords
        .iter()
        .zip(&sorted)
        .filter(|(modifier, keyword)| text(modifier) != **keyword)
        .map(|(modifier, keyword)| Edit::replace(modifier.range, keyword.clone()))
        .collect();
    (sorted, edits)
}

impl Rule for ModifierOrder {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[MODIFIERS]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let order = ctx.options.list("modifiers-order");
        let rank = |keyword: &str| {
            order
                .iter()
                .position(|known| known == keyword)
                .unwrap_or(order.len())
        };
        let all = modifiers(node);
        // Leading annotations are in the right place.
        let leading = all.iter().take_while(|m| m.keyword.is_none()).count();
        let rest = &all[leading..];

        // An annotation after a keyword is out of place, unless it may be a
        // type annotation: on a variable, parameter or constructor, or on a
        // method that returns something (`public @Nullable String f()`).
        let may_annotate_type = match node.parent() {
            Some(owner) => match owner.kind() {
                METHOD_DECL => {
                    ast::declared_type(&owner).is_some_and(|ty| child_token(&ty, VOID_KW).is_none())
                }
                kind => !kind.is_type_decl(),
            },
            None => true,
        };
        let misplaced = (!may_annotate_type)
            .then(|| rest.iter().position(|m| m.keyword.is_none()))
            .flatten();

        let text = |m: &Modifier| m.keyword.clone().unwrap_or_default();
        let keywords: Vec<(usize, &Modifier)> = rest
            .iter()
            .enumerate()
            .filter(|(_, m)| m.keyword.is_some())
            .collect();
        let offender = keywords
            .windows(2)
            .find(|pair| rank(&text(pair[0].1)) > rank(&text(pair[1].1)))
            .map(|pair| pair[1]);

        // Whichever comes first is reported.
        if let Some(annotation) = misplaced
            && offender.is_none_or(|(at, _)| annotation < at)
        {
            out.push(Diagnostic {
                rule: META.id,
                severity: crate::Severity::Warning,
                entry: 0,
                message: "annotation should come before all modifier keywords".to_string(),
                range: rest[annotation].range,
                fix: None,
            });
            return;
        }
        let Some((_, offender)) = offender else {
            return;
        };
        let keywords: Vec<&Modifier> = keywords.into_iter().map(|(_, m)| m).collect();

        let (sorted, edits) = reordered(&keywords, rank);
        out.push(Diagnostic {
            rule: META.id,
            severity: crate::Severity::Warning,
            entry: 0,
            message: format!(
                "`{}` is out of order; the JLS suggests `{}`",
                text(offender),
                sorted.join(" ")
            ),
            range: offender.range,
            fix: Some(Fix {
                description: "reorder the modifiers".to_string(),
                edits,
            }),
        });
    }
}

/// `modifier-order` as PMD has it. An annotation that belongs to the
/// declaration comes before the keywords; one that may belong to the type,
/// such as `@Nullable`, can also stand next to the type, but not among the
/// keywords.
pub(crate) struct ModifierOrderPmd;

static PMD_META: RuleMeta = RuleMeta::new(
    "modifier-order-pmd",
    "modifiers should follow the order suggested by the JLS, after the annotations",
)
.pmd("codestyle", "ModifierOrder")
.fixable()
.opt_in()
.options(&[OptionSpec {
    name: "type-annotations",
    default: OptionDefault::Str("anywhere"),
    help: "where type annotations go: `on-type`, next to the type; `on-decl`, before the keywords; or `anywhere`, for either",
}]);

/// The keywords in the order the JLS gives them.
const JLS_ORDER: [&str; 14] = [
    "public",
    "protected",
    "private",
    "abstract",
    "default",
    "static",
    "sealed",
    "non-sealed",
    "final",
    "transient",
    "volatile",
    "synchronized",
    "native",
    "strictfp",
];

/// What an annotation belongs to, as far as the file and the JDK tell.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Belongs {
    Declaration,
    Type,
    /// Declared elsewhere: it may be either.
    Unknown,
}

fn belongs(annotation: &SyntaxNode, ctx: &Context<'_>) -> Belongs {
    const JDK: [&str; 7] = [
        "java.lang.Deprecated",
        "java.lang.FunctionalInterface",
        "java.lang.Override",
        "java.lang.SafeVarargs",
        "java.lang.SuppressWarnings",
        "java.beans.ConstructorProperties",
        "java.beans.Transient",
    ];
    let name = ast::annotation_name(annotation);
    let refers_to = |known: &str| classes::refers_to(ctx.root, &name, known);
    if JDK.into_iter().any(refers_to)
        || refers_to("com.google.common.annotations.VisibleForTesting")
    {
        return Belongs::Declaration;
    }
    let Some(declared) = ctx
        .type_named(classes::simple_name(&name))
        .filter(|declared| declared.kind() == ANNOTATION_TYPE_DECL)
    else {
        return Belongs::Unknown;
    };
    // Without `TYPE_USE` among its targets, an annotation is not for types.
    let for_types = ast::annotations(declared).iter().any(|meta| {
        classes::simple_name(&ast::annotation_name(meta)) == "Target"
            && ast::compact(meta).contains("TYPE_USE")
    });
    if for_types {
        Belongs::Type
    } else {
        Belongs::Declaration
    }
}

/// Whether a declaration has a type that an annotation among its modifiers
/// could be for. A constructor's counts: it annotates what is constructed.
fn has_annotatable_type(declaration: &SyntaxNode) -> bool {
    match declaration.kind() {
        METHOD_DECL => {
            ast::declared_type(declaration).is_some_and(|ty| child_token(&ty, VOID_KW).is_none())
        }
        CONSTRUCTOR_DECL => child_node(declaration, PARAM_LIST).is_some(),
        kind => !kind.is_type_decl(),
    }
}

impl Rule for ModifierOrderPmd {
    fn meta(&self) -> &'static RuleMeta {
        &PMD_META
    }

    fn kinds(&self) -> &'static [SyntaxKind] {
        &[MODIFIERS]
    }

    fn check_node(&self, node: &SyntaxNode, ctx: &Context<'_>, out: &mut Vec<Diagnostic>) {
        let all = modifiers(node);
        // Most declarations have annotations, then keywords in order; only
        // what follows a keyword needs a closer look.
        if all.len() < 2 {
            return;
        }
        let place = choice(ctx, "type-annotations");
        let typed = node
            .parent()
            .is_some_and(|decl| has_annotatable_type(&decl));
        let belongs_to = |modifier: &Modifier| {
            node.children()
                .find(|child| child.text_range() == modifier.range)
                .map_or(Belongs::Unknown, |annotation| belongs(&annotation, ctx))
        };
        let rank = |keyword: &str| {
            JLS_ORDER
                .iter()
                .position(|known| *known == keyword)
                .unwrap_or(JLS_ORDER.len())
        };
        let mut after_keyword = false;
        for pair in all.windows(2) {
            let (first, second) = (&pair[0], &pair[1]);
            after_keyword |= first.keyword.is_some();
            let report =
                |at: &Modifier, message: String| Diagnostic::new(&PMD_META, at.range, message);
            let found = match (&first.keyword, &second.keyword) {
                (Some(one), Some(other)) => (rank(one) > rank(other)).then(|| {
                    let keywords: Vec<&Modifier> =
                        all.iter().filter(|m| m.keyword.is_some()).collect();
                    let (_, edits) = reordered(&keywords, rank);
                    report(first, format!("`{other}` should come before `{one}`"))
                        .with_fix("reorder the modifiers", edits)
                }),
                (Some(keyword), None) => {
                    let on_type = typed && belongs_to(second) != Belongs::Declaration;
                    (!on_type || place == "on-decl").then(|| {
                        report(
                            first,
                            format!("the annotation should come before `{keyword}`"),
                        )
                    })
                }
                (None, Some(keyword)) => {
                    let out_of_place = after_keyword
                        || place == "on-type" && typed && belongs_to(first) == Belongs::Type;
                    out_of_place.then(|| {
                        report(
                            first,
                            format!("the annotation should not come before `{keyword}`, but next to the type or before all keywords"),
                        )
                    })
                }
                (None, None) => None,
            };
            if let Some(found) = found {
                out.push(found);
                return;
            }
        }
    }
}
