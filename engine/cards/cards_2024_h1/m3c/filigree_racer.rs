// Generated from the card store by `just card header`: notes go below the end marker.
//! Filigree Racer {3}{R}
//! Artifact — Vehicle, 5/5
//!
//! When this Vehicle enters, you get {E}{E}{E}{E} (four energy counters).
//! Whenever this Vehicle attacks, you may pay {E}{E}. When you do, target instant or sorcery card
//! in your graveyard gains jump-start until end of turn. (You may cast that card from your
//! graveyard by discarding a card in addition to paying its other costs. Then exile it.)
//! Crew 1
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FiligreeRacer
    .abilities(&[
        when_enters(&add_player_counters(you(), CounterKind::Energy, 4)),
        Ability::triggered(&Trigger::ATTACKS).effect(&sequence(&[
            may_pay_cost(
                you(),
                Cost::of_parts(&[CostPart::PayCounters(CounterKind::Energy, 2)]),
            ),
            Effect::Reflexive {
                condition: Some(Condition::Did),
                ability: AbilityIx::new(2),
                carrying: None,
                object: None,
            },
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                instant_or_sorcery(),
                yours(),
            ])))
            .effect(&modify(
                target(),
                &[Modification::GrantJumpStart],
                Duration::EndOfTurn,
            )),
        Ability::crew(1),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RACER: &str = Card::FiligreeRacer;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Filigree Racer enters with four energy")
            .hand(P0, &[RACER])
            .battlefield(P0, &[Card::Mountain; 4])
            .actions(&[
                ME.casts(RACER),
                Resolve,
                Resolve,
                ME.player_counters(CounterKind::Energy, 4),
            ]),
        Scenario::new("Filigree Racer grants jump-start after paying energy")
            .interaction(&[Card::LightningBolt])
            .hand(P0, &[Card::Forest])
            .battlefield(P0, &[RACER, Prop::Vanilla, Card::Mountain])
            .player_counters(
                P0,
                &[Counters {
                    kind: CounterKind::Energy,
                    count: 4,
                }],
            )
            .graveyard(P0, &[Card::LightningBolt])
            .actions(&[
                ME.activates(RACER, 3),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(RACER),
                Resolve,
                ME.yes(),
                ME.player_counters(CounterKind::Energy, 2),
                Resolve,
                Action::Cast {
                    player: P0,
                    card: Card::LightningBolt,
                    face: FaceIx::FRONT,
                    costs: Castings::NONE.with_keyed(0),
                },
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
                ME.has(Zone::Exile, Card::LightningBolt, 1),
            ]),
        Scenario::new("Declining to pay energy does not trigger the reflexive jump-start grant")
            .interaction(&[Card::LightningBolt])
            .battlefield(P0, &[RACER, Prop::Vanilla])
            .player_counters(
                P0,
                &[Counters {
                    kind: CounterKind::Energy,
                    count: 2,
                }],
            )
            .graveyard(P0, &[Card::LightningBolt])
            .actions(&[
                ME.activates(RACER, 3),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(RACER),
                Resolve,
                ME.no(),
                ME.player_counters(CounterKind::Energy, 2),
                stack(0),
            ]),
        Scenario::new("Removing Filigree Racer before payment still allows the reflexive trigger")
            .interaction(&[Card::LightningBolt, Card::Shatter])
            .battlefield(P0, &[RACER, Prop::Vanilla, Card::Mountain])
            .battlefield(P1, &[Card::Mountain, Card::Mountain])
            .hand(P1, &[Card::Shatter])
            .player_counters(
                P0,
                &[Counters {
                    kind: CounterKind::Energy,
                    count: 2,
                }],
            )
            .graveyard(P0, &[Card::LightningBolt])
            .actions(&[
                ME.activates(RACER, 3),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.passes(),
                ME.attacks_with(RACER),
                THEM.casts(Card::Shatter),
                Resolve,
                ME.has(Zone::Graveyard, RACER, 1),
                Resolve,
                ME.yes(),
                Resolve,
                ME.player_counters(CounterKind::Energy, 0),
                ME.has(Zone::Graveyard, Card::LightningBolt, 1),
            ]),
    ];
}
