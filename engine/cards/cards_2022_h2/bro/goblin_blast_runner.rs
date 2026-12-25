// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Blast-Runner {R}
//! Creature — Goblin, 1/2
//!
//! This creature gets +2/+0 and has menace as long as you sacrificed a permanent this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinBlastRunner
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Tally(Players::You, Tally::PermanentsSacrificed, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[
            Modification::ModifyPt(2, 0),
            Modification::AddKeywords(Keywords::MENACE),
        ],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GOBLIN: &str = Card::GoblinBlastRunner;
    const FANATIC: &str = Card::MoggFanatic;

    pub const SCENARIOS: &[Scenario] = &[
        // The Fanatic is sacrificed as a cost, so the bonus applies before its damage is dealt.
        Scenario::new("sacrificing a creature gives +2/+0")
            .interaction(&[FANATIC])
            .battlefield(P0, &[GOBLIN, FANATIC])
            .actions(&[
                ME.pt(GOBLIN, 1, 2),
                ME.activates(FANATIC, 0),
                ME.targets_player(THEM),
                ME.pt(GOBLIN, 3, 2),
                Resolve,
                ME.pt(GOBLIN, 3, 2),
            ]),
    ];
}
