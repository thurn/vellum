// Generated from the card store by `just card header`: notes go below the end marker.
//! White Lotus Tile {4}
//! Artifact
//!
//! This artifact enters tapped.
//! {T}: Add X mana of any one color, where X is the greatest number of creatures you control that
//! have a creature type in common.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhiteLotusTile
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::mana_of(
            Cost::TAP,
            &[Term::counted_of_one_color(
                Amount::GreatestSharingCreatureType(&permanents(creature_you_control())),
            )],
        ),
    ])
    .card();
