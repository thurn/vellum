// Generated from the card store by `just card header`: notes go below the end marker.
//! Rotfeaster Maggot {4}{B}
//! Creature — Insect, 3/5
//!
//! When this creature enters, exile target creature card from a graveyard. You gain life equal to
//! that card's toughness.
// End of the generated card header.
// Provisional (unread 12bf66416cf5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RotfeasterMaggot
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            exile(target()),
            Effect::GainLife {
                player: you(),
                amount: Amount::Toughness(target()),
            },
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Card))])])
    .card();
