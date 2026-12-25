// Generated from the card store by `just card header`: notes go below the end marker.
//! Command Chair {6}
//! Artifact
//!
//! This artifact enters tapped.
//! {T}: Add three mana of any one color.
//! {T}: Add X mana of any one color, where X is the greatest mana value among commanders you
//! control.
// End of the generated card header.
// Provisional (unread 9739a597e84a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CommandChair
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::any_color(3)),
        Ability::mana_of(
            Cost::TAP,
            &[Term::counted_of_one_color(Amount::Greatest(
                Stat::ManaValue,
                &permanents(Filter::All(&[
                    Filter::Whose(&Players::You),
                    Filter::Commander,
                ])),
            ))],
        )
        .where_x(),
    ])
    .card();
