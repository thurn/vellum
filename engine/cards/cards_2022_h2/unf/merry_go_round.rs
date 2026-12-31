// Generated from the card store by `just card header`: notes go below the end marker.
//! Merry-Go-Round
//! Artifact — Attraction
//!
//! Visit — Creatures you control with power 2 or less gain horsemanship until end of turn. (They
//! can't be blocked except by creatures with horsemanship.)
// End of the generated card header.
// Provisional (proof, no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SMALL: Filter = Filter::All(&[creature_you_control(), power_at_most(2)]);

pub static CARD: CardDef = Printed::MerryGoRound
    .abilities(&[visit(&modify(
        permanents(SMALL),
        &[Modification::AddKeywords(Keywords::HORSEMANSHIP)],
        Duration::EndOfTurn,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RIDE: &str = Card::MerryGoRound;
    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Merry-Go-Round gives horsemanship to your small creatures")
                .battlefield(P0, &[RIDE, Prop::Vanilla])
                .battlefield(P1, &[Prop::GreenCreature])
                .visits(P0, 6)
                .actions(&[
                    Resolve,
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(Prop::Vanilla),
                    advance_to(1, TurnStep::EndOfCombat),
                    THEM.life(18),
                    ME.controls(Prop::Vanilla, 1),
                ]),
        ];
}
