// Generated from the card store by `just card header`: notes go below the end marker.
//! Glittering Stockpile {2}{R}
//! Artifact — Treasure
//!
//! {T}: Add {R}. Put a stash counter on this artifact.
//! {T}, Sacrifice this artifact: Add X mana of any one color, where X is the number of stash
//! counters on this artifact.
// End of the generated card header.
// Provisional (unread d8351776fb27, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlitteringStockpile
    .abilities(&[
        Ability::mana_then(
            Cost::TAP,
            &sequence(&[
                add_mana(you(), ManaSet::one(ManaColor::Red)),
                add_counters(this(), CounterKind::Stash, 1),
            ]),
        ),
        Ability::mana_of(
            tap_and_sacrifice(),
            &[Term::counted_of_one_color(Amount::Counters(
                Objects::This,
                CounterKind::Stash,
            ))],
        )
        .where_x(),
    ])
    .card();
