// Generated from the card store by `just card header`: notes go below the end marker.
//! Sothera, the Supervoid {2}{B}{B}
//! Legendary Enchantment
//!
//! Whenever a creature you control dies, each opponent chooses a creature they control and exiles
//! it.
//! At the beginning of your end step, if a player controls no creatures, sacrifice Sothera, then
//! put a creature card exiled with it onto the battlefield under your control with two additional
//! +1/+1 counters on it.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

/// "The number of creatures you control", read for each player in their place.
const CREATURES: Amount = Amount::Count(&permanents_controlled_by(&Players::You, creature()));

/// "A player controls no creatures": whichever player has fewest.
const A_PLAYER_HAS_NO_CREATURES: Condition = Condition::Compare(
    Amount::Fewest(Players::EachPlayer, &CREATURES),
    Comparison::AtMost,
    Amount::Fixed(0),
);

pub static CARD: CardDef = Printed::SotheraTheSupervoid
    .abilities(&[
        Ability::triggered(&Trigger::of(
            TriggerEvent::Dies,
            Subject::A(Filter::All(&[creature(), yours()])),
        ))
        // CR 101.4: each opponent chooses in turn order, then the creatures are exiled at
        // the same time.
        .effect(&sequence(&[
            for_each_player(
                each_opponent(),
                &choose(
                    that_player(),
                    permanents_controlled_by(&Players::ThatPlayer, creature()),
                    Prompt::new(Purpose::Choose).most(1),
                ),
            ),
            exile_linked(those()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&A_PLAYER_HAS_NO_CREATURES)
            .effect(&sequence(&[
                sacrifice(this()),
                choose(
                    you(),
                    matching(&exiled_with_this(), creature()),
                    Prompt::new(Purpose::Look)
                        .most(1)
                        .places(Place::Battlefield, Place::None),
                ),
                put_onto_battlefield(&PutOnto {
                    objects: those(),
                    under: Some(Players::You),
                    tapped: false,
                    linked: false,
                    attacking: None,
                    counters: &[(CounterKind::PlusOne, Amount::Fixed(2))],
                    changed: &[],
                    attacking_if: None,
                    counters_if: None,
                }),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // "A player" is any one of them, each counting the creatures they control themself.
        Scenario::new("An opponent with no creatures is enough to sacrifice Sothera")
            .battlefield(P0, &[Card::SotheraTheSupervoid, Card::GrizzlyBears])
            .actions(&[
                ME.done_attacking(),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.controls(Card::SotheraTheSupervoid, 0),
            ]),
        Scenario::new("Sothera stays while each player controls a creature")
            .battlefield(P0, &[Card::SotheraTheSupervoid, Card::GrizzlyBears])
            .battlefield(P1, &[Card::GrizzlyBears])
            .actions(&[
                ME.done_attacking(),
                advance_to(1, TurnStep::End),
                stack(0),
                ME.controls(Card::SotheraTheSupervoid, 1),
            ]),
    ];
}
