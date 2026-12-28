// Generated from the card store by `just card header`: notes go below the end marker.
//! Tribal Forcemage {1}{G}
//! Creature — Elf Wizard, 1/1
//!
//! Morph {1}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
//! When this creature is turned face up, creatures of the creature type of your choice get +2/+2
//! and gain trample until end of turn.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TribalForcemage
    .abilities(&[
        Ability::triggered(&Trigger::TURNED_FACE_UP).effect(&sequence(&[
            choose_value(you(), ChosenKind::CreatureType),
            modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Chosen(ChosenKind::CreatureType),
                ])),
                &[
                    Modification::ModifyPt(2, 2),
                    Modification::AddKeywords(Keywords::TRAMPLE),
                ],
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{1}{G}")))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
