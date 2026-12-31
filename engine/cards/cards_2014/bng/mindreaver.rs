// Generated from the card store by `just card header`: notes go below the end marker.
//! Mindreaver {U}{U}
//! Creature — Human Wizard, 2/1
//!
//! Heroic — Whenever you cast a spell that targets this creature, exile the top three cards of
//! target player's library.
//! {U}{U}, Sacrifice this creature: Counter target spell with the same name as a card exiled with
//! this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Mindreaver
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, targets_this()))
            .heroic()
            .target(&TargetSpec::player())
            .effect(&exile_linked(top_of_library(&target_player(), 3))),
        Ability::activated(Cost::of(mana("{U}{U}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Spell,
                Filter::SameNameAs(&Objects::ExiledWithThis),
            ))
            .effect(&counter(target())),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])])
    .card();
