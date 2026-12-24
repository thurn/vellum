// Generated from the card store by `just card header`: notes go below the end marker.
//! Orzhova, the Church of Deals
//! Land
//!
//! {T}: Add {C}.
//! {3}{W}{B}, {T}: Target player loses 1 life and you gain 1 life.
// End of the generated card header.
// Provisional (unread 182e2d3c7da6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrzhovaTheChurchOfDeals
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{3}{W}{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                lose_life(target_player(), 1),
                gain_life(you(), 1),
            ])),
    ])
    .card();
