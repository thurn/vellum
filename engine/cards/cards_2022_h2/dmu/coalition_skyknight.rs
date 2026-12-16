// Generated from the card store by `just card header`: notes go below the end marker.
//! Coalition Skyknight {3}{W}
//! Creature — Human Knight, 2/2
//!
//! Flying
//! Enlist (As this creature attacks, you may tap a nonattacking creature you control without
//! summoning sickness. When you do, add its power to this creature's until end of turn.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CoalitionSkyknight
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::enlist()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SKYKNIGHT: &str = Card::CoalitionSkyknight;
    const GIANT: &str = Card::HillGiant;

    pub const SCENARIOS: &[Scenario] = &[
        // Enlisting a 3-power creature taps it and gives Coalition Skyknight +3/+0 until end
        // of turn, dealing 5 combat damage.
        Scenario::new("Coalition Skyknight enlists a 3-power creature and deals 5")
            .battlefield(P0, &[SKYKNIGHT, GIANT])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(SKYKNIGHT),
                ME.answers(DecisionKind::Attacker, Pick::Done),
                ME.chooses(DecisionKind::ChooseObject, GIANT),
                ME.tapped(GIANT, 1),
                stack(1),
                Resolve,
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(15),
                ME.pt(SKYKNIGHT, 5, 2),
                advance_to(2, TurnStep::Upkeep),
                ME.pt(SKYKNIGHT, 2, 2),
            ]),
        // A summoning-sick creature without haste is not eligible to be enlisted, so no enlist
        // choice is offered and Coalition Skyknight deals 2.
        Scenario::new("Coalition Skyknight does not offer a summoning-sick creature to enlist")
            .permanents(
                P0,
                &[Permanent::new(SKYKNIGHT), Permanent::new(GIANT).sick()],
            )
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(SKYKNIGHT),
                advance_to(1, TurnStep::EndOfCombat),
                ME.tapped(GIANT, 0),
                THEM.life(18),
            ]),
        // Declining enlist taps nothing and Coalition Skyknight deals its base 2 damage.
        Scenario::new("Coalition Skyknight declining enlist deals 2")
            .battlefield(P0, &[SKYKNIGHT, GIANT])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(SKYKNIGHT),
                ME.answers(DecisionKind::Attacker, Pick::Done),
                ME.answers(DecisionKind::ChooseObject, Pick::Done),
                advance_to(1, TurnStep::EndOfCombat),
                ME.tapped(GIANT, 0),
                THEM.life(18),
            ]),
    ];
}
