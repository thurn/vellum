// Generated from the card store by `just card header`: notes go below the end marker.
//! Harabaz Druid {1}{G}
//! Creature — Human Druid Ally, 0/1
//!
//! {T}: Add X mana of any one color, where X is the number of Allies you control.
// End of the generated card header.
// Provisional (unread a54af77fa02c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HarabazDruid
    .abilities(&[Ability::mana_of(
        Cost::TAP,
        &[Term::counted_of_one_color(Amount::Count(&permanents(
            Filter::All(&[Filter::Subtype(Subtype::Ally), Filter::Whose(&Players::You)]),
        )))],
    )
    .where_x()])
    .card();
