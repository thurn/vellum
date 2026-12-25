// Generated from the card store by `just card header`: notes go below the end marker.
//! Duskrider Peregrine {5}{W}
//! Creature — Bird, 3/3
//!
//! Flying, protection from black
//! Suspend 3—{1}{W} (Rather than cast this card from your hand, you may pay {1}{W} and exile it
//! with three time counters on it. At the beginning of your upkeep, remove a time counter. When the
//! last is removed, you may cast it without paying its mana cost. It has haste.)
// End of the generated card header.
// Provisional (unread bb4f3b41b33b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DuskriderPeregrine
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::BLACK,
            ))],
        }),
        Ability::suspend(3, mana("{1}{W}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
    ])
    .card();
