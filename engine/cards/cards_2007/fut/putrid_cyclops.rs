// Generated from the card store by `just card header`: notes go below the end marker.
//! Putrid Cyclops {2}{B}
//! Creature — Zombie Cyclops, 3/3
//!
//! When this creature enters, scry 1, then reveal the top card of your library. This creature gets
//! -X/-X until end of turn, where X is that card's mana value. (To scry 1, look at the top card of
//! your library, then you may put that card on the bottom.)
// End of the generated card header.
// Provisional (unread a1fcb27144c2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PutridCyclops
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .where_x()
        .effect(&sequence(&[
            scry(you(), 1),
            reveal(top_of_library(&you(), 1)),
            modify(
                this(),
                &[Modification::minus_pt_by(
                    &Amount::ManaValue(those()),
                    &Amount::ManaValue(those()),
                )],
                Duration::EndOfTurn,
            ),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then]).refers(&[
        (1, Reference::Name),
        (2, Reference::That(ReferenceNoun::Card)),
    ])])
    .card();
