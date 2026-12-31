// Generated from the card store by `just card header`: notes go below the end marker.
//! Kiddie Coaster
//! Artifact — Attraction
//!
//! Visit — Creatures you control get +1/+0 until end of turn.
// End of the generated card header.
// Provisional (proof, no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KiddieCoaster
    .abilities(&[visit(&modify(
        permanents(creature_you_control()),
        &[Modification::ModifyPt(1, 0)],
        Duration::EndOfTurn,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const COASTER: &str = Card::KiddieCoaster;
    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Kiddie Coaster raises only your creatures' power until end of turn")
                .battlefield(P0, &[COASTER, Prop::Vanilla])
                .battlefield(P1, &[Prop::Vanilla])
                .visits(P0, 6)
                .actions(&[
                    Resolve,
                    ME.pt(Prop::Vanilla, 3, 1),
                    THEM.pt(Prop::Vanilla, 2, 1),
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.done_attacking(),
                    advance_to(2, TurnStep::Upkeep),
                    ME.pt(Prop::Vanilla, 2, 1),
                ]),
        ];
}
