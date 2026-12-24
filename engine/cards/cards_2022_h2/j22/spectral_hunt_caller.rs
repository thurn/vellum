// Generated from the card store by `just card header`: notes go below the end marker.
//! Spectral Hunt-Caller {4}{G}
//! Creature — Wolf Spirit, 4/4
//!
//! {5}{G}: Creatures you control get +1/+1 and gain trample until end of turn.
// End of the generated card header.
// Provisional (unread aec265227b51, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpectralHuntCaller
    .abilities(&[
        Ability::activated(Cost::mana(mana("{5}{G}"))).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
