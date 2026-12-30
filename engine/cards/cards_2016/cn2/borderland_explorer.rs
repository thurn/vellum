// Generated from the card store by `just card header`: notes go below the end marker.
//! Borderland Explorer {1}{G}
//! Creature — Elf Scout, 3/1
//!
//! When this creature enters, each player may discard a card. Each player who discarded a card this
//! way may search their library for a basic land card, reveal it, put it into their hand, then
//! shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BASIC_LAND: Filter = Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Supertypes(Supertypes::BASIC),
]);

pub static CARD: CardDef = Printed::BorderlandExplorer
    .abilities(&[when_enters(&sequence(&[
        // Every player decides what to discard before anyone searches.
        discard_up_to(each_player(), 1),
        for_each_player(
            each_player(),
            &if_then(
                Condition::Compare(
                    Amount::DiscardedThisWayBy(Players::ThatPlayer),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &may(
                    that_player(),
                    &search(that_player(), BASIC_LAND, Found::RevealToHand),
                ),
            ),
        ),
    ]))])
    .card();
