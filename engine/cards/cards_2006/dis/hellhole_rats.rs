// Generated from the card store by `just card header`: notes go below the end marker.
//! Hellhole Rats {2}{B}{R}
//! Creature — Rat, 2/2
//!
//! Haste
//! When this creature enters, target player discards a card. This creature deals damage to that
//! player equal to that card's mana value.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HellholeRats
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .recipient_first()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            discard(target_player(), 1),
            Effect::DealDamage {
                to: Recipients::Players(target_player()),
                amount: Amount::ManaValue(those()),
            },
        ]))])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::Name),
        (2, Reference::That(ReferenceNoun::Card)),
    ])])
    .card();
