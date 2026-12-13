// Generated from the card store by `just card header`: notes go below the end marker.
//! Arrogant Poet {1}{B}
//! Creature — Human Warlock, 2/1
//!
//! Whenever this creature attacks, you may pay 2 life. If you do, it gains flying until end of
//! turn.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArrogantPoet
    .abilities(&[Ability::triggered(&Trigger::ATTACKS).effect(&sequence(&[
        may_pay_cost(you(), Cost::of(ManaCost::NONE, &[CostPart::Life(2)])),
        if_then(
            if_you_do(),
            &modify(
                this(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            ),
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const POET: &str = Card::ArrogantPoet;

    pub const SCENARIOS: &[Scenario] = &[
        // With flying, the other player's creature without flying or reach can't block it.
        Scenario::new("Arrogant Poet pays 2 life and flies over a blocker")
            .battlefield(P0, &[POET])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(POET),
                ME.yes(),
                ME.life(18),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(18),
                ME.controls(POET, 1),
            ]),
        Scenario::new("Arrogant Poet declines to pay and can be blocked")
            .battlefield(P0, &[POET])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(POET),
                ME.no(),
                ME.life(20),
                THEM.deciding(DecisionKind::Blocker, 2),
                THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(20),
                ME.controls(POET, 0),
            ]),
        // Paying life is losing it (CR 119.4), and a player at exactly 2 life can pay 2.
        Scenario::new("Arrogant Poet paying 2 life at 2 life makes its controller lose")
            .life(P0, 2)
            .battlefield(P0, &[POET])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(POET),
                ME.yes(),
                wins(THEM),
            ]),
    ];
}
