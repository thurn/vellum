// Generated from the card store by `just card header`: notes go below the end marker.
//! Rakalite {6}
//! Artifact
//!
//! {2}: Prevent the next 1 damage that would be dealt to any target this turn. Return this artifact
//! to its owner's hand at the beginning of the next end step.
// End of the generated card header.
// Provisional (unread b33927ab2701, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::Rakalite
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}")))
            .target(&TargetSpec::any_target())
            .effect(&sequence(&[
                prevent_next_damage(Recipients::target(SpecIx::new(0)), 1),
                delay(1),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_hand(this())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
