// Generated from the card store by `just card header`: notes go below the end marker.
//! Archangel of Tithes {1}{W}{W}{W}
//! Creature — Angel, 3/5
//!
//! Flying
//! As long as this creature is untapped, creatures can't attack you or planeswalkers you control
//! unless their controller pays {1} for each of those creatures.
//! As long as this creature is attacking, creatures can't block unless their controller pays {1}
//! for each of those creatures.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArchangelOfTithes
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackCostWithPlaneswalkers(ManaCost::generic(1)),
            when: When::AsUsual,
        })
        .only_if(&Condition::Is(this(), Filter::Not(&Filter::Tapped))),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::BlockCost(ManaCost::generic(1)),
            when: When::AsUsual,
        })
        .only_if(&Condition::Is(this(), Filter::Attacking)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ANGEL: &str = Card::ArchangelOfTithes;

    pub const SCENARIOS: &[Scenario] = &[
        // 2015-06-22: "If you control an untapped Archangel of Tithes, your opponents can choose to
        // not attack with a creature that must attack if able. The same is true with respect to an
        // attacking Archangel of Tithes and a creature that must block if able."
        Scenario::new("a creature that must attack stays home rather than pay Archangel of Tithes")
            .interaction(&[Card::Juggernaut])
            .battlefield(P0, &[Card::Juggernaut, Card::Plains])
            .battlefield(P1, &[ANGEL])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                // Done and Juggernaut.
                ME.deciding(DecisionKind::Attacker, 2),
                ME.done_attacking(),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(20),
                ME.tapped(Card::Plains, 0),
            ]),
        // The first ability asks whether the Angel is untapped as attackers are declared.
        Scenario::new("a tapped Archangel of Tithes makes no attack cost anything")
            .battlefield(P0, &[Prop::Vanilla])
            .permanents(P1, &[Permanent::new(ANGEL).tapped()])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(18),
            ]),
    ];
}
