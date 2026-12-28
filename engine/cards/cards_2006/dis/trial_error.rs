// Generated from the card store by `just card header`: notes go below the end marker.
//! Trial {W}{U}
//! Instant
//!
//! Return all creatures blocking or blocked by target creature to their owner's hand.
//!
//! Error {U}{B}
//! Instant
//!
//! Counter target multicolored spell.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::TrialError,
    PrintedShape::Trial,
    &[
        Printed::Trial.abilities(&[Ability::spell().target(&TargetSpec::creature()).effect(
            &return_to_hand(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::InCombatWith(CombatSide::Either, &target()),
            ]))),
        )]),
        Printed::Error.abilities(&[Ability::spell()
            .target(&TargetSpec::one(TargetKind::Spell, Filter::Multicolored))
            .effect(&counter(target()))]),
    ],
);
