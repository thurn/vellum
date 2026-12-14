// Generated from the card store by `just card header`: notes go below the end marker.
//! Murk Dwellers {3}{B}
//! Creature — Zombie, 2/2
//!
//! Whenever this creature attacks and isn't blocked, it gets +2/+0 until end of combat.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MurkDwellers
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS_AND_ISNT_BLOCKED).effect(&modify(
            Objects::TriggeredOn,
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfCombat,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DWELLERS: &str = Card::MurkDwellers;

    pub const SCENARIOS: &[Scenario] = &[
        // The bonus lasts until end of combat: it deals 4, and is 2/2 again in the second
        // main phase.
        Scenario::new("Murk Dwellers unblocked deals 4 and is 2/2 after combat")
            .battlefield(P0, &[DWELLERS])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(DWELLERS),
                advance_to(1, TurnStep::DeclareBlockers),
                stack(1),
                Resolve,
                ME.pt(DWELLERS, 4, 2),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(16),
                ME.pt(DWELLERS, 2, 2),
            ]),
        // "Isn't blocked": a blocked attacker gets nothing.
        Scenario::new("Murk Dwellers gets no bonus when blocked")
            .battlefield(P0, &[DWELLERS])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(DWELLERS),
                Action::choose(P1, DecisionKind::Blocker, Prop::Vanilla),
                advance_to(1, TurnStep::DeclareBlockers),
                stack(0),
                ME.pt(DWELLERS, 2, 2),
            ]),
    ];
}
