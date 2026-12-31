// Generated from the card store by `just card header`: notes go below the end marker.
//! Unleash the Inferno {1}{B}{R}{G}
//! Instant
//!
//! Unleash the Inferno deals 7 damage to target creature or planeswalker. When it deals excess
//! damage this way, destroy target artifact or enchantment an opponent controls with mana value
//! less than or equal to that amount of excess damage.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnleashTheInferno
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]),
            ))
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(7),
                },
                reflexive_carrying(
                    Condition::Compare(
                        Amount::ExcessDamage(target()),
                        Comparison::AtLeast,
                        Amount::Fixed(1),
                    ),
                    1,
                    &Amount::ExcessDamage(target()),
                ),
            ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::ARTIFACT.union(Types::ENCHANTMENT)),
                Filter::Whose(&Players::EachOpponent),
                Filter::stat(
                    Stat::ManaValue,
                    Comparison::AtMost,
                    StatValue::Amount(&Amount::Carried),
                ),
            ])))
            .effect(&destroy(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Unleash the Inferno's excess damage reaches Crucible of Worlds, not Vedalken Orrery",
    )
    .interaction(&[
        Card::CrucibleOfWorlds,
        Card::StoneGolem,
        Card::VedalkenOrrery,
    ])
    .seed(0)
    .at(1, P0, TurnStep::Untap)
    .battlefield(
        P0,
        &[Card::Island, Card::Swamp, Card::Mountain, Card::Forest],
    )
    .hand(P0, &[Card::UnleashTheInferno])
    .library(P0, &[Card::Island; 20])
    .battlefield(
        P1,
        &[
            Card::StoneGolem,
            Card::CrucibleOfWorlds,
            Card::VedalkenOrrery,
        ],
    )
    .library(P1, &[Card::Island; 20])
    .actions(&[
        Action::pass(P0),
        Action::pass(P0),
        Action::cast(P0, Card::UnleashTheInferno),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::BeginningOfCombat,
        },
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Graveyard,
            card: Some(Card::UnleashTheInferno),
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P1,
            zone: Zone::Graveyard,
            card: Some(Card::StoneGolem),
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P1,
            zone: Zone::Graveyard,
            card: Some(Card::CrucibleOfWorlds),
            count: 1,
        }),
        Action::assert(Assertion::Controls {
            player: P1,
            card: Card::VedalkenOrrery,
            count: 1,
        }),
    ])];
}
