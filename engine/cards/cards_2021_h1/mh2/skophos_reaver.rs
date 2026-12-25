// Generated from the card store by `just card header`: notes go below the end marker.
//! Skophos Reaver {2}{R}
//! Creature — Minotaur Warrior, 2/3
//!
//! During your turn, this creature gets +2/+0.
//! Madness {1}{R} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.
// Provisional (unread 392107cdc84c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkophosReaver
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::TurnOf(Players::You)),
            modifications: &[Modification::ModifyPt(2, 0)],
        }),
        Ability::madness(),
    ])
    .casting(&[CastingOption::Madness(mana("{1}{R}"))])
    .card();
