// Generated from the card store by `just card header`: notes go below the end marker.
//! Curse of the Nightly Hunt {2}{R}
//! Enchantment — Aura Curse
//!
//! Enchant player
//! Creatures enchanted player controls attack each combat if able.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CurseOfTheNightlyHunt
    .abilities(&[
        Ability::spell().target(&TargetSpec::player()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(permanents(Filter::All(&[
                creature(),
                Filter::Whose(&Players::Enchanted),
            ]))),
            when: When::AsUsual,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CURSE: &str = Card::CurseOfTheNightlyHunt;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Curse of the Nightly Hunt makes only the enchanted player's creatures attack")
            .hand(P0, &[CURSE])
            .battlefield(P0, &[Card::Mountain, Card::Mountain, Card::Mountain, Prop::Vanilla])
            .battlefield(P1, &[Prop::GreenCreature, Prop::Flier])
            .actions(&[
                ME.casts(CURSE),
                ME.targets_player(THEM),
                Resolve,
                // P0's own creature stays home.
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                // Either creature may be named first. The other is then the only answer left.
                THEM.deciding(DecisionKind::Attacker, 2),
                THEM.attacks_with(Prop::GreenCreature),
                ME.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(2, TurnStep::PostcombatMain),
                THEM.tapped(Prop::GreenCreature, 1),
                THEM.tapped(Prop::Flier, 1),
            ]),
    ];
}
