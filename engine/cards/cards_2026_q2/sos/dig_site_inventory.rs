// Generated from the card store by `just card header`: notes go below the end marker.
//! Dig Site Inventory {W}
//! Sorcery
//!
//! Put a +1/+1 counter on target creature you control. It gains vigilance until end of turn.
//! Flashback {W} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Phase draft f67952821882: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DigSiteInventory
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::VIGILANCE)],
                Duration::EndOfTurn,
            ),
        ]))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{W}"),
        parts: &[],
    }])
    .card();
