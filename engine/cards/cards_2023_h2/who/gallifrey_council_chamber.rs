// Generated from the card store by `just card header`: notes go below the end marker.
//! Gallifrey Council Chamber
//! Legendary Land
//!
//! When Gallifrey Council Chamber enters, surveil 1. (Look at the top card of your library. You may
//! put that card into your graveyard.)
//! {T}: Add {C}.
//! {T}: Add one mana of any color. Spend this mana only to cast a Time Lord or Alien spell or
//! activate an ability of a Time Lord or Alien.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TIME_LORD_OR_ALIEN: Filter = Filter::AnyOf(&[
    Filter::Subtype(Subtype::TimeLord),
    Filter::Subtype(Subtype::Alien),
]);

pub static CARD: CardDef = Printed::GallifreyCouncilChamber
    .abilities(&[
        when_enters(&surveil(you(), 1)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::tap_for_mana(ManaSet::any_color(1)).spent_only(&ManaRestriction {
            cast: TIME_LORD_OR_ALIEN,
            from: ZoneSet::ALL,
            also: AlsoPays::AbilitiesOf(&TIME_LORD_OR_ALIEN),
            rider: None,
        }),
    ])
    .card();
