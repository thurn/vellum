// Generated from the card store by `just card header`: notes go below the end marker.
//! Maximus, Knight Apparent {3}{R}
//! Legendary Creature — Human Knight, 4/4
//!
//! Trample
//! When Maximus enters, you may search your library for an Equipment card with mana value 2, reveal
//! it, put it into your hand, then shuffle.
//! {1}, Sacrifice an artifact: You get {E}{E} (two energy counters).
// End of the generated card header.
// Provisional (unread 5136baec931b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MaximusKnightApparent
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        when_enters(&may(
            you(),
            &search(
                you(),
                Filter::All(&[Filter::Subtype(Subtype::Equipment), mana_value_is(2)]),
                Found::RevealToHand,
            ),
        )),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::sacrifice(Filter::Types(Types::ARTIFACT))],
        ))
        .effect(&add_player_counters(you(), CounterKind::Energy, 2)),
    ])
    .card();
