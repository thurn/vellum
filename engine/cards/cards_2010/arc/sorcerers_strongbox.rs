// Generated from the card store by `just card header`: notes go below the end marker.
//! Sorcerer's Strongbox {4}
//! Artifact
//!
//! {2}, {T}: Flip a coin. If you win the flip, sacrifice this artifact and draw three cards.
// End of the generated card header.
// Provisional (unread 98edc3cce218, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SorcerersStrongbox
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP])).effect(&sequence(&[
            flip_coin(you()),
            if_then(
                if_you_win_the_flip(),
                &sequence(&[sacrifice(this()), draw(you(), 3)]),
            ),
        ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Stop, Join::And])])
    .card();
