// Generated from the card store by `just card header`: notes go below the end marker.
//! Genasi Enforcers {1}{R}
//! Creature — Elemental Shaman, 1/3
//!
//! Myriad (Whenever this creature attacks, for each opponent other than defending player, you may
//! create a token copy that's tapped and attacking that player or a planeswalker they control.
//! Exile the tokens at end of combat.)
//! {1}{R}: Creatures you control named Genasi Enforcers get +1/+0 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GenasiEnforcers
    .abilities(&[
        Ability::myriad(),
        Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Named("Genasi Enforcers"),
            ])),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
