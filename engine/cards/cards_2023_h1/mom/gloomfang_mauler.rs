// Generated from the card store by `just card header`: notes go below the end marker.
//! Gloomfang Mauler {5}{B}{B}
//! Creature — Nightmare, 5/5
//!
//! Swampcycling {2} ({2}, Discard this card: Search your library for a Swamp card, reveal it, put
//! it into your hand, then shuffle.)
//! Backup 2 (When this creature enters, put two +1/+1 counters on target creature. If that's
//! another creature, it gains the following ability until end of turn.)
//! Menace
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GloomfangMauler
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::Subtype(Subtype::Swamp)),
        ),
        backup(&sequence(&backup_effects(
            2,
            &[Modification::AddKeywords(Keywords::MENACE)],
        ))),
    ])
    .card();
