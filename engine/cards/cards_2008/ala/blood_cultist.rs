// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood Cultist {1}{B}{R}
//! Creature — Human Wizard, 1/1
//!
//! {T}: This creature deals 1 damage to target creature.
//! Whenever a creature dealt damage by this creature this turn dies, put a +1/+1 counter on this
//! creature.
// End of the generated card header.
// Provisional (unread 134f666cdffe, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::DealtDamageByThisThisTurn,
    ])),
);

pub static CARD: CardDef = Printed::BloodCultist
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(1),
            }),
        Ability::triggered(&TRIGGER_0).effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Blood Cultist grows when a creature it damaged in combat dies")
            .interaction(&[Card::IndulgentAristocrat])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &["Mountain", "Mountain", "Swamp"])
            .hand(P0, &["Blood Cultist"])
            .library(P0, &["Island"; 20])
            .battlefield(P1, &["Devilthorn Fox", "Indulgent Aristocrat"])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::cast(P0, "Blood Cultist"),
                Action::pass(P1),
                Action::answer(P1, DecisionKind::Attacker, Pick::Done),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P0),
                Action::activate(P0, "Blood Cultist", 0),
                Action::choose(P0, DecisionKind::Target, "Devilthorn Fox"),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P1),
                Action::answer(P1, DecisionKind::Attacker, Pick::Done),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::choose(P0, DecisionKind::Attacker, "Blood Cultist"),
                Action::choose(P1, DecisionKind::Blocker, "Indulgent Aristocrat"),
                Action::AdvanceTo {
                    turn: 5,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some("Devilthorn Fox"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some("Indulgent Aristocrat"),
                    count: 1,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: "Blood Cultist",
                    token: false,
                    power: 3,
                    toughness: 3,
                }),
            ]),
        Scenario::new("Blood Cultist gets no counter from a creature it never damaged")
            .interaction(&[Card::LightningBolt, Card::ShamblingGhoul])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &["Mountain", "Mountain", "Mountain", "Swamp"])
            .hand(P0, &["Blood Cultist", "Lightning Bolt"])
            .library(P0, &["Island"; 20])
            .battlefield(P1, &["Shambling Ghoul"])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::cast(P0, "Blood Cultist"),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P0),
                Action::answer(P1, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::activate(P0, "Blood Cultist", 0),
                Action::choose(P0, DecisionKind::Target, "Shambling Ghoul"),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, "Lightning Bolt"),
                Action::choose(P0, DecisionKind::Target, "Shambling Ghoul"),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some("Shambling Ghoul"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Lightning Bolt"),
                    count: 1,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: "Blood Cultist",
                    token: false,
                    power: 2,
                    toughness: 2,
                }),
            ]),
    ];
}
