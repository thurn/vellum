// Generated from the card store by `just card header`: notes go below the end marker.
//! Renowned Weaponsmith {1}{U}
//! Creature — Human Artificer, 1/3
//!
//! {T}: Add {C}{C}. Spend this mana only to cast artifact spells or activate abilities of
//! artifacts.
//! {U}, {T}: Search your library for a card named Heart-Piercer Bow or Vial of Dragonfire, reveal
//! it, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RenownedWeaponsmith
    .abilities(&[
        Ability::tap_for_mana(ManaSet::of(ManaColor::Colorless, 2)).spent_only(&ManaRestriction {
            cast: Filter::Types(Types::ARTIFACT),
            from: ZoneSet::ALL,
            also: AlsoPays::AbilitiesOf(&Filter::Types(Types::ARTIFACT)),
            rider: None,
        }),
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP])).effect(&search(
            you(),
            Filter::AnyOf(&[
                Filter::Named("Heart-Piercer Bow"),
                Filter::Named("Vial of Dragonfire"),
            ]),
            Found::RevealToHand,
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
