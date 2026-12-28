// Generated from the card store by `just card header`: notes go below the end marker.
//! Avengers Tower
//! Land
//!
//! {T}: Add {C}.
//! {T}: Add one mana of any color. Spend this mana only to cast a Hero spell or to activate an
//! ability of a Hero source.
//! {4}, {T}: Look at the top three cards of your library. You may reveal a Hero card from among
//! them and put it into your hand. Put the rest on the bottom of your library in any order.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvengersTower
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::tap_for_mana(ManaSet::any_color(1)).spent_only(&ManaRestriction {
            cast: Filter::Subtype(Subtype::Hero),
            from: ZoneSet::ALL,
            also: AlsoPays::AbilitiesOfSources(&Filter::Subtype(Subtype::Hero)),
            rider: None,
        }),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP])).effect(&dig(
            you(),
            3,
            Taken::Choose(&may_reveal_into_hand(Filter::Subtype(Subtype::Hero))),
            LibraryOrder::Any,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
