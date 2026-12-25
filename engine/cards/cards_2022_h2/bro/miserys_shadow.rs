// Generated from the card store by `just card header`: notes go below the end marker.
//! Misery's Shadow {1}{B}
//! Creature — Shade, 2/2
//!
//! If a creature an opponent controls would die, exile it instead.
//! {1}: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread bb7824e2917d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MiserysShadow
    .abilities(&[
        Ability::replacing(&Replacement::put_into(
            &Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
                Filter::InZone(Zone::Battlefield),
            ]),
            Zone::Graveyard,
            Zone::Exile,
        )),
        Ability::activated(Cost::mana(mana("{1}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
