// Generated from the card store by `just card header`: notes go below the end marker.
//! Shapesharer {1}{U}
//! Creature — Shapeshifter, 1/1
//!
//! Changeling (This card is every creature type.)
//! {2}{U}: Target Shapeshifter becomes a copy of target creature until your next turn.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Shapesharer
    .keywords(Keywords::CHANGELING)
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{U}")))
        .targeting(&[
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Shapeshifter),
            ),
            TargetSpec::creature(),
        ])
        .effect(&become_copy(
            nth_target(0),
            nth_target(1),
            Duration::UntilYourNextTurn,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "copies a creature, attacks as it, and reverts with its counters on your next turn",
        )
        .permanents(
            P0,
            &[
                Permanent::new(Card::Shapesharer).counters(CounterKind::PlusOne, 1),
                Permanent::new(Card::Island),
                Permanent::new(Card::Island),
                Permanent::new(Card::Island),
            ],
        )
        .permanents(P1, &[Permanent::new(Prop::GreenWhiteCreature).tapped()])
        .library(P0, &[Card::Island; 3])
        .library(P1, &[Card::Island; 3])
        .actions(&[
            ME.activates(Card::Shapesharer, 0),
            ME.targets(Prop::GreenWhiteCreature),
            Resolve,
            // Now a 3/3 copy with its +1/+1 counter = 4/4.
            ME.pt(Prop::GreenWhiteCreature, 4, 4),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(Prop::GreenWhiteCreature),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(16),
            // Still a copy during the opponent's turn.
            advance_to(2, TurnStep::PrecombatMain),
            ME.pt(Prop::GreenWhiteCreature, 4, 4),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.answers(DecisionKind::Attacker, Pick::Done),
            // On your next turn it is Shapesharer again, keeping its +1/+1 counter.
            advance_to(3, TurnStep::PrecombatMain),
            ME.controls(Card::Shapesharer, 1),
            ME.pt(Card::Shapesharer, 2, 2),
        ]),
        Scenario::new(
            "a Giant Growth from earlier in the turn still applies after becoming a copy",
        )
        .interaction(&[Card::GiantGrowth])
        .battlefield(
            P0,
            &[
                Card::Shapesharer,
                Card::Forest,
                Card::Island,
                Card::Island,
                Card::Island,
            ],
        )
        .hand(P0, &[Card::GiantGrowth])
        .battlefield(P1, &[Prop::GreenCreature])
        .actions(&[
            ME.casts(Card::GiantGrowth),
            ME.targets(Card::Shapesharer),
            Resolve,
            ME.pt(Card::Shapesharer, 4, 4),
            ME.activates(Card::Shapesharer, 0),
            ME.targets(Prop::GreenCreature),
            Resolve,
            // 2/2 base + 3/3 from Giant Growth = 5/5.
            ME.pt(Prop::GreenCreature, 5, 5),
        ]),
        Scenario::new("a copy of a copying creature copies what that creature copies")
            .battlefield(
                P0,
                &[
                    Card::Shapesharer,
                    Card::Shapesharer,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .permanents(P1, &[Permanent::new(Prop::GreenWhiteCreature).tapped()])
            .actions(&[
                // First Shapesharer becomes a copy of Watchwolf (3/3).
                ME.activates(Card::Shapesharer, 0),
                ME.targets(Card::Shapesharer),
                ME.targets(Prop::GreenWhiteCreature),
                Resolve,
                ME.controls(Prop::GreenWhiteCreature, 1),
                ME.controls(Card::Shapesharer, 1),
                // Second Shapesharer targets itself (only Shapeshifter left) and the first (now Watchwolf).
                ME.activates(Card::Shapesharer, 0),
                ME.targets(Prop::GreenWhiteCreature),
                Resolve,
                ME.controls(Prop::GreenWhiteCreature, 2),
                ME.controls(Card::Shapesharer, 0),
            ]),
        Scenario::new("an illegal target makes the ability resolve with no effect")
            .battlefield(
                P0,
                &[
                    Card::Shapesharer,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[Prop::Removal])
            .permanents(P1, &[Permanent::new(Prop::GreenWhiteCreature).tapped()])
            .actions(&[
                ME.activates(Card::Shapesharer, 0),
                ME.targets(Prop::GreenWhiteCreature),
                // Bounce the copied target in response (only legal target) so it is illegal on resolution.
                ME.casts(Prop::Removal),
                Resolve,
                // Shapesharer's ability resolves with one legal target, doing nothing.
                Resolve,
                ME.controls(Card::Shapesharer, 1),
                ME.pt(Card::Shapesharer, 1, 1),
            ]),
    ];
}
