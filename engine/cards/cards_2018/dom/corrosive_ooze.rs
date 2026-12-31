// Generated from the card store by `just card header`: notes go below the end marker.
//! Corrosive Ooze {1}{G}
//! Creature — Ooze, 2/2
//!
//! Whenever this creature blocks or becomes blocked by an equipped creature, destroy all Equipment
//! attached to that creature at end of combat.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CorrosiveOoze
    .abilities(&[
        Ability::triggered(&Trigger::blocks_or_becomes_blocked_by(&Filter::All(&[
            creature(),
            Filter::Equipped,
        ])))
        .effect(&delay_with(1, Objects::TriggeredOn)),
        Ability::triggered(
            &const { Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next() },
        )
        .effect(&destroy(permanents(Filter::All(&[
            Filter::Subtype(Subtype::Equipment),
            Filter::AttachedTo(&Objects::Carried),
        ])))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const OOZE: &str = Card::CorrosiveOoze;
    const LIONS: &str = Card::SavannahLions;
    const SWORD: &str = Card::ShortSword;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Corrosive Ooze destroys the Short Sword on the creature that blocks it")
            .interaction(&[Card::AcolyteOfXathrid, Card::ShortSword])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::CorrosiveOoze])
            .library(P0, &[Card::Island; 20])
            .battlefield(
                P1,
                &[Card::AcolyteOfXathrid, Card::ShortSword, Card::Wastes],
            )
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::activate(P1, Card::ShortSword, 1),
                Action::pass(P1),
                Action::answer(P1, DecisionKind::Attacker, Pick::Done),
                Action::pass(P1),
                Action::pass(P0),
                Action::choose(P0, DecisionKind::Attacker, Card::CorrosiveOoze),
                Action::choose(P1, DecisionKind::Blocker, Card::AcolyteOfXathrid),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::CorrosiveOoze,
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(Card::AcolyteOfXathrid),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(Card::ShortSword),
                    count: 1,
                }),
            ]),
        Scenario::new("Corrosive Ooze destroys the Equipment after both creatures die")
            .interaction(&[LIONS, SWORD])
            .battlefield(P0, &[LIONS, SWORD, Prop::Equipment, Card::Plains])
            .battlefield(P1, &[OOZE])
            .actions(&[
                ME.activates(SWORD, 1),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(LIONS),
                THEM.chooses(DecisionKind::Blocker, OOZE),
                advance_to(1, TurnStep::DeclareBlockers),
                Resolve,
                advance_to(1, TurnStep::EndOfCombat),
                ME.has(Zone::Graveyard, LIONS, 1),
                THEM.has(Zone::Graveyard, OOZE, 1),
                ME.controls(SWORD, 1),
                Resolve,
                ME.has(Zone::Graveyard, SWORD, 1),
                ME.controls(Prop::Equipment, 1),
            ]),
        Scenario::new(
            "Corrosive Ooze remembers a creature killed before the block trigger resolves",
        )
        .interaction(&[LIONS, SWORD, Card::LightningStrike])
        .battlefield(
            P0,
            &[LIONS, SWORD, Card::Plains, Card::Mountain, Card::Mountain],
        )
        .battlefield(P1, &[OOZE])
        .hand(P0, &[Card::LightningStrike])
        .actions(&[
            ME.activates(SWORD, 1),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(LIONS),
            ME.passes(),
            THEM.chooses(DecisionKind::Blocker, OOZE),
            advance_to(1, TurnStep::DeclareBlockers),
            ME.casts(Card::LightningStrike),
            ME.targets(LIONS),
            Resolve,
            ME.has(Zone::Graveyard, LIONS, 1),
            Resolve,
            advance_to(1, TurnStep::EndOfCombat),
            ME.controls(SWORD, 1),
            Resolve,
            ME.has(Zone::Graveyard, SWORD, 1),
        ]),
        Scenario::new("Corrosive Ooze does not trigger for an unequipped blocker")
            .battlefield(P0, &[OOZE])
            .battlefield(P1, &[Prop::GreenCreature])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(OOZE),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                advance_to(1, TurnStep::DeclareBlockers),
                stack(0),
            ]),
        Scenario::new(
            "An attacking Corrosive Ooze destroys the unshielded Equipment on its blocker",
        )
        .interaction(&[SWORD, Card::WeldingJar])
        .battlefield(
            P0,
            &[
                Prop::GreenCreature,
                SWORD,
                Prop::Equipment,
                Card::WeldingJar,
                Card::Plains,
                Card::Plains,
            ],
        )
        .battlefield(P1, &[OOZE])
        .library(P1, &[Card::Island; 3])
        .actions(&[
            ME.activates(SWORD, 1),
            Resolve,
            ME.activates(Prop::Equipment, 1),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            ME.passes(),
            THEM.attacks_with(OOZE),
            ME.passes(),
            ME.chooses(DecisionKind::Blocker, Prop::GreenCreature),
            advance_to(2, TurnStep::DeclareBlockers),
            Resolve,
            advance_to(2, TurnStep::EndOfCombat),
            THEM.passes(),
            ME.activates(Card::WeldingJar, 0),
            ME.targets(SWORD),
            Resolve,
            ME.controls(SWORD, 1),
            ME.tapped(SWORD, 1),
            ME.has(Zone::Graveyard, Prop::Equipment, 1),
        ]),
    ];
}
