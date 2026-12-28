// Generated from the card store by `just card header`: notes go below the end marker.
//! Sarek, Federation Ambassador {1}{G}{W}{U}
//! Legendary Creature — Vulcan Advisor, 0/5
//!
//! Federation — At the beginning of combat on your turn, draw a card for every five creature types
//! among non-Borg creatures you control. If you draw three or more cards this way, put two +1/+1
//! counters on each creature you control.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FEDERATION: Amount = Amount::Distinct(
    Quality::CreatureType,
    &permanents(Filter::All(&[
        creature(),
        yours(),
        Filter::Not(&Filter::Subtype(Subtype::Borg)),
    ])),
);

pub static CARD: CardDef = Printed::SarekFederationAmbassador
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[
                Effect::Draw {
                    player: you(),
                    count: Amount::DividedBy {
                        of: &FEDERATION,
                        by: 5,
                    },
                },
                if_then(
                    Condition::Compare(Amount::ThatMany, Comparison::AtLeast, Amount::Fixed(3)),
                    &add_counters(permanents(creature_you_control()), CounterKind::PlusOne, 2),
                ),
            ]),
        ),
    ])
    .flavor_words(&[FlavorWord::new(0, "Federation")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SELF: &str = Card::SarekFederationAmbassador;

    pub const SCENARIOS: &[Scenario] =
        &[Scenario::new("five creature types draw one card at combat")
            .battlefield(P0, &[SELF, Prop::Vanilla, Prop::FlashCreature])
            .library(P0, &[Card::Island; 4])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                Resolve,
                ME.has(Zone::Hand, Card::Island, 1),
            ])];
}
