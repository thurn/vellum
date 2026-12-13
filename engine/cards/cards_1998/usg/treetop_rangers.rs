// Generated from the card store by `just card header`: notes go below the end marker.
//! Treetop Rangers {2}{G}
//! Creature — Elf Ranger, 2/2
//!
//! This creature can't be blocked except by creatures with flying.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TreetopRangers
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::OnlyMatching(&Filter::Keywords(Keywords::FLYING)),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("A creature with flying blocks Treetop Rangers")
            .battlefield(P0, &[Card::TreetopRangers])
            .battlefield(P1, &[Prop::Flier, Prop::GreenCreature])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Card::TreetopRangers),
                THEM.chooses(DecisionKind::Blocker, Prop::Flier),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(20),
                ME.has(Zone::Graveyard, Card::TreetopRangers, 1),
            ]),
        Scenario::new("A creature without flying cannot block Treetop Rangers")
            .battlefield(P0, &[Card::TreetopRangers])
            .battlefield(P1, &[Prop::GreenCreature])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Card::TreetopRangers),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(18),
            ]),
        Scenario::new("A creature with reach and no flying cannot block Treetop Rangers")
            .interaction(&[Card::GiantSpider])
            .battlefield(P0, &[Card::TreetopRangers])
            .battlefield(P1, &[Card::GiantSpider])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Card::TreetopRangers),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(18),
            ]),
    ];
}
