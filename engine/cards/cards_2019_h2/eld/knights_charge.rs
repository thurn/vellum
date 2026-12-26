// Generated from the card store by `just card header`: notes go below the end marker.
//! Knights' Charge {1}{W}{B}
//! Enchantment
//!
//! Whenever a Knight you control attacks, each opponent loses 1 life and you gain 1 life.
//! {6}{W}{B}, Sacrifice this enchantment: Return all Knight creature cards from your graveyard to
//! the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Knight),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::KnightsCharge
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&sequence(&[
            lose_life(each_opponent(), 1),
            gain_life(you(), 1),
        ])),
        Ability::activated(Cost::of(mana("{6}{W}{B}"), &[CostPart::SACRIFICE])).effect(
            &return_to_battlefield(cards_in(
                Zone::Graveyard,
                &you(),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Knight),
                ]),
            )),
        ),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
