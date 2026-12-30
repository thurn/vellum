// Generated from the card store by `just card header`: notes go below the end marker.
//! Xira, the Golden Sting {1}{B}{R}{G}
//! Legendary Creature — Insect Assassin, 3/3
//!
//! Flying, haste
//! Whenever Xira attacks, put an egg counter on another target creature without an egg counter on
//! it. When that creature dies, if it has an egg counter on it, draw a card and create a 1/1 black
//! Insect creature token with flying.
// End of the generated card header.

use crate::prelude::*;
use vellum_card::Subject;

// Token printings as made by: Xira, the Golden Sting
static INSECT: CardDef = Token::InsectToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::XiraTheGoldenSting
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Not(&Filter::WithCounter(Some(CounterKind::Egg))),
                    ]),
                )
                .other(),
            )
            .effect(&sequence(&[
                add_counters(target(), CounterKind::Egg, 1),
                delay_with(1, target()),
            ])),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Dies,
            Subject::Carried(Filter::Types(Types::CREATURE)),
        ))
        .only_if(&Condition::Is(
            Objects::TriggeredOn,
            with_counter(CounterKind::Egg),
        ))
        .effect(&sequence(&[draw(you(), 1), create_tokens(you(), &INSECT, 1)])),
    ])
    .card()
    .creating(&[&INSECT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
