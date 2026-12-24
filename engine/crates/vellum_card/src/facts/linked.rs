//! Whether a face's abilities refer to the cards "exiled with" its object.

use std::cell::Cell;

use crate::continuous::Governed;
use crate::cost::{CostAction, CostPart};
use crate::definition::Face;
use crate::effect::Objects;
use crate::walk::Node;

impl Face {
    /// Whether an ability of this face, or one it grants, refers to the cards exiled with its
    /// object ([`Objects::ExiledWithThis`], [`Governed::CastExiledWithThis`]). An ability of it
    /// that exiles cards by a replacement effect is then linked with that one ([CR 607.2b]): "If
    /// an object has an ability printed on it that generates a replacement effect which causes
    /// one or more cards to be exiled and an ability printed on it that refers either to “the
    /// exiled cards” or to cards “exiled with [this object],” these abilities are linked." So is
    /// one that exiles cards to pay a cost (see [CR 607.2q]).
    ///
    /// [CR 607.2b]: https://yawgatog.com/resources/magic-rules/#R6072b
    /// [CR 607.2q]: https://yawgatog.com/resources/magic-rules/#R6072q
    pub fn reads_exiled_with(&self) -> bool {
        let reads = Cell::new(false);
        for ability in self.abilities.iter().chain(self.grants) {
            if ability
                .rule()
                .is_some_and(|rule| matches!(rule.what, Governed::CastExiledWithThis { .. }))
            {
                return true;
            }
            ability.walk(&mut |node| {
                if matches!(node, Node::Objects(Objects::ExiledWithThis)) {
                    reads.set(true);
                }
            });
        }
        reads.get()
    }

    /// Whether a cost of this face's spell exiles objects that an ability of the permanent it
    /// becomes refers to as "exiled with" it ([CR 607.2q]): "If a permanent spell has an ability
    /// printed on it that allows one or more cards to be exiled while paying a cost to cast it and
    /// the permanent that spell becomes has an ability that refers to cards “exiled with [this
    /// object],” those abilities are linked."
    ///
    /// [CR 607.2q]: https://yawgatog.com/resources/magic-rules/#R6072q
    pub fn links_exiled_cost(&self) -> bool {
        (self.additional_cost.iter())
            .chain(self.casting.iter().flat_map(|option| option.parts()))
            .any(|part| matches!(part, CostPart::Chosen(CostAction::Exile, _)))
            && self.reads_exiled_with()
    }
}
