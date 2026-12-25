// Generated from the card store by `just card header`: notes go below the end marker.
//! Intelligence Bobblehead {3}
//! Artifact — Bobblehead
//!
//! {T}: Add one mana of any color.
//! {5}, {T}: Draw X cards, where X is the number of Bobbleheads you control.
// End of the generated card header.
// Provisional (unread a12415f4058c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IntelligenceBobblehead
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::activated(Cost::of(mana("{5}"), &[CostPart::TAP]))
            .where_x()
            .effect(&Effect::Draw {
                player: you(),
                count: Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Bobblehead),
                    Filter::Whose(&Players::You),
                ]))),
            }),
    ])
    .card();
