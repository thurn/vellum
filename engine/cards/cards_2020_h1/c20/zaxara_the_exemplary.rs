// Generated from the card store by `just card header`: notes go below the end marker.
//! Zaxara, the Exemplary {1}{B}{G}{U}
//! Legendary Creature — Nightmare Hydra, 2/3
//!
//! Deathtouch
//! {T}: Add two mana of any one color.
//! Whenever you cast a spell with {X} in its mana cost, create a 0/0 green Hydra creature token,
//! then put X +1/+1 counters on it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Zaxara, the Exemplary
static HYDRA: CardDef = Token::HydraToken.card();

pub static CARD: CardDef = Printed::ZaxaraTheExemplary
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(2)),
        Ability::triggered(&Trigger::casts(Players::You, Filter::ManaCostHasX)).effect(&sequence(
            &[
                create_tokens(you(), &HYDRA, 1),
                Effect::AddCounters {
                    objects: those(),
                    kind: CounterKind::PlusOne,
                    count: Amount::TriggeringX,
                },
            ],
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&HYDRA]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Zaxara makes no Hydra for Lightning Bolt")
            .interaction(&[Card::LightningBolt])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::ZaxaraTheExemplary])
            .hand(P0, &[Card::LightningBolt])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::LightningBolt),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::assert(Assertion::Stack { count: 1 }),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Stack { count: 0 }),
            ]),
        Scenario::new("The Hydra gets as many counters as the X of the spell")
            .interaction(&[Card::EndlessOne])
            .battlefield(P0, &[Card::ZaxaraTheExemplary, Card::Forest, Card::Forest])
            .hand(P0, &[Card::EndlessOne])
            .actions(&[
                ME.casts(Card::EndlessOne),
                ME.x(2),
                Resolve,
                ME.counters("Hydra Token", CounterKind::PlusOne, 2),
            ]),
        Scenario::new("With X 0 the Hydra dies")
            .interaction(&[Card::EndlessOne])
            .battlefield(P0, &[Card::ZaxaraTheExemplary])
            .hand(P0, &[Card::EndlessOne])
            .actions(&[
                ME.casts(Card::EndlessOne),
                ME.x(0),
                Resolve,
                ME.controls("Hydra Token", 0),
            ]),
    ];
}
