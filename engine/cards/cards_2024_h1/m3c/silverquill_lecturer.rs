// Generated from the card store by `just card header`: notes go below the end marker.
//! Silverquill Lecturer {4}{W}
//! Creature — Kor Wizard, 3/3
//!
//! Creature spells you cast have demonstrate. (Whenever you cast a creature spell, you may copy it.
//! If you do, choose an opponent to also copy it. Each copy becomes a token.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Creature spells you cast have demonstrate."
static DEMONSTRATE_GRANT: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::GrantCastAbility {
        spells: Filter::Types(Types::CREATURE),
        grant: GrantIx::new(0),
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::SilverquillLecturer
    .abilities(&[Ability::rule_change(&DEMONSTRATE_GRANT)])
    .grants(&[Ability::DEMONSTRATE])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LECTURER: &str = Card::SilverquillLecturer;
    const LIONS: &str = Card::SavannahLions;

    pub const SCENARIOS: &[Scenario] = &[
        // Casting a creature spell with Silverquill Lecturer on the battlefield gives it
        // demonstrate: copying it gives you a token copy and an opponent a token copy.
        Scenario::new("Silverquill Lecturer demonstrates a creature spell: both players copy it")
            .interaction(&[LIONS])
            .battlefield(P0, &[LECTURER, Card::Plains])
            .hand(P0, &[LIONS])
            .actions(&[
                ME.casts(LIONS),
                Resolve,
                ME.yes(),
                Resolve,
                Resolve,
                Resolve,
                ME.controls(LIONS, 2),
                THEM.controls(LIONS, 1),
            ]),
        // Declining demonstrate leaves only the original creature spell.
        Scenario::new("Silverquill Lecturer demonstrates a creature spell: declined")
            .interaction(&[LIONS])
            .battlefield(P0, &[LECTURER, Card::Plains])
            .hand(P0, &[LIONS])
            .actions(&[
                ME.casts(LIONS),
                Resolve,
                ME.no(),
                stack(1),
                Resolve,
                ME.controls(LIONS, 1),
                THEM.controls(LIONS, 0),
            ]),
        // Two Silverquill Lecturers grant two instances of demonstrate (CR 113.2c).
        Scenario::new("two Silverquill Lecturers trigger demonstrate twice")
            .interaction(&[LIONS])
            .battlefield(P0, &[LECTURER, LECTURER, Card::Plains])
            .hand(P0, &[LIONS])
            .actions(&[
                ME.casts(LIONS),
                stack(3),
                Resolve,
                ME.yes(),
                Resolve,
                Resolve,
                Resolve,
                ME.no(),
                Resolve,
                ME.controls(LIONS, 2),
                THEM.controls(LIONS, 1),
            ]),
    ];
}
