// Generated from the card store by `just card header`: notes go below the end marker.
//! Chakra Meditation {2}{U}
//! Enchantment
//!
//! When this enchantment enters, return up to one target instant or sorcery card from your
//! graveyard to your hand.
//! Whenever you cast an instant or sorcery spell, draw a card. Then discard a card unless there are
//! three or more Lesson cards in your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChakraMeditation
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::AnyOf(&[
                    Filter::All(&[Filter::Types(Types::INSTANT), Filter::Whose(&Players::You)]),
                    Filter::All(&[Filter::Types(Types::SORCERY), Filter::Whose(&Players::You)]),
                ]),
            ))
            .effect(&return_to_hand(target())),
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).effect(&sequence(
            &[
                draw(you(), 1),
                if_then(
                    Condition::Compare(
                        Amount::Count(&cards_in(
                            Zone::Graveyard,
                            &Players::You,
                            Filter::Subtype(Subtype::Lesson),
                        )),
                        Comparison::LessThan,
                        Amount::Fixed(3),
                    ),
                    &discard(you(), 1),
                ),
            ],
        )),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::StopThen])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
