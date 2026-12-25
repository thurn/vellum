// Generated from the card store by `just card header`: notes go below the end marker.
//! Pyric Salamander {1}{R}
//! Creature — Salamander, 1/1
//!
//! {R}: This creature gets +1/+0 until end of turn. Sacrifice this creature at the beginning of the
//! next end step.
// End of the generated card header.
// Provisional (unread 824be78d7a13, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PyricSalamander
    .abilities(&[
        Ability::activated(Cost::mana(mana("{R}"))).effect(&sequence(&[
            modify(this(), &[Modification::ModifyPt(1, 0)], Duration::EndOfTurn),
            delay(1),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(this())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();
