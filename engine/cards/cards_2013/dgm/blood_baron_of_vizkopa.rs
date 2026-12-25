// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood Baron of Vizkopa {3}{W}{B}
//! Creature — Vampire, 4/4
//!
//! Lifelink, protection from white and from black
//! As long as you have 30 or more life and an opponent has 10 or less life, this creature gets
//! +6/+6 and has flying.
// End of the generated card header.
// Provisional (unread f40636efce0d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodBaronOfVizkopa
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::WHITE.union(Colors::BLACK),
            ))],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::All(&[
                Condition::Compare(
                    Amount::Life(Players::You),
                    Comparison::AtLeast,
                    Amount::Fixed(30),
                ),
                Condition::Compare(
                    Amount::Fewest(Players::EachOpponent, &Amount::Life(Players::You)),
                    Comparison::AtMost,
                    Amount::Fixed(10),
                ),
            ])),
            modifications: &[
                Modification::ModifyPt(6, 6),
                Modification::AddKeywords(Keywords::FLYING),
            ],
        }),
    ])
    .card();
