// Generated from the card store by `just card header`: notes go below the end marker.
//! Strength Bobblehead {3}
//! Artifact — Bobblehead
//!
//! {T}: Add one mana of any color.
//! {3}, {T}: Put X +1/+1 counters on target creature, where X is the number of Bobbleheads you
//! control. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 2fbb632d30d4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StrengthBobblehead
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .where_x()
            .target(&TargetSpec::creature())
            .effect(&Effect::AddCounters {
                objects: target(),
                kind: CounterKind::PlusOne,
                count: Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Bobblehead),
                    Filter::Whose(&Players::You),
                ]))),
            }),
    ])
    .card();
