// Generated from the card store by `just card header`: notes go below the end marker.
//! March of the World Ooze {3}{G}{G}{G}
//! Enchantment
//!
//! Creatures you control have base power and toughness 6/6 and are Oozes in addition to their other
//! types.
//! Whenever an opponent casts a spell, if it's not their turn, you create a 3/3 green Elephant
//! creature token.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ELEPHANT: CardDef = Token::ElephantTokenG33.card();

pub static CARD: CardDef = Printed::MarchOfTheWorldOoze
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[
                Modification::SetBasePt(&Amount::Fixed(6), &Amount::Fixed(6)),
                Modification::AddSubtype(Subtype::Ooze),
            ],
        }),
        Ability::triggered(&Trigger::casts(Players::EachOpponent, Filter::Any))
            .only_if(&Condition::Not(&Condition::TurnOf(Players::ThatPlayer)))
            .effect(&create_tokens(Players::You, &ELEPHANT, 1)),
    ])
    .card()
    .creating(&[&ELEPHANT]);
