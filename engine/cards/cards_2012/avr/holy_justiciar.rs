// Generated from the card store by `just card header`: notes go below the end marker.
//! Holy Justiciar {3}{W}
//! Creature — Human Cleric, 2/1
//!
//! {2}{W}, {T}: Tap target creature. If that creature is a Zombie, exile it.
// End of the generated card header.
// Provisional (unread 492b8d433bb6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::HolyJusticiar
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                Effect::Tap(target()),
                if_then(
                    Condition::Is(
                        Objects::Target(SpecIx::new(0)),
                        Filter::Subtype(Subtype::Zombie),
                    ),
                    &exile(target()),
                ),
            ])),
    ])
    .card();
