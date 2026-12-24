// Generated from the card store by `just card header`: notes go below the end marker.
//! Synod Artificer {2}{U}
//! Creature — Vedalken Artificer, 1/2
//!
//! {X}, {T}: Tap X target noncreature artifacts.
//! {X}, {T}: Untap X target noncreature artifacts.
// End of the generated card header.
// Provisional (unread e7ab57bda76f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SynodArtificer
    .abilities(&[
        Ability::activated(Cost::of(mana("{X}"), &[CostPart::TAP]))
            .target(&TargetSpec::exactly_x(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Not(&Filter::Types(Types::CREATURE)),
                ]),
            ))
            .effect(&Effect::Tap(target())),
        Ability::activated(Cost::of(mana("{X}"), &[CostPart::TAP]))
            .target(&TargetSpec::exactly_x(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Not(&Filter::Types(Types::CREATURE)),
                ]),
            ))
            .effect(&Effect::Untap(target())),
    ])
    .card();
