// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Grappler {R}
//! Creature — Goblin, 1/1
//!
//! Provoke (Whenever this creature attacks, you may have target creature defending player controls
//! untap and block it if able.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinGrappler
    .abilities(&[Ability::PROVOKE])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GRAPPLER: &str = Card::GoblinGrappler;

    pub const SCENARIOS: &[Scenario] = &[
        // Declining provoke as it resolves: the tapped creature stays tapped and can't
        // block, so the Grappler deals its damage.
        Scenario::new("Goblin Grappler declining provoke changes nothing")
            .battlefield(P0, &[GRAPPLER])
            .permanents(P1, &[Permanent::new(Prop::GreenCreature).tapped()])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(GRAPPLER),
                Resolve,
                ME.no(),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.tapped(Prop::GreenCreature, 1),
                THEM.life(19),
            ]),
        // Provoke binds only its target: the other creature may block too, but the
        // declaration can't end until the provoked one blocks. With the requirement, "no
        // blocks" is not offered, so the first choice is between the two creatures.
        Scenario::new("Goblin Grappler's provoked creature must block while another may")
            .battlefield(P0, &[GRAPPLER])
            .battlefield(P1, &[Prop::GreenCreature, Prop::Vanilla])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(GRAPPLER),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.yes(),
                THEM.deciding(DecisionKind::Blocker, 2),
                THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
                // Done, or the other creature as a second blocker.
                THEM.deciding(DecisionKind::Blocker, 2),
                THEM.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(1, TurnStep::EndOfCombat),
                ME.has(Zone::Graveyard, GRAPPLER, 1),
                THEM.life(20),
            ]),
    ];
}
