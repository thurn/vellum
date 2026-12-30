// Generated from the card store by `just card header`: notes go below the end marker.
//! Perception Bobblehead {3}
//! Artifact — Bobblehead
//!
//! {T}: Add one mana of any color.
//! {3}, {T}: Look at the top X cards of your library, where X is the number of Bobbleheads you
//! control. You may cast a spell with mana value 3 or less from among them without paying its mana
//! cost. Put the rest on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BOBBLEHEADS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Bobblehead),
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::PerceptionBobblehead
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .where_x()
            .effect(&dig_may_cast_free_below(
                you(),
                BOBBLEHEADS,
                &Amount::Fixed(4),
                LibraryRest::Bottom(LibraryOrder::Random),
            )),
    ])
    .card();
