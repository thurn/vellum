// Generated from the card store by `just card header`: notes go below the end marker.
//! Righteousness {W}
//! Instant
//!
//! Target blocking creature gets +7/+7 until end of turn.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Righteousness
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::Blocking,
        ])))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(7, 7)],
            Duration::EndOfTurn,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // The attacking player gives the opponent's blocker the bonus. It ends with this turn,
        // so the blocker is back to 2/2 on the opponent's turn, before the caster's next turn.
        Scenario::new("Righteousness's bonus ends with the turn")
            .battlefield(P0, &[Prop::Vanilla, Card::Plains])
            .hand(P0, &[Card::Righteousness])
            .battlefield(P1, &[Prop::GreenCreature])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                advance_to(1, TurnStep::DeclareBlockers),
                ME.casts(Card::Righteousness),
                Resolve,
                THEM.pt(Prop::GreenCreature, 9, 9),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.pt(Prop::GreenCreature, 2, 2),
            ]),
    ];
}
