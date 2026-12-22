// Generated from the card store by `just card header`: notes go below the end marker.
//! Terminal Agony {2}{B}{R}
//! Sorcery
//!
//! Destroy target creature.
//! Madness {B}{R} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.
// Phase draft 0838c5929881: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TerminalAgony
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&destroy(target())),
        Ability::madness(),
    ])
    .casting(&[CastingOption::Madness(mana("{B}{R}"))])
    .card();
