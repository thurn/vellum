// Generated from the card store by `just card header`: notes go below the end marker.
//! Essence of Antiquity {3}{W}{W}
//! Artifact Creature — Golem, 1/10
//!
//! Disguise {2}{W} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn
//! it face up any time for its disguise cost.)
//! When this creature is turned face up, creatures you control gain hexproof until end of turn.
//! Untap them.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EssenceOfAntiquity
    .abilities(&[
        Ability::triggered(&Trigger::TURNED_FACE_UP).effect(&sequence(&[
            modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::AddKeywords(Keywords::HEXPROOF)],
                Duration::EndOfTurn,
            ),
            Effect::Untap(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
        ])),
    ])
    .casting(&[CastingOption::Disguise(Cost::mana(mana("{2}{W}")))])
    .card();
