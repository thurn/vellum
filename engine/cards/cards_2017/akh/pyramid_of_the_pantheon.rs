// Generated from the card store by `just card header`: notes go below the end marker.
//! Pyramid of the Pantheon {1}
//! Artifact
//!
//! {2}, {T}: Add one mana of any color. Put a brick counter on this artifact.
//! {T}: Add three mana of any one color. Activate only if there are three or more brick counters on
//! this artifact.
// End of the generated card header.
// Provisional (unread 7199c312c3de, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PyramidOfThePantheon
    .abilities(&[
        Ability::mana_then(
            Cost::of(mana("{2}"), &[CostPart::TAP]),
            &sequence(&[
                add_mana(you(), ManaSet::any_color(1)),
                add_counters(this(), CounterKind::Brick, 1),
            ]),
        ),
        Ability::tap_for_mana(ManaSet::any_color(3)).only_if(&Condition::Compare(
            Amount::Counters(Objects::This, CounterKind::Brick),
            Comparison::AtLeast,
            Amount::Fixed(3),
        )),
    ])
    .card();
