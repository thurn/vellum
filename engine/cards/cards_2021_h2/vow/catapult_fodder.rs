// Generated from the card store by `just card header`: notes go below the end marker.
//! Catapult Fodder {2}{B}
//! Creature — Zombie, 1/5
//!
//! At the beginning of combat on your turn, if you control three or more creatures that each have
//! toughness greater than their power, transform this creature.
//!
//! Catapult Captain
//! Creature — Zombie, 2/6
//!
//! {2}{B}, {T}, Sacrifice another creature: Target opponent loses life equal to the sacrificed
//! creature's toughness.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::CatapultFodder,
    PrintedShape::CatapultFodder,
    &[
        Printed::CatapultFodder.abilities(&[Ability::triggered(&Trigger::step(
            TurnStep::BeginningOfCombat,
            Players::You,
        ))
        .only_if(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
                Filter::Stat {
                    stat: Stat::Toughness,
                    cmp: Comparison::MoreThan,
                    value: StatValue::OwnPower,
                },
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(3),
        ))
        .effect(&transform(this()))]),
        Printed::CatapultCaptain.abilities(&[Ability::activated(Cost::of(
            mana("{2}{B}"),
            &[
                CostPart::TAP,
                CostPart::sacrifice_another(Filter::Types(Types::CREATURE)),
            ],
        ))
        .target(&TargetSpec::opponent())
        .effect(&Effect::LoseLife {
            player: target_player(),
            amount: Amount::Toughness(Objects::Paid(CostAction::Sacrifice)),
        })]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
