// Generated from the card store by `just card header`: notes go below the end marker.
//! Charge {W}
//! Instant
//!
//! Creatures you control get +1/+1 until end of turn.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Charge
    .abilities(&[Ability::spell().effect(&modify(
        permanents(creature_you_control()),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Charge gives your creatures +1/+1 for the turn")
            .hand(P0, &[Card::Charge])
            .battlefield(P0, &[Card::Plains, Prop::Vanilla, Prop::Vanilla])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.casts(Card::Charge),
                Resolve,
                ME.pt(Prop::Vanilla, 3, 2),
                THEM.pt(Prop::Vanilla, 2, 1),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::PrecombatMain),
                ME.pt(Prop::Vanilla, 2, 1),
            ]),
        Scenario::new("Charge pumps only your own creatures, not an opponent's Wood Elves")
            .interaction(&[Card::WoodElves])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::GrizzlyBears, Card::Plains, Card::Plains])
            .hand(P0, &[Card::Charge])
            .library(P0, &[Card::Island; 20])
            .battlefield(P1, &[Card::WoodElves])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::Charge),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: Card::GrizzlyBears,
                    token: false,
                    power: 3,
                    toughness: 3,
                }),
                Action::assert(Assertion::Pt {
                    player: P1,
                    card: Card::WoodElves,
                    token: false,
                    power: 1,
                    toughness: 1,
                }),
            ]),
    ];
}
