// Generated from the card store by `just card header`: notes go below the end marker.
//! Fin-Clade Fugitives {5}{G}
//! Creature — Elf Salamander Rogue, 7/4
//!
//! This creature can't be blocked by creatures with power 2 or less.
//! Encore {4}{G} ({4}{G}, Exile this card from your graveyard: For each opponent, create a token
//! copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the
//! beginning of the next end step. Activate only as a sorcery.)
// End of the generated card header.
// Provisional (unread c5e503f88278, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FinCladeFugitives
    .abilities(&[
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::Matching(&power_at_most(2)),
        )),
        Ability::encore(
            mana("{4}{G}"),
            &for_each_player(each_opponent(), &sequence(&Ability::encore_steps(2))),
        ),
        Ability::encore_sacrifice(),
    ])
    .card();
