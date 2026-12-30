// Generated from the card store by `just card header`: notes go below the end marker.
//! Shorecrasher Elemental {U}{U}{U}
//! Creature — Elemental, 3/3
//!
//! {U}: Exile this creature, then return it to the battlefield face down under its owner's control.
//! {1}: This creature gets +1/-1 or -1/+1 until end of turn.
//! Megamorph {4}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up
//! any time for its megamorph cost and put a +1/+1 counter on it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShorecrasherElemental
    .abilities(&[
        Ability::activated(Cost::mana(mana("{U}"))).effect(&sequence(&[
            exile(this()),
            Effect::Keyword(&KeywordEffect::FaceDown(FaceDownEffect::ReturnFaceDown(
                those(),
            ))),
        ])),
        Ability::activated(Cost::mana(mana("{1}"))).effect(&one_of(&[
            modify(
                this(),
                &[Modification::ModifyPt(1, -1)],
                Duration::EndOfTurn,
            ),
            modify(
                this(),
                &[Modification::ModifyPt(-1, 1)],
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .casting(&[CastingOption::Megamorph(Cost::mana(mana("{4}{U}")))])
    .card();
