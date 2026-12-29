//! Chains of field accesses and calls, `a.b(c).d[i].e()`.

use weavejig_syntax::{
    NodeOrToken, SyntaxElement, SyntaxKind, SyntaxKind::*, SyntaxNode, child_node, first_token,
    significant_children,
};

use super::{Formatter, LambdaPlace, first_of, is_block_lambda};
use crate::comments::Comment;
use crate::doc::{Doc, Tag, concat, group, indent, indent_if, tagged_group, tagged_group_if};
use crate::width::width;

impl Formatter<'_> {
    /// A chain of field accesses and calls, `a.b(c).d[i].e()`.
    ///
    /// Its first links may form a head, which stays on one line for as long
    /// as it fits. If the chain wraps, every link after the head takes a
    /// line of its own. The head runs up to the last `.stream()`, up to the
    /// only call of the chain, or over a qualified name.
    pub(super) fn chain(&self, node: &SyntaxNode) -> Doc {
        let Links { base, mut links } = self.links_of(node);
        let continuation = self.continuation_indent();
        let base_kind = base.node.kind();
        // `f(x)`, a call without a receiver.
        let base_is_call = base_kind == METHOD_CALL;
        let base_parts: Vec<SyntaxElement> = if base_is_call {
            significant_children(&base.node).collect()
        } else {
            vec![NodeOrToken::Node(base.node.clone())]
        };
        // A value other than a name or a call gives its line to itself more
        // readily, and its `[i]` belongs to what comes after.
        let simple = matches!(
            base_kind,
            NAME_EXPR
                | THIS_EXPR
                | SUPER_EXPR
                | METHOD_CALL
                | CLASS_LITERAL
                | PRIMITIVE_TYPE
                | ARRAY_TYPE
                | NAMED_TYPE
        );
        let mut base_indexes = base.indexes;
        if !simple && let Some(first) = links.first_mut() {
            first.before = std::mem::take(&mut base_indexes);
        }
        // `new int[] {..}[i]` and `(a)[i]`: the indexes have a line of their
        // own if it wraps.
        if !simple && links.is_empty() && !base_indexes.is_empty() {
            let base = self.spaced(&base_parts);
            let indexes = self.indexes(&base_indexes);
            return self.continued(group(indent(
                continuation,
                concat(vec![base, Doc::SoftLine, indexes]),
            )));
        }

        // Up to where the links stay with the base.
        let mut head = self.name_links(&base.node, &base_indexes, &links);
        let mut names = head;
        let streams: Vec<usize> = (0..links.len()).filter(|&i| links[i].is_stream()).collect();
        let plain_calls: Vec<usize> = (0..links.len()).filter(|&i| links[i].is_call()).collect();
        let lone_call = match plain_calls.as_slice() {
            [call] if !(base_is_call && base_indexes.is_empty()) => Some(*call),
            _ => None,
        };
        if let Some(last) = streams.last() {
            // A short name holds on to its first link, unless a `.stream()`
            // further on decides how the head wraps.
            if base_is_call
                || (base_kind == NAME_EXPR
                    && !is_class_name(base.node.to_string().trim())
                    && head == 1)
            {
                (head, names) = (0, 0);
            }
            head = head.max(last + 1);
        } else if let Some(call) = lone_call
            && (simple || call > 0)
        {
            head = head.max(call + 1);
        }
        // What follows the body of an anonymous class stays on its `}`: all
        // of it after a body with members, the first link after `{}`.
        let body = child_node(&base.node, CLASS_BODY);
        let after_comment = links
            .first()
            .and_then(|link| link.parts.first())
            .and_then(|part| self.trivia(part.as_token()?))
            .is_some_and(|trivia| trivia.leading.iter().any(Comment::starts_line));
        let after_body = match &body {
            // A comment there does not make them wrap either.
            Some(_) if after_comment => links.len(),
            Some(body) if significant_children(body).count() == 2 => links.len().min(1),
            Some(_) => links.len(),
            None => 0,
        };
        let head = head.max(after_body);

        let (head, rest) = links.split_at(head);

        // The last call of all has nothing after it.
        let last = if rest.is_empty() {
            head.len()
        } else {
            usize::MAX
        };
        // Behind such a value the head has a line of its own if the chain
        // wraps at all.
        let below = !simple && after_body == 0;
        let in_condition = self.condition_chains.borrow().contains(&node.text_range());
        if in_condition && !below {
            let mut places = self.lambda_places.borrow_mut();
            let on_line = head.iter().enumerate().filter(|(i, link)| {
                *i < after_body
                    || Some(*i) == lone_call
                    || (*i == 0 && link.is_stream())
                    || *i < names && !link.is_indexed_call()
            });
            for (_, link) in on_line {
                for part in &link.parts {
                    if part.kind() == ARG_LIST {
                        places.insert(part.text_range().start(), LambdaPlace::InCondition);
                    }
                }
            }
        }
        if !rest.is_empty() || !streams.is_empty() {
            let mut places = self.lambda_places.borrow_mut();
            // Up to a `.stream()`, each call after the name has a line of
            // its own, so a lambda is left hanging before nothing.
            let calls = head
                .iter()
                .enumerate()
                .filter(|(i, link)| {
                    i + 1 != last && (streams.is_empty() || *i < names || link.is_stream())
                })
                .flat_map(|(_, link)| link.parts.iter().cloned())
                .filter(|part| !below || !has_lone_block_lambda(part));
            for element in base_parts
                .iter()
                .cloned()
                .chain(base.node.children_with_tokens())
                .chain(calls)
            {
                if element.kind() == ARG_LIST {
                    places
                        .entry(element.text_range().start())
                        .or_insert(LambdaPlace::InChain);
                }
            }
        }

        let whole = self.tag();
        // `when(x.f(..)).thenReturn(..)`, where the argument stays with the
        // short name.
        let held = held_argument(&base_parts)
            .filter(|_| base_is_call && !rest.is_empty())
            .map(|argument| self.held_layout(&argument));
        let base_doc = match (&held, base_parts.as_slice()) {
            (Some(Held { attached: true, .. }), [name, NodeOrToken::Node(arguments)]) => {
                concat(vec![self.element(name), self.generic(arguments)])
            }
            _ => self.spaced(&base_parts),
        };
        let base_doc = match held {
            Some(Held {
                indented: false, ..
            }) => base_doc,
            // The outer `indent` keeps comments in it out of `continued`.
            _ if !rest.is_empty() => indent(0, indent_if(whole, continuation, base_doc)),
            _ => indent_if(whole, continuation, base_doc),
        };
        // `f(..)[i]`
        let base_wrapped = (base_is_call && !base_indexes.is_empty()).then(|| self.tag());
        let base_doc = match base_wrapped {
            Some(tag) => tagged_group(tag, base_doc),
            None => base_doc,
        };
        let base_doc = concat(vec![
            base_doc,
            indent(continuation, self.indexes(&base_indexes)),
        ]);
        let rest_docs = |rest: &[Link]| {
            let mut docs = Vec::new();
            for link in rest {
                docs.push(Doc::SoftLine);
                docs.push(self.link(link));
            }
            indent(continuation, concat(docs))
        };

        // What follows such a head is indented from there: `new Foo()`,
        // `.stream()` under it, `.map(..)` under that.
        if below && !head.is_empty() {
            let after_head = self.tag();
            let around = (!rest.is_empty()).then_some(after_head);
            let head = if streams.is_empty() {
                // Behind `.a(..)[i]` there is another line break to take.
                let (start, links) = if head[0].is_indexed_call() {
                    (concat(Vec::new()), head)
                } else {
                    (self.link(&head[0]), &head[1..])
                };
                self.filled_head(
                    start,
                    links,
                    &HeadLayout {
                        around,
                        ..HeadLayout::default()
                    },
                )
            } else {
                self.stream_head(concat(Vec::new()), head, around)
            };
            return tagged_group(
                whole,
                concat(vec![
                    base_doc,
                    indent(
                        continuation,
                        concat(vec![
                            Doc::SoftLine,
                            tagged_group(after_head, concat(vec![head, rest_docs(rest)])),
                        ]),
                    ),
                ]),
            );
        }

        // Unless the chain has such a head, there is no line break to take
        // after `this` or a short name.
        let glued = names == 1
            && head.len() == 1
            && lone_call.is_none()
            && streams.is_empty()
            && match base_kind {
                NAME_EXPR => {
                    !is_class_name(base.node.to_string().trim())
                        && head[0].name().is_some_and(|name| !is_class_name(&name))
                }
                _ => matches!(base_kind, THIS_EXPR | SUPER_EXPR | METHOD_CALL),
            };
        // The arguments in `a.b(..)[i]` and `f().b(..)`.
        let pushed_in = glued && (base_is_call || (base_kind == NAME_EXPR && head[0].has(L_BRACK)));
        // So do those in `Foo.b(..)[i].c()`.
        let holds = base_kind == NAME_EXPR
            && links.len() > 1
            && (names > 1 || is_class_name(base.node.to_string().trim()));
        let around = (!rest.is_empty()).then_some(whole);
        let layout = HeadLayout {
            named: names,
            glued,
            pushed_in: false,
            in_condition,
            holds,
            before: base_wrapped,
            around,
        };
        let head_doc = if after_body > 0 {
            let (attached, others) = head.split_at(after_body);
            let mut docs = vec![base_doc];
            docs.extend(attached.iter().map(|link| {
                let (name, arguments, indexes) = self.link_parts(link);
                let arguments = indent_if(whole, continuation, arguments);
                concat(vec![name, arguments, indexes])
            }));
            if after_comment {
                return indent(0, concat(docs));
            }
            let start = concat(docs);
            if others.is_empty() {
                start
            } else if others.iter().any(Link::is_stream) {
                self.stream_head(start, others, around)
            } else {
                self.filled_head(
                    start,
                    others,
                    &HeadLayout {
                        named: 0,
                        glued: false,
                        ..layout
                    },
                )
            }
        } else if streams.is_empty() {
            self.filled_head(
                base_doc,
                head,
                &HeadLayout {
                    pushed_in,
                    ..layout
                },
            )
        } else {
            let (named, others) = head.split_at(names.min(streams[0]));
            let named = self.filled_head(base_doc, named, &layout);
            self.stream_head(named, others, around)
        };
        if rest.is_empty() {
            return self.continued(head_doc);
        }
        tagged_group(
            whole,
            concat(vec![self.continued(head_doc), rest_docs(rest)]),
        )
    }

    /// Takes a chain apart.
    fn links_of(&self, node: &SyntaxNode) -> Links {
        let mut links = Vec::new();
        let mut current = node.clone();
        loop {
            // `a.b[i][j]`: the indexes of a link.
            let mut indexes = Vec::new();
            while current.kind() == ARRAY_ACCESS {
                let mut children = significant_children(&current);
                let Some(NodeOrToken::Node(target)) = children.next() else {
                    break;
                };
                let index: Vec<SyntaxElement> = children.collect();
                indexes.splice(0..0, index);
                current = target;
            }
            let elements: Vec<SyntaxElement> = significant_children(&current).collect();
            match (elements.first(), elements.get(1)) {
                (Some(NodeOrToken::Node(receiver)), Some(dot))
                    if dot.kind() == DOT
                        && matches!(current.kind(), METHOD_CALL | FIELD_ACCESS | CLASS_LITERAL) =>
                {
                    let mut parts = elements[1..].to_vec();
                    parts.extend(indexes);
                    links.push(Link {
                        before: Vec::new(),
                        parts,
                    });
                    current = receiver.clone();
                }
                _ => {
                    links.reverse();
                    return Links {
                        base: Base {
                            node: current,
                            indexes,
                        },
                        links,
                    };
                }
            }
        }
    }

    /// How many links belong to the name that a chain starts with: up to the
    /// one after a class name, as in `java.util.Map.Entry` and
    /// `Constants.A_NAME`, the first after `this`, and the first after a
    /// name so short that a line break would not gain anything.
    fn name_links(&self, base: &SyntaxNode, indexes: &[SyntaxElement], links: &[Link]) -> usize {
        if !indexes.is_empty() {
            // `a[0].b()`
            let length = |element: &SyntaxElement| usize::from(element.text_range().len());
            let is_short = base.kind() == NAME_EXPR
                && usize::from(base.text_range().len()) + indexes.iter().map(length).sum::<usize>()
                    <= 4;
            return usize::from(is_short).min(links.len());
        }
        let head = match base.kind() {
            NAME_EXPR => {
                let base = base.to_string();
                let mut names = vec![base.trim().to_string()];
                names.extend(
                    links
                        .iter()
                        .take_while(|link| link.is_plain_name())
                        .filter_map(Link::name),
                );
                match names.iter().rposition(|name| is_class_name(name)) {
                    Some(class) => class + 1,
                    None => usize::from(width(&names[0]) <= 4),
                }
            }
            // `this.x` in `this.x.y`, but not in `Outer.this.x.y`. On its own
            // it may wrap.
            THIS_EXPR | SUPER_EXPR if links.len() == 1 && links[0].is_plain_name() => 0,
            THIS_EXPR | SUPER_EXPR => usize::from(significant_children(base).count() == 1),
            // `f().b()`
            METHOD_CALL => usize::from(width(base.to_string().trim()) <= 4),

            _ => 0,
        };
        head.min(links.len())
    }

    /// Links that stay behind `start` for as long as they fit on the line.
    fn filled_head(&self, start: Doc, links: &[Link], layout: &HeadLayout) -> Doc {
        let HeadLayout {
            named,
            glued,
            pushed_in,
            in_condition,
            holds,
            mut before,
            around,
        } = *layout;
        let continuation = self.continuation_indent();
        let mut docs = vec![start];
        let of_names = self.tag();

        for (i, link) in links.iter().enumerate() {
            let tag = self.tag();
            let after = before.take();
            if link.is_indexed_call() && (i + 1 < links.len() || holds) {
                let (name, arguments, indexes) = self.link_parts(link);
                let wrapped = self.tag();
                before = Some(wrapped);
                let arguments = tagged_group(wrapped, arguments);
                if i < named && holds {
                    docs.push(name);
                    docs.push(match around {
                        Some(around) => indent_if(around, continuation, arguments),
                        None => arguments,
                    });
                    docs.push(indent(continuation, indexes));
                } else {
                    let line = Doc::SoftLine;
                    let link = indent(continuation, concat(vec![line, name, arguments, indexes]));
                    docs.push(match after {
                        Some(after) => tagged_group_if(after, tag, link),
                        None => tagged_group(tag, link),
                    });
                }
                if i + 1 == named {
                    docs = vec![tagged_group(of_names, concat(docs))];
                }
                continue;
            }

            // Only the last of them may wrap after its name.
            if i + 1 < links.len() && !self.dot_is_commented(link) {
                let line = if i == 0 && glued {
                    concat(Vec::new())
                } else {
                    Doc::SoftLine
                };
                let link = concat(vec![line, self.link(link)]);
                let link = indent(continuation, link);
                docs.push(match after {
                    Some(after) => tagged_group_if(after, tag, link),
                    None => tagged_group(tag, link),
                });
                if i + 1 == named {
                    docs = vec![tagged_group(of_names, concat(docs))];
                }
                continue;
            }
            let (name, arguments, indexes) = self.link_parts(link);
            if self.dot_is_commented(link) || (i == 0 && glued) {
                // Type arguments that wrap are indented from the link.
                docs.push(if link.has(TYPE_ARGS) {
                    indent_if(around.unwrap_or(tag), continuation, name)
                } else {
                    name
                });
            } else {
                let name = indent(continuation, concat(vec![Doc::SoftLine, name]));
                let after = after.or((i == named && named > 0).then_some(of_names));
                docs.push(match after {
                    Some(after) => tagged_group_if(after, tag, name),
                    None => tagged_group(tag, name),
                });
            }
            if i + 1 == named {
                docs = vec![tagged_group(of_names, concat(docs))];
            }
            docs.push(
                if pushed_in && (in_condition || !link.parts.iter().any(has_lone_lambda)) {
                    indent(continuation, arguments)
                } else {
                    indent_if(around.unwrap_or(tag), continuation, arguments)
                },
            );
            docs.push(indent(continuation, indexes));
        }
        concat(docs)
    }

    /// Whether a comment ends the line after the dot of a link.
    fn dot_is_commented(&self, link: &Link) -> bool {
        let own_line = |part: &SyntaxElement| {
            first_of(part)
                .and_then(|first| self.trivia(&first))
                .is_some_and(|trivia| trivia.leading.iter().any(Comment::starts_line))
        };
        self.ends_in_line_comment(&link.parts[0]) || link.parts.get(1).is_some_and(own_line)
    }

    /// Links up to the last `.stream()`, which run up to the last of them
    /// that is reached on one line. Each `.stream()` is in a group around
    /// all that comes before: the outermost group that fits stays whole, and
    /// the links of those that do not fit take a line each. What is in the
    /// parentheses of a `.stream(..)` may wrap without breaking its group.
    fn stream_head(&self, start: Doc, links: &[Link], around: Option<Tag>) -> Doc {
        let continuation = self.continuation_indent();
        let streams: Vec<usize> = (0..links.len()).filter(|&i| links[i].is_stream()).collect();
        let tags: Vec<Tag> = streams.iter().map(|_| self.tag()).collect();
        let mut doc = start;
        let mut next = 0;
        for (i, &stream) in streams.iter().enumerate() {
            let mut loose = Vec::new();
            for link in &links[next..stream] {
                loose.push(Doc::SoftLine);
                loose.push(self.link(link));
            }
            let (name, arguments, indexes) = self.link_parts(&links[stream]);
            loose.push(Doc::SoftLine);
            loose.push(name);
            let around = around.unwrap_or(tags[i]);

            doc = concat(vec![
                tagged_group(
                    tags[i],
                    concat(vec![doc, indent(continuation, concat(loose))]),
                ),
                indent_if(around, continuation, arguments),
                indent(continuation, indexes),
            ]);
            next = stream + 1;
        }
        doc
    }

    /// `[i][j]`: each index moves to the next line if it does not fit.
    fn indexes(&self, parts: &[SyntaxElement]) -> Doc {
        let mut docs = Vec::new();
        for part in parts {
            docs.push(match part {
                NodeOrToken::Token(bracket) => self.token(bracket),
                NodeOrToken::Node(index) => group(concat(vec![Doc::SoftLine, self.node(index)])),
            });
        }
        concat(docs)
    }

    /// A link of a chain, `.name(args)[i]`.
    fn link(&self, link: &Link) -> Doc {
        let (name, arguments, indexes) = self.link_parts(link);
        concat(vec![name, arguments, indexes])
    }

    /// `.name`, the `(args)` after it, and the `[i]` after that. The name in
    /// `.<A, B>name(args)` moves to the next line if the type arguments wrap
    /// or leave no room for it.
    fn link_parts(&self, link: &Link) -> (Doc, Doc, Doc) {
        let before = self.indexes(&link.before);
        let link = link.parts.as_slice();

        let position = |kind| link.iter().position(|el| el.kind() == kind);
        let indexes = position(L_BRACK).unwrap_or(link.len());
        let (link, indexes) = link.split_at(indexes);
        let arguments = position(ARG_LIST).unwrap_or(link.len());
        let (name, arguments) = link.split_at(arguments);
        let indexes = self.indexes(indexes);

        let Some(types) = position(TYPE_ARGS).filter(|types| types + 1 < name.len()) else {
            return (
                concat(vec![before, self.spaced(name)]),
                self.spaced(arguments),
                indexes,
            );
        };
        let continuation = self.continuation_indent();
        let tag = self.tag();
        (
            concat(vec![
                before,
                self.spaced(&name[..types]),
                tagged_group(
                    tag,
                    concat(vec![
                        self.element(&name[types]),
                        indent(
                            continuation,
                            concat(vec![Doc::SoftLine, self.spaced(&name[types + 1..])]),
                        ),
                    ]),
                ),
            ]),
            indent_if(tag, continuation, self.spaced(arguments)),
            indexes,
        )
    }

    /// How the only argument of a call with a short name, as in Mockito's
    /// `when(..)`, is laid out.
    fn held_layout(&self, argument: &SyntaxNode) -> Held {
        // A comment in front of it, and it goes on the next line, though
        // not as far to the right as an argument would.
        let commented = self.has_leading_comments(argument)
            || first_token(argument)
                .and_then(|first| weavejig_syntax::prev_significant_token(&first))
                .and_then(|open| self.trivia(&open).map(|t| !t.trailing.is_empty()))
                .unwrap_or(false);
        // `when(x.f(() -> {`: the body is indented from the name.
        let only_lambda = child_node(argument, ARG_LIST).is_some_and(|arguments| {
            let mut children = significant_children(&arguments);
            let only = children.nth(1);
            only.is_some_and(|only| only.kind() == LAMBDA_EXPR) && children.count() == 1
        });
        Held {
            attached: !commented && !is_block_lambda(argument),
            indented: !commented && !only_lambda,
        }
    }
}

/// Whether these are the arguments of a call with a lambda as the only one.
fn has_lone_lambda(arguments: &SyntaxElement) -> bool {
    arguments
        .as_node()
        .filter(|arguments| arguments.kind() == ARG_LIST)
        .is_some_and(|arguments| {
            arguments.children().count() == 1 && child_node(arguments, LAMBDA_EXPR).is_some()
        })
}

/// The same, for a lambda with a block.
fn has_lone_block_lambda(arguments: &SyntaxElement) -> bool {
    has_lone_lambda(arguments)
        && arguments
            .as_node()
            .and_then(SyntaxNode::first_child)
            .is_some_and(|lambda| is_block_lambda(&lambda))
}

/// A chain taken apart by [`Formatter::links_of`].
struct Links {
    base: Base,
    links: Vec<Link>,
}

/// What a chain starts with, and the `[i]` behind it.
struct Base {
    node: SyntaxNode,
    indexes: Vec<SyntaxElement>,
}

/// One link of a chain: `.name`, `.name(args)` or `.class`, any of them
/// followed by `[i]`.
struct Link {
    /// The `[i]` of the value in front, if that is laid out with the link.
    before: Vec<SyntaxElement>,
    parts: Vec<SyntaxElement>,
}

impl Link {
    /// Whether this is a call. `.name(args)[i]` is not one as far as the
    /// layout is concerned.
    fn is_call(&self) -> bool {
        self.has(ARG_LIST) && !self.has(L_BRACK)
    }

    /// `.name(args)[i]`
    fn is_indexed_call(&self) -> bool {
        self.has(ARG_LIST) && self.has(L_BRACK)
    }

    fn is_plain_name(&self) -> bool {
        !self.has(ARG_LIST) && !self.has(L_BRACK)
    }

    fn is_stream(&self) -> bool {
        self.is_call()
            && self.name().is_some_and(|name| {
                matches!(name.as_str(), "stream" | "parallelStream" | "toBuilder")
            })
    }

    fn name(&self) -> Option<String> {
        self.parts
            .iter()
            .find(|part| matches!(part.kind(), IDENT | CLASS_KW))
            .map(|part| part.to_string())
    }

    fn has(&self, kind: SyntaxKind) -> bool {
        self.parts.iter().any(|part| part.kind() == kind)
    }
}

/// How [`Formatter::filled_head`] lays out the links of a head.
#[derive(Clone, Copy, Default)]
struct HeadLayout {
    /// How many of them belong to the name in front. Those past them start a
    /// line if the ones before have wrapped.
    named: usize,
    /// Not even the first can start a line.
    glued: bool,
    /// The arguments of the last are always indented once more.
    pushed_in: bool,
    /// A condition starts with the chain, so that no lambda is left hanging.
    in_condition: bool,
    /// The name is that of a class, and holds on to a call `.a(..)[i]`.
    holds: bool,
    /// The arguments of `a(..)[i]` in front, after which a line starts if
    /// they have wrapped.
    before: Option<Tag>,
    /// The group of the links that follow, if any.
    around: Option<Tag>,
}

/// See [`Formatter::held_layout`].
struct Held {
    /// Whether the argument starts on the line of the name, however long
    /// it is.
    attached: bool,
    /// Whether it is indented like the head of any chain that wraps.
    indented: bool,
}

/// The argument of a call like `when(argument)`, if `call` is the elements of
/// one: the name is too short for a line break after the `(` to gain much.
fn held_argument(call: &[SyntaxElement]) -> Option<SyntaxNode> {
    let [name, NodeOrToken::Node(arguments)] = call else {
        return None;
    };
    let is_short = name
        .as_token()
        .is_some_and(|name| name.kind() == IDENT && width(name.text()) <= 4);
    if !is_short || arguments.kind() != ARG_LIST {
        return None;
    }
    match significant_children(arguments)
        .collect::<Vec<_>>()
        .as_slice()
    {
        [_, NodeOrToken::Node(argument), _] => Some(argument.clone()),
        _ => None,
    }
}

/// Whether an identifier looks like a class name: `Foo` or `T`, but not
/// `foo` or `MAX_VALUE`.
fn is_class_name(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(char::is_uppercase)
        && (chars.clone().next().is_none() || chars.any(char::is_lowercase))
}
