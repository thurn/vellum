// Generated from the card store by `just card header`: notes go below the end marker.
//! Khârn the Betrayer {3}{R}
//! Legendary Creature — Astartes Berserker, 5/1
//!
//! Berzerker — Khârn the Betrayer attacks or blocks each combat if able.
//! Sigil of Corruption — When you lose control of Khârn the Betrayer, draw two cards.
//! The Betrayer — If damage would be dealt to Khârn the Betrayer, prevent that damage and an
//! opponent of your choice gains control of it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KharnTheBetrayer
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::This),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BlocksAnyIfAble(Objects::This),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::LOSES_CONTROL).effect(&draw(you(), 2)),
        Ability::replacing(&Replacement::prevents_damage_and_gives_to_opponent()),
    ])
    .flavor_words(&[
        FlavorWord::new(0, "Berzerker"),
        FlavorWord::new(2, "Sigil of Corruption"),
        FlavorWord::new(3, "The Betrayer"),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KHARN: &str = Card::KharnTheBetrayer;

    pub const SCENARIOS: &[Scenario] = &[
        // Both blockers' damage is one event, so Khârn changes hands once.
        Scenario::new("Khârn attacks, and two blockers' damage gives it to the opponent once")
            .battlefield(P0, &[KHARN])
            .battlefield(P1, &[Prop::GreenCreature, Prop::Vanilla])
            .library(
                P0,
                &[Card::Island, Card::Island, Card::Island, Card::Island],
            )
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                // Khârn has to attack, so its controller is asked nothing.
                THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
                ME.chooses(DecisionKind::DamageDivision, Prop::Vanilla),
                ME.chooses(DecisionKind::DamageDivision, Prop::GreenCreature),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.controls(KHARN, 1),
                ME.has_cards(Zone::Hand, 2),
                THEM.life(20),
            ]),
        Scenario::new(
            "damage from a spell gives Khârn to the opponent, and its old controller draws",
        )
        .interaction(&[Card::Shock])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[KHARN])
        .battlefield(P1, &[Card::Mountain])
        .library(
            P0,
            &[Card::Island, Card::Island, Card::Island, Card::Island],
        )
        .hand(P1, &[Card::Shock])
        .actions(&[
            THEM.casts(Card::Shock),
            THEM.targets(KHARN),
            Resolve,
            THEM.controls(KHARN, 1),
            stack(1),
            Resolve,
            ME.has_cards(Zone::Hand, 2),
            THEM.has_cards(Zone::Hand, 0),
        ]),
    ];
}
