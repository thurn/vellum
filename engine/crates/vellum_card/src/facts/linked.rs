//! Whether a face's abilities refer to the cards "exiled with" its object, or to what created it.

use std::cell::Cell;

use crate::ability::{Ability, Behavior};
use crate::continuous::{LentFrom, Modification};
use crate::cost::{CostAction, CostPart};
use crate::definition::{CardDef, Face};
use crate::effect::{Effect, Objects};
use crate::walk::Node;

impl CardDef {
    /// Whether a permanent of this definition takes abilities from the cards exiled with it, as
    /// the Vecna token of The Book of Vile Darkness does. A token like that is linked to the
    /// cards the ability creating it exiled (see [`Ability::hands_exiled_to_tokens`]).
    pub fn lends_exiled_with(&self) -> bool {
        (self.faces.iter())
            .flat_map(|face| face.abilities)
            .filter_map(Ability::layer)
            .flat_map(|spec| spec.modifications)
            .any(|modification| {
                matches!(modification, Modification::Lend(lent) if matches!(lent.from, LentFrom::ExiledWithThis(_)))
            })
    }
}

impl CardDef {
    /// Whether an ability of one of its faces refers to the cards exiled with its object
    /// ([`Face::reads_exiled_with`]).
    pub fn reads_exiled_with(&self) -> bool {
        self.faces.iter().any(Face::reads_exiled_with)
    }

    /// Whether an ability of a token of this definition names the permanent that created it
    /// ([`Objects::Creator`]), so the token remembers that permanent.
    pub fn names_creator(&self) -> bool {
        self.faces.iter().any(Face::names_creator)
    }
}

impl Ability {
    /// Whether this ability creates a token that takes abilities from "the exiled cards": those
    /// its cost exiled, which the token is then exiled with ([CR 607.2a]).
    ///
    /// [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a
    pub fn hands_exiled_to_tokens(&self) -> bool {
        matches!(self.body(), Behavior::Data(effect) if effect.any(&|instruction| {
            matches!(*instruction, Effect::CreateTokens { token, .. } if token.lends_exiled_with())
        }))
    }
}

impl Face {
    /// Whether an ability of this face, or one it grants, refers to the cards exiled with its
    /// object ([`Objects::ExiledWithThis`], [`crate::Governed::CastExiledWithThis`],
    /// [`CostPart::exiled_with_this_to_graveyard`]). An ability of it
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
            if ability.rule().is_some_and(|rule| {
                rule.what.exiled_casts().is_some()
                    || matches!(rule.what, crate::Governed::LinkedCast(_))
            }) {
                return true;
            }
            if ability.hands_exiled_to_tokens() {
                return true;
            }
            ability.walk(&mut |node| {
                if matches!(
                    node,
                    Node::Objects(
                        Objects::ExiledWithThis
                            | Objects::LastExiledCreatureWithThis
                            | Objects::OtherExiledWithThis
                    )
                ) {
                    reads.set(true);
                }
            });
        }
        reads.get()
    }

    /// Whether an ability of this face names the permanent that created the token
    /// ([`Objects::Creator`]).
    pub fn names_creator(&self) -> bool {
        let names = Cell::new(false);
        for ability in self.abilities {
            ability.walk(&mut |node| {
                if matches!(node, Node::Objects(Objects::Creator)) {
                    names.set(true);
                }
            });
        }
        names.get()
    }

    /// Whether the permanent this face's spell becomes has the keywords of the creature cards
    /// exiled with the spell's delve ability ([`LentFrom::DelvePayment`]).
    pub fn reads_delved_keywords(&self) -> bool {
        (self.abilities.iter())
            .filter_map(Ability::layer)
            .flat_map(|spec| spec.modifications)
            .any(|modification| {
                matches!(
                    modification,
                    Modification::BorrowKeywords {
                        from: LentFrom::DelvePayment,
                        ..
                    }
                )
            })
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

    /// Whether this face's spell exiles what its additional cost beholds
    /// ([`CostPart::BeholdAndExile`]), and an ability of the permanent it becomes refers to that
    /// card. Apart from [`Self::links_exiled_cost`], because only that one part's object is linked,
    /// and no card that another cost of the same casting exiles, as an escape permission's does.
    pub fn links_beheld_card(&self) -> bool {
        (self.additional_cost.iter()).any(|part| matches!(part, CostPart::BeholdAndExile(_)))
            && self.reads_exiled_with()
    }
}
