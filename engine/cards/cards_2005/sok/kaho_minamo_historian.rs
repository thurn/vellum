// Generated from the card store by `just card header`: notes go below the end marker.
//! Kaho, Minamo Historian {2}{U}{U}
//! Legendary Creature — Human Wizard, 2/2
//!
//! When Kaho enters, search your library for up to three instant cards, exile them, then shuffle.
//! {X}, {T}: You may cast a spell with mana value X from among cards exiled with Kaho without
//! paying its mana cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A spell with mana value X".
const WITH_X: Filter = Filter::stat(
    Stat::ManaValue,
    Comparison::Equal,
    StatValue::Amount(&Amount::X),
);

pub static CARD: CardDef = Printed::KahoMinamoHistorian
    .abilities(&[
        when_enters(&Effect::Search {
            player: you(),
            filter: Filter::Types(Types::INSTANT),
            count: Amount::Fixed(3),
            found: Found::ExileWithThis,
        }),
        Ability::activated(Cost::of(mana("{X}"), &[CostPart::TAP])).effect(&may_cast_on(
            you(),
            Objects::ExiledWithThis,
            &CastTerms::FREE.spells(&WITH_X),
        )),
    ])
    .card();
