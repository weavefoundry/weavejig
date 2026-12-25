//! Remembering answers to questions that may run into themselves.
//!
//! The type of a lambda's parameter comes from the call the lambda is passed
//! to, and the type of that call from what the lambda returns. Whatever is
//! asked for its own answer on the way has none yet, and what follows from
//! that is good enough for the answer it is on the way to, but not for
//! keeping: it would depend on which of the two was asked for first.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::hash::Hash;

/// An answer that depends on no question that is still open.
const SETTLED: usize = usize::MAX;

struct Answer<V> {
    value: V,
    /// The outermost of the open questions that it was given without the
    /// answer of, counted from the one asked first.
    needs: usize,
}

/// The answers to one kind of question.
pub(super) struct Memo<K, V> {
    answers: RefCell<HashMap<K, Answer<V>>>,
    /// The questions whose answers need an open one, oldest first.
    provisional: RefCell<Vec<K>>,
}

impl<K, V> Default for Memo<K, V> {
    fn default() -> Memo<K, V> {
        Memo {
            answers: RefCell::default(),
            provisional: RefCell::default(),
        }
    }
}

/// What [`Open::ask`] needs of a [`Memo`] whatever its questions are.
pub(super) trait Provisional {
    fn count(&self) -> usize;
    /// Goes over the provisional answers from `since` on, now that a
    /// question has an answer: a settled one has no more use for them, and
    /// one that needs others makes those that needed it need the same.
    fn settle(&self, since: usize, needs: usize);
}

impl<K: Eq + Hash, V> Provisional for Memo<K, V> {
    fn count(&self) -> usize {
        self.provisional.borrow().len()
    }

    fn settle(&self, since: usize, needs: usize) {
        let mut answers = self.answers.borrow_mut();
        let mut provisional = self.provisional.borrow_mut();
        if needs == SETTLED {
            for question in provisional.drain(since..) {
                answers.remove(&question);
            }
        } else {
            for question in &provisional[since..] {
                if let Some(answer) = answers.get_mut(question) {
                    answer.needs = answer.needs.min(needs);
                }
            }
        }
    }
}

/// The questions that are being answered.
pub(super) struct Open {
    count: Cell<usize>,
    /// The outermost question whose answer was missed since the innermost
    /// one was asked.
    needs: Cell<usize>,
}

impl Open {
    pub(super) fn new() -> Open {
        Open {
            count: Cell::new(0),
            needs: Cell::new(SETTLED),
        }
    }

    /// Notes that the search went too deep to go on, so that only the
    /// question it started with has an answer to keep.
    pub(super) fn give_up(&self) {
        self.needs.set(0);
    }

    /// The answer to `question`, from `memo` or else from `find`. While that
    /// runs, the answer is `unknown`. Every kind of question that `find` may
    /// ask has its memo in `all`.
    pub(super) fn ask<K: Eq + Hash + Clone, V: Clone>(
        &self,
        memo: &Memo<K, V>,
        all: [&dyn Provisional; 2],
        question: K,
        unknown: V,
        find: impl FnOnce() -> V,
    ) -> V {
        if let Some(known) = memo.answers.borrow().get(&question) {
            self.needs.set(self.needs.get().min(known.needs));
            return known.value.clone();
        }
        let index = self.count.get();
        memo.answers.borrow_mut().insert(
            question.clone(),
            Answer {
                value: unknown,
                needs: index,
            },
        );
        self.count.set(index + 1);
        let since = all.map(|memo| memo.count());
        let outer = self.needs.replace(SETTLED);
        let value = find();
        self.count.set(index);
        // What needs only this very question is settled with it.
        let needs = Some(self.needs.get())
            .filter(|needs| *needs < index)
            .unwrap_or(SETTLED);
        for (memo, since) in all.iter().zip(since) {
            memo.settle(since, needs);
        }
        if needs != SETTLED {
            memo.provisional.borrow_mut().push(question.clone());
        }
        memo.answers.borrow_mut().insert(
            question,
            Answer {
                value: value.clone(),
                needs,
            },
        );
        self.needs.set(outer.min(needs));
        value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Numbers that are one more than the largest of those they name.
    struct Graph {
        edges: HashMap<u8, Vec<u8>>,
        open: Open,
        memo: Memo<u8, u32>,
        other: Memo<u8, u32>,
        found: Cell<usize>,
    }

    impl Graph {
        fn new(edges: &[(u8, &[u8])]) -> Graph {
            Graph {
                edges: edges
                    .iter()
                    .map(|(from, to)| (*from, to.to_vec()))
                    .collect(),
                open: Open::new(),
                memo: Memo::default(),
                other: Memo::default(),
                found: Cell::new(0),
            }
        }

        fn of(&self, node: u8) -> u32 {
            let all: [&dyn Provisional; 2] = [&self.memo, &self.other];
            self.open.ask(&self.memo, all, node, 0, || {
                self.found.set(self.found.get() + 1);
                let largest = self.edges[&node].iter().map(|next| self.of(*next)).max();
                1 + largest.unwrap_or(0)
            })
        }
    }

    #[test]
    fn what_followed_from_a_missing_answer_is_not_kept() {
        // 0 asks 1 and 3, which ask 2, which asks for 0 and 1 again.
        let graph = Graph::new(&[
            (0, &[1, 3]),
            (1, &[2]),
            (2, &[0, 1, 4]),
            (3, &[2, 4]),
            (4, &[]),
        ]);
        assert_eq!(graph.of(0), 4);
        let is_kept = |node: u8| graph.memo.answers.borrow().contains_key(&node);
        assert_eq!(
            [0, 1, 2, 3, 4].map(is_kept),
            [true, false, false, false, true]
        );
        assert_eq!(graph.memo.count(), 0);
        // Now that there is an answer for 0, they have a better one.
        assert_eq!(graph.of(2), 5);
    }

    #[test]
    fn finds_every_answer_once_where_nothing_runs_into_itself() {
        let graph = Graph::new(&[(0, &[1, 2]), (1, &[2, 3]), (2, &[3]), (3, &[])]);
        assert_eq!(graph.of(0), 4);
        assert_eq!((graph.of(1), graph.of(2), graph.of(3)), (3, 2, 1));
        assert_eq!(graph.found.get(), 4);
    }
}
