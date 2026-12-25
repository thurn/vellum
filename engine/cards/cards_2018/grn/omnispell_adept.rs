// Generated from the card store by `just card header`: notes go below the end marker.
//! Omnispell Adept {4}{U}
//! Creature — Human Wizard, 3/4
//!
//! {2}{U}, {T}: You may cast an instant or sorcery spell from your hand without paying its mana
//! cost.
// End of the generated card header.
// Provisional (unread 41c3366978ae, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OmnispellAdept
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{U}"), &[CostPart::TAP])).effect(&may_cast_on(
            you(),
            cards_in(Zone::Hand, &you(), Filter::Any),
            &CastTerms::FREE.spells(&Filter::AnyOf(&[
                Filter::Types(Types::INSTANT),
                Filter::Types(Types::SORCERY),
            ])),
        )),
    ])
    .card();
