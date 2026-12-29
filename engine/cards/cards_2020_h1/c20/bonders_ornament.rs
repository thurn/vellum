// Generated from the card store by `just card header`: notes go below the end marker.
//! Bonder's Ornament {3}
//! Artifact
//!
//! {T}: Add one mana of any color.
//! {4}, {T}: Each player who controls a permanent named Bonder's Ornament draws a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ORNAMENTS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Named("Bonder's Ornament"),
    Filter::Whose(&Players::You),
])));
/// This player controls one or more of them.
const CONTROLS_ONE: Condition =
    Condition::Compare(ORNAMENTS, Comparison::AtLeast, Amount::Fixed(1));

pub static CARD: CardDef = Printed::BondersOrnament
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP]))
            .effect(&draw(Players::Who(&Players::EachPlayer, &CONTROLS_ONE), 1)),
    ])
    .card();
