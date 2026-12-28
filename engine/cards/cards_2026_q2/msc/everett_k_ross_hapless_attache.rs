// Generated from the card store by `just card header`: notes go below the end marker.
//! Everett K. Ross, Hapless Attaché {2}{W}
//! Legendary Creature — Human Advisor, 1/3
//!
//! Commander creatures you control get +1/+1 and have lifelink.
//! Whenever an opponent attacks you with two or more creatures, draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EverettKRossHaplessAttache
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Commander,
            ])),
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::LIFELINK),
            ],
        }),
        Ability::triggered(
            &const {
                Trigger::attack_with(
                    Players::EachOpponent,
                    creature(),
                    Declared::at_least(2).at_you(),
                )
            },
        )
        .effect(&draw(you(), 1)),
    ])
    .card();
