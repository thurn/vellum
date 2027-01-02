// Generated from the card store by `just card header`: notes go below the end marker.
//! Doubling Cube {2}
//! Artifact
//!
//! {3}, {T}: Double the amount of each type of unspent mana you have.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DoublingCube
    .abilities(&[Ability::mana_of(
        Cost::of(mana("{3}"), &[CostPart::TAP]),
        &Term::DOUBLE_UNSPENT,
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // Five red are floated, three pay the Cube's price and the two left are doubled. The
        // Cube is a mana ability, so nothing goes on the stack.
        Scenario::new("Doubling Cube doubles the mana left after its price")
            .battlefield(
                P0,
                &[
                    Card::DoublingCube,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .actions(&[
                ME.activates(Card::Mountain, 0),
                ME.activates(Card::Mountain, 0),
                ME.activates(Card::Mountain, 0),
                ME.activates(Card::Mountain, 0),
                ME.activates(Card::Mountain, 0),
                ME.activates(Card::DoublingCube, 0),
                ME.mana(ManaColor::Red, 4),
                ME.mana(ManaColor::Colorless, 0),
                ME.tapped(Card::DoublingCube, 1),
            ]),
        // Seven Mountains alone cannot cast an {8} spell, so automatic payment floats their
        // mana, pays {3} to activate Doubling Cube, and spends the doubled {R}{R}{R}{R}{R}{R}{R}{R}.
        Scenario::new("Doubling Cube pays for a spell only payable by doubling")
            .interaction(&[Card::AladdinsRing])
            .battlefield(
                P0,
                &[
                    Card::DoublingCube,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[Card::AladdinsRing])
            .actions(&[
                ME.casts(Card::AladdinsRing),
                Resolve,
                ME.has(Zone::Battlefield, Card::AladdinsRing, 1),
                ME.tapped(Card::DoublingCube, 1),
                ME.tapped(Card::Mountain, 7),
                ME.mana(ManaColor::Red, 0),
            ]),
    ];
}
