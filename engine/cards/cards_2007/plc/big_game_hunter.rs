// Generated from the card store by `just card header`: notes go below the end marker.
//! Big Game Hunter {1}{B}{B}
//! Creature — Human Rebel Assassin, 1/1
//!
//! When this creature enters, destroy target creature with power 4 or greater. It can't be
//! regenerated.
//! Madness {B} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.
// Phase draft 65dd589bbbf5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BigGameHunter
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), power_at_least(4)]),
            ))
            .effect(&destroy_without_regeneration(target())),
        Ability::madness(),
    ])
    .casting(&[CastingOption::Madness(mana("{B}"))])
    .card();
