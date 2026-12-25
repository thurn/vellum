// Generated from the card store by `just card header`: notes go below the end marker.
//! Iron-Shield Elf {1}{B}
//! Creature — Elf Warrior, 3/1
//!
//! Discard a card: This creature gains indestructible until end of turn. Tap it. (Damage and
//! effects that say "destroy" don't destroy it. If its toughness is 0 or less, it still dies.)
// End of the generated card header.
// Provisional (unread 2815f24c7338, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IronShieldElf
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Any)])).effect(&sequence(&[
            modify(
                this(),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            ),
            Effect::Tap(this()),
        ])),
    ])
    .card();
