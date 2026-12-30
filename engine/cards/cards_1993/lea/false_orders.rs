// Generated from the card store by `just card header`: notes go below the end marker.
//! False Orders {R}
//! Instant
//!
//! Cast this spell only during the declare blockers step.
//! Remove target creature defending player controls from combat. Creatures it was blocking that had
//! become blocked by only that creature this combat become unblocked. You may have it block an
//! attacking creature of your choice.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FalseOrders
    .cast_only_if(&during(None, TurnPoint::Step(TurnStep::DeclareBlockers)))
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::Whose(&DEFENDING_PLAYERS),
        ])))
        .effect(&Effect::Keyword(&KeywordEffect::Combat(
            CombatEffect::MayMoveBlocker { blocker: target() },
        )))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("False Orders has a blocker block another attacker")
            .interaction(&[Card::CrawWurm])
            .battlefield(P0, &[Card::CrawWurm, Prop::Vanilla, Card::Mountain])
            .battlefield(P1, &[Prop::GreenCreature])
            .hand(P0, &[Card::FalseOrders])
            .actions(&[
                ME.attacks_with(Card::CrawWurm),
                ME.attacks_with(Prop::Vanilla),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                THEM.chooses(DecisionKind::BlockTarget, Card::CrawWurm),
                ME.casts(Card::FalseOrders),
                Resolve,
                ME.picks_up_to(Prop::Vanilla),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(14),
            ]),
        Scenario::new("False Orders removes a blocker and has it block nothing")
            .interaction(&[Card::CrawWurm])
            .battlefield(P0, &[Card::CrawWurm, Prop::Vanilla, Card::Mountain])
            .battlefield(P1, &[Prop::GreenCreature])
            .hand(P0, &[Card::FalseOrders])
            .actions(&[
                ME.attacks_with(Card::CrawWurm),
                ME.attacks_with(Prop::Vanilla),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                THEM.chooses(DecisionKind::BlockTarget, Card::CrawWurm),
                ME.casts(Card::FalseOrders),
                Resolve,
                ME.done_picking(),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(12),
                THEM.controls(Prop::GreenCreature, 1),
            ]),
    ];
}
