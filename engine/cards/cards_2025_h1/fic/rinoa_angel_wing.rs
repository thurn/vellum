// Generated from the card store by `just card header`: notes go below the end marker.
//! Rinoa, Angel Wing {2}{W}
//! Legendary Creature — Human Rebel Warlock, 2/4
//!
//! At the beginning of combat on your turn, creatures you control with flying get +1/+1 and gain
//! vigilance until end of turn.
//! Whenever one or more attacking creatures you control die, you may return one of them to the
//! battlefield tapped under its owner's control with a flying counter on it. Do this only once each
//! turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{PutOnto, Subject};

const ATTACKING_CREATURE_YOU_CONTROL: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    Filter::Attacking,
]);

const DIES_TRIGGER: Trigger = Trigger::of(
    TriggerEvent::Dies,
    Subject::A(ATTACKING_CREATURE_YOU_CONTROL),
)
.batched();

pub static CARD: CardDef = Printed::RinoaAngelWing
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Keywords(Keywords::FLYING),
                ])),
                &[
                    Modification::ModifyPt(1, 1),
                    Modification::AddKeywords(Keywords::VIGILANCE),
                ],
                Duration::EndOfTurn,
            ),
        ),
        Ability::triggered(&DIES_TRIGGER)
            .do_only_once_each_turn()
            .effect(&sequence(&[
                may_choose(
                    you(),
                    Objects::Carried,
                    Prompt::new(Purpose::Choose).most(1),
                ),
                put_onto_battlefield(&PutOnto {
                    tapped: true,
                    counters: &[(CounterKind::Flying, Amount::Fixed(1))],
                    ..onto_battlefield(those())
                }),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RINOA: &str = Card::RinoaAngelWing;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Beginning of combat boosts fliers with +1/+1 and vigilance until end of turn",
        )
        .battlefield(P0, &[RINOA, Prop::Flier, Prop::Vanilla])
        .actions(&[
            ME.attacks_with(Prop::Flier),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            ME.pt(Prop::Flier, 4, 2),
            ME.pt(Prop::Vanilla, 2, 1),
            ME.tapped(Prop::Flier, 0),
            THEM.life(16),
            advance_to(2, TurnStep::PrecombatMain),
            ME.pt(Prop::Flier, 3, 1),
        ]),
        Scenario::new(
            "When two attacking creatures die together, Rinoa returns one tapped with a flying counter",
        )
        .battlefield(P0, &[RINOA, Prop::Vanilla, Prop::GreenCreature])
        .battlefield(P1, &[Prop::GreenWhiteCreature, Prop::FlashCreature])
        .actions(&[
            ME.attacks_with(Prop::Vanilla),
            ME.attacks_with(Prop::GreenCreature),
            ME.done_attacking(),
            THEM.chooses(DecisionKind::Blocker, Prop::GreenWhiteCreature),
            THEM.chooses(DecisionKind::BlockTarget, Prop::Vanilla),
            THEM.chooses(DecisionKind::Blocker, Prop::FlashCreature),
            THEM.chooses(DecisionKind::BlockTarget, Prop::GreenCreature),
            ME.yes(),
            ME.picks(Prop::GreenCreature),
            ME.controls(Prop::GreenCreature, 1),
            ME.tapped(Prop::GreenCreature, 1),
            ME.counters(Prop::GreenCreature, CounterKind::Flying, 1),
            ME.has(Zone::Graveyard, Prop::Vanilla, 1),
            ME.controls(Prop::Vanilla, 0),
        ]),
        Scenario::new("Declining the return does not consume do this only once each turn")
            .interaction(&[Card::LightningBolt])
            .at(1, P0, TurnStep::BeginningOfCombat)
            .battlefield(
                P0,
                &[RINOA, Prop::Vanilla, Prop::GreenCreature, Prop::FlashCreature],
            )
            .battlefield(
                P1,
                &[Prop::GreenWhiteCreature, Prop::GreenCreature, Card::Mountain],
            )
            .hand(P1, &[Card::LightningBolt])
            .actions(&[
                THEM.passes(),
                ME.attacks_with(Prop::Vanilla),
                ME.attacks_with(Prop::GreenCreature),
                ME.attacks_with(Prop::FlashCreature),
                ME.done_attacking(),
                THEM.casts(Card::LightningBolt),
                THEM.targets(Prop::Vanilla),
                ME.no(),
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenWhiteCreature),
                THEM.chooses(DecisionKind::BlockTarget, Prop::GreenCreature),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                THEM.chooses(DecisionKind::BlockTarget, Prop::FlashCreature),
                ME.yes(),
                ME.picks(Prop::GreenCreature),
                ME.controls(Prop::GreenCreature, 1),
                ME.tapped(Prop::GreenCreature, 1),
                ME.counters(Prop::GreenCreature, CounterKind::Flying, 1),
                ME.has(Zone::Graveyard, Prop::FlashCreature, 1),
            ]),
        Scenario::new(
            "When Rinoa attacks and dies alongside another attacker, she can return herself",
        )
        .interaction(&[Card::ChargingRhino])
        .battlefield(P0, &[RINOA, Prop::Vanilla])
        .battlefield(P1, &[Card::ChargingRhino, Prop::GreenCreature])
        .actions(&[
            ME.attacks_with(RINOA),
            ME.attacks_with(Prop::Vanilla),
            THEM.chooses(DecisionKind::Blocker, Card::ChargingRhino),
            THEM.chooses(DecisionKind::BlockTarget, RINOA),
            THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
            THEM.chooses(DecisionKind::BlockTarget, Prop::Vanilla),
            ME.yes(),
            ME.picks(RINOA),
            ME.controls(RINOA, 1),
            ME.tapped(RINOA, 1),
            ME.counters(RINOA, CounterKind::Flying, 1),
            ME.has(Zone::Graveyard, Prop::Vanilla, 1),
        ]),
    ];
}
