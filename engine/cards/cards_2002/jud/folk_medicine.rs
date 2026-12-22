// Generated from the card store by `just card header`: notes go below the end marker.
//! Folk Medicine {2}{G}
//! Instant
//!
//! You gain 1 life for each creature you control.
//! Flashback {1}{W} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Phase draft 4bc1ee06b211: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FolkMedicine
    .abilities(&[Ability::spell().effect(&Effect::GainLife {
        player: you(),
        amount: Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
    })])
    .casting(&[CastingOption::Flashback {
        cost: mana("{1}{W}"),
        parts: &[],
    }])
    .card();
