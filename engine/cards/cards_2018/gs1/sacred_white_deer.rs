// Generated from the card store by `just card header`: notes go below the end marker.
//! Sacred White Deer {1}{G}
//! Creature — Elk, 2/2
//!
//! {3}{G}, {T}: You gain 4 life. Activate only if you control a Yanggu planeswalker.
// End of the generated card header.
// Provisional (unread d54043e235c8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SacredWhiteDeer
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}{G}"), &[CostPart::TAP]))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Subtype(Subtype::Yanggu),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&gain_life(you(), 4)),
    ])
    .card();
