// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyfisher Spider {2}{B}{G}
//! Creature — Spider, 3/3
//!
//! Reach
//! When this creature enters, you may sacrifice another creature. When you do, destroy target
//! nonland permanent.
//! When this creature dies, you may gain 1 life for each creature card in your graveyard. If you
//! do, exile this card from your graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkyfisherSpider
    .keywords(Keywords::REACH)
    .abilities(&[
        when_enters(&sequence(&[
            may(
                you(),
                &sacrifice_another(you(), Filter::Types(Types::CREATURE)),
            ),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::LAND)),
            ))
            .effect(&destroy(target())),
        Ability::triggered(&Trigger::DIES).effect(&sequence(&[
            may(
                you(),
                &Effect::GainLife {
                    player: you(),
                    amount: Amount::Count(&cards_in(
                        Zone::Graveyard,
                        &Players::You,
                        Filter::Types(Types::CREATURE),
                    )),
                },
            ),
            if_then(
                Condition::Did,
                &exile(Objects::TriggeredOnIn(Zone::Graveyard)),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
