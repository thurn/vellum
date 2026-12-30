// Generated from the card store by `just card header`: notes go below the end marker.
//! Gorm the Great {3}{G}
//! Legendary Creature — Giant Warrior, 2/7
//!
//! Partner with Virtus the Veiled (When this creature enters, target player may put Virtus into
//! their hand from their library, then shuffle.)
//! Vigilance
//! Gorm must be blocked if able, and Gorm must be blocked by two or more creatures if able.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GormTheGreat
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::PartnerWith("Virtus the Veiled")),
        partner_with_trigger(&may(
            target_player(),
            &partner_with_search("Virtus the Veiled"),
        )),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustBeBlocked(this()),
            when: When::AsUsual,
        }),
        Ability::rule_change(&blocked_by(this(), BlockedBy::AtLeastIfAble(2)))
            .in_paragraph_before(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GORM: &str = Card::GormTheGreat;

    pub const SCENARIOS: &[Scenario] = &[
        // "If only one creature can block Gorm the Great, that creature does so."
        Scenario::new("the only creature that can block Gorm does so")
            .battlefield(P0, &[GORM])
            .battlefield(P1, &[Prop::GreenCreature])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(GORM),
                advance_to(1, TurnStep::PostcombatMain),
                ME.tapped(GORM, 0),
                THEM.controls(Prop::GreenCreature, 0),
                THEM.life(20),
            ]),
        // Two of the three have to block. With two declared, the third may stay out.
        Scenario::new("two of three creatures have to block Gorm and the third may")
            .battlefield(P0, &[GORM])
            .battlefield(
                P1,
                &[Prop::Vanilla, Prop::GreenCreature, Prop::GreenWhiteCreature],
            )
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(GORM),
                THEM.deciding(DecisionKind::Blocker, 3),
                THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
                THEM.deciding(DecisionKind::Blocker, 2),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                THEM.deciding(DecisionKind::Blocker, 2),
                THEM.answers(DecisionKind::Blocker, Pick::Done),
                ME.chooses(DecisionKind::DamageDivision, Prop::GreenCreature),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.controls(Prop::Vanilla, 1),
                THEM.controls(Prop::GreenCreature, 0),
                THEM.life(20),
            ]),
        // "If a creature can't block Gorm for any reason (such as being tapped), then it doesn't
        // block."
        Scenario::new("Gorm attacks on an opponent's turn and a tapped creature doesn't block it")
            .at(2, P1, TurnStep::PrecombatMain)
            .permanents(
                P0,
                &[
                    Permanent::new(Prop::GreenCreature).tapped(),
                    Permanent::new(Prop::GreenWhiteCreature),
                ],
            )
            .battlefield(P1, &[GORM])
            .library(P0, &[Card::Island; 2])
            .library(P1, &[Card::Island; 2])
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(GORM),
                advance_to(2, TurnStep::PostcombatMain),
                ME.controls(Prop::GreenCreature, 1),
                ME.life(20),
            ]),
    ];
}
