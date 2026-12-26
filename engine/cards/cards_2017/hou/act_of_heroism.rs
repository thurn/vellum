// Generated from the card store by `just card header`: notes go below the end marker.
//! Act of Heroism {1}{W}
//! Instant
//!
//! Untap target creature. It gets +2/+2 until end of turn and can block an additional creature this
//! turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ActOfHeroism
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::Untap(target()),
            modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BlockAdditional(target(), 1),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop, Join::AndShared])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ACT: &str = Card::ActOfHeroism;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("a tapped creature untaps and blocks two attackers")
            .battlefield(P0, &[Prop::GreenCreature, Prop::Vanilla])
            .battlefield(P1, &[Card::Plains, Card::Plains])
            .permanents(P1, &[Permanent::new(Prop::GreenWhiteCreature).tapped()])
            .hand(P1, &[ACT])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.casts(ACT),
                THEM.targets(Prop::GreenWhiteCreature),
                THEM.pt(Prop::GreenWhiteCreature, 5, 5),
                ME.attacks_with(Prop::GreenCreature),
                ME.attacks_with(Prop::Vanilla),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenWhiteCreature),
                THEM.chooses(DecisionKind::BlockTarget, Prop::GreenCreature),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenWhiteCreature),
                advance_to(1, TurnStep::DeclareBlockers),
                stack(0),
            ]),
        // "The effects of Act of Heroism are cumulative."
        Scenario::new("two Acts of Heroism let one creature block three attackers")
            .battlefield(
                P0,
                &[Prop::GreenCreature, Prop::Vanilla, Prop::GreenWhiteCreature],
            )
            .battlefield(P1, &[Card::Plains; 4])
            .permanents(P1, &[Permanent::new(Prop::ColorlessCreature)])
            .hand(P1, &[ACT, ACT])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.casts(ACT),
                THEM.targets(Prop::ColorlessCreature),
                THEM.casts(ACT),
                THEM.targets(Prop::ColorlessCreature),
                THEM.pt(Prop::ColorlessCreature, 4, 6),
                ME.attacks_with(Prop::GreenCreature),
                ME.attacks_with(Prop::Vanilla),
                ME.attacks_with(Prop::GreenWhiteCreature),
                THEM.chooses(DecisionKind::Blocker, Prop::ColorlessCreature),
                THEM.chooses(DecisionKind::BlockTarget, Prop::GreenCreature),
                THEM.chooses(DecisionKind::Blocker, Prop::ColorlessCreature),
                THEM.chooses(DecisionKind::BlockTarget, Prop::Vanilla),
                THEM.chooses(DecisionKind::Blocker, Prop::ColorlessCreature),
                advance_to(1, TurnStep::DeclareBlockers),
                stack(0),
            ]),
    ];
}
