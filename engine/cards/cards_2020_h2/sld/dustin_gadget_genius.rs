// Generated from the card store by `just card header`: notes go below the end marker.
//! Dustin, Gadget Genius {2}{W}{U}
//! Legendary Creature — Human, 2/3
//!
//! {T}: Add {C}{C}. Spend this mana only to cast artifact spells or activate abilities of
//! artifacts.
//! Partner—Friends forever (You can have two commanders if both have this ability.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DustinGadgetGenius
    .abilities(&[
        Ability::tap_for_mana(ManaSet::of(ManaColor::Colorless, 2)).spent_only(&ManaRestriction {
            cast: Filter::Types(Types::ARTIFACT),
            from: ZoneSet::ALL,
            also: AlsoPays::AbilitiesOf(&Filter::Types(Types::ARTIFACT)),
            rider: None,
        }),
        Ability::commander_keyword(CommanderKeyword::PartnerVariant("Friends forever")),
    ])
    .card();
