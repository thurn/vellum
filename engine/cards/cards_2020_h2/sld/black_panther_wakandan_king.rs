// Generated from the card store by `just card header`: notes go below the end marker.
//! Black Panther, Wakandan King {G}{W}
//! Legendary Creature — Human Noble Hero, 2/2
//!
//! First strike
//! Survey the Realm — Whenever Black Panther or another creature you control enters, put a +1/+1
//! counter on target land you control.
//! Mine Vibranium — {3}: Move all +1/+1 counters from target land you control onto target creature.
//! If one or more +1/+1 counters are moved this way, you gain that much life and draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::BlackPantherWakandanKing
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::triggered(&TRIGGER_0)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::mana(mana("{3}")))
            .targeting(&[
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
                ),
                TargetSpec::creature(),
            ])
            .effect(&sequence(&[
                Effect::Keyword(&KeywordEffect::MoveAllCountersOfKind {
                    from: target(),
                    to: nth_target(1),
                    kind: CounterKind::PlusOne,
                }),
                Effect::If {
                    condition: Condition::Did,
                    then: &sequence(&[
                        Effect::GainLife {
                            player: you(),
                            amount: Amount::ThatMany,
                        },
                        draw(you(), 1),
                    ]),
                    otherwise: None,
                },
            ])),
    ])
    .flavor_words(&[
        FlavorWord::new(0, "Survey the Realm"),
        FlavorWord::new(1, "Mine Vibranium"),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
