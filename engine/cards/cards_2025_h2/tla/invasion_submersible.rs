// Generated from the card store by `just card header`: notes go below the end marker.
//! Invasion Submersible {2}{U}
//! Artifact — Vehicle, 0/0
//!
//! When this Vehicle enters, return up to one other target nonland permanent to its owner's hand.
//! Exhaust — Waterbend {3}: This Vehicle becomes an artifact creature. Put three +1/+1 counters on
//! it. (While paying a waterbend cost, you can tap your artifacts and creatures to help. Each one
//! pays for {1}. Activate each exhaust ability only once.)
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InvasionSubmersible
    .abilities(&[
        when_enters(&return_to_hand(target()))
            .target(&TargetSpec::permanent(nonland()).optional().other()),
        Ability::activated(Cost::of(ManaCost::generic(3), &[CostPart::waterbend(3)]))
            .effect(&sequence(&[
                modify(
                    this(),
                    &[Modification::AddTypes(
                        Types::ARTIFACT.union(Types::CREATURE),
                    )],
                    Duration::Indefinite,
                ),
                add_counters(this(), CounterKind::PlusOne, 3),
            ]))
            .exhaust(),
    ])
    .card();
