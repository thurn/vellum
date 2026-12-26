// Generated from the card store by `just card header`: notes go below the end marker.
//! Loathsome Troll {3}{G}{G}
//! Creature — Troll, 6/2
//!
//! {3}{G}: Roll a d20. Activate only if this card is in your graveyard.
//! 1—9 | Put this card on top of your library.
//! 10—19 | Return this card to your hand.
//! 20 | Return this card to the battlefield tapped.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const RETURN_TAPPED: PutOnto = PutOnto {
    tapped: true,
    ..onto_battlefield(this())
};

pub static CARD: CardDef = Printed::LoathsomeTroll
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{G}")))
        .in_zones(ZoneSet::GRAVEYARD)
        .effect(&Effect::roll_d(
            20,
            &[
                row(1, 9, &[put_into_library(this(), LibraryPosition::Top)]),
                row(10, 19, &[return_to_hand(this())]),
                row(20, 20, &[put_onto_battlefield(&RETURN_TAPPED)]),
            ],
        ))])
    .card();
