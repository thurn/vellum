// Generated from the card store by `just card header`: notes go below the end marker.
//! Stormchaser Chimera {2}{U}{R}
//! Creature — Chimera, 2/3
//!
//! Flying
//! {2}{U}{R}: Scry 1, then reveal the top card of your library. This creature gets +X/+0 until end
//! of turn, where X is that card's mana value. (To scry 1, look at the top card of your library,
//! then you may put that card on the bottom.)
// End of the generated card header.
// Provisional (unread 3ec1fd48774d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StormchaserChimera
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{U}{R}")))
        .where_x()
        .effect(&sequence(&[
            scry(you(), 1),
            reveal(top_of_library(&you(), 1)),
            modify(
                this(),
                &[Modification::plus_pt_by(
                    &Amount::ManaValue(those()),
                    &Amount::Fixed(0),
                )],
                Duration::EndOfTurn,
            ),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then])
        .refers(&[(1, Reference::That(ReferenceNoun::Card))])])
    .card();
