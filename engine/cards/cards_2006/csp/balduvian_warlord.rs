// Generated from the card store by `just card header`: notes go below the end marker.
//! Balduvian Warlord {3}{R}
//! Creature — Human Barbarian, 3/2
//!
//! {T}: Remove target blocking creature from combat. Creatures it was blocking that hadn't become
//! blocked by another creature this combat become unblocked, then it blocks an attacking creature
//! of your choice. Activate only during the declare blockers step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static DECLARE_BLOCKERS: Condition = Condition::During {
    turn: None,
    point: TurnPoint::Step(TurnStep::DeclareBlockers),
};

static MOVE_BLOCKER: Effect = Effect::Keyword(&KeywordEffect::Combat(CombatEffect::MoveBlocker {
    blocker: target(),
}));

pub static CARD: CardDef = Printed::BalduvianWarlord
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[creature(), Filter::Blocking]),
        ))
        .only_if(&DECLARE_BLOCKERS)
        .effect(&MOVE_BLOCKER)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Balduvian Warlord moves a sole blocker, unblocking the first attacker")
            .interaction(&[Card::CrawWurm])
            .battlefield(P0, &[Card::BalduvianWarlord, Card::CrawWurm, Prop::Vanilla])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.attacks_with(Card::CrawWurm),
                ME.attacks_with(Prop::Vanilla),
                ME.answers(DecisionKind::Attacker, Pick::Done),
                THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
                THEM.chooses(DecisionKind::BlockTarget, Card::CrawWurm),
                ME.activates(Card::BalduvianWarlord, 0),
                ME.picks(Prop::Vanilla),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(14),
            ]),
        Scenario::new("An attacker blocked by another creature this combat stays blocked")
            .interaction(&[Card::CrawWurm])
            .battlefield(P0, &[Card::BalduvianWarlord, Card::CrawWurm, Prop::Vanilla])
            .battlefield(P1, &[Prop::Vanilla, Prop::Flier])
            .actions(&[
                ME.attacks_with(Card::CrawWurm),
                ME.attacks_with(Prop::Vanilla),
                ME.answers(DecisionKind::Attacker, Pick::Done),
                THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
                THEM.chooses(DecisionKind::BlockTarget, Card::CrawWurm),
                THEM.chooses(DecisionKind::Blocker, Prop::Flier),
                THEM.chooses(DecisionKind::BlockTarget, Card::CrawWurm),
                ME.activates(Card::BalduvianWarlord, 0),
                ME.targets(Prop::Vanilla),
                ME.picks(Prop::Vanilla),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(20),
            ]),
    ];
}
