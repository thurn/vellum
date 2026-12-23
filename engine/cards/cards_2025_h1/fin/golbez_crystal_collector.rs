// Generated from the card store by `just card header`: notes go below the end marker.
//! Golbez, Crystal Collector {U}{B}
//! Legendary Creature — Human Wizard, 1/4
//!
//! Whenever an artifact you control enters, surveil 1.
//! At the beginning of your end step, if you control four or more artifacts, return target creature
//! card from your graveyard to your hand. Then if you control eight or more artifacts, each
//! opponent loses life equal to that card's power.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
);
const ARTIFACTS: Objects = permanents(Filter::All(&[
    Filter::Types(Types::ARTIFACT),
    Filter::Whose(&Players::You),
]));
const FOUR_ARTIFACTS: Condition = Condition::Compare(
    Amount::Count(&ARTIFACTS),
    Comparison::AtLeast,
    Amount::Fixed(4),
);
const EIGHT_ARTIFACTS: Condition = Condition::Compare(
    Amount::Count(&ARTIFACTS),
    Comparison::AtLeast,
    Amount::Fixed(8),
);

pub static CARD: CardDef = Printed::GolbezCrystalCollector
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&surveil(you(), 1)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&FOUR_ARTIFACTS)
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])))
            .effect(&sequence(&[
                return_to_hand(target()),
                if_then(
                    EIGHT_ARTIFACTS,
                    &Effect::LoseLife {
                        player: Players::EachOpponent,
                        amount: Amount::Power(target()),
                    },
                ),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
