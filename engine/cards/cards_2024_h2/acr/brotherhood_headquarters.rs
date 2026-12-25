// Generated from the card store by `just card header`: notes go below the end marker.
//! Brotherhood Headquarters
//! Land
//!
//! {T}: Add {C}.
//! {T}: Add one mana of any color. Spend this mana only to cast an Assassin spell or a spell that
//! has freerunning, or to activate an ability of an Assassin source.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ASSASSIN: Filter = Filter::Subtype(Subtype::Assassin);

pub static CARD: CardDef = Printed::BrotherhoodHeadquarters
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::tap_for_mana(ManaSet::any_color(1)).spent_only(&ManaRestriction {
            cast: Filter::AnyOf(&[ASSASSIN, Filter::HasFreerunning]),
            from: ZoneSet::ALL,
            also: AlsoPays::AbilitiesOfSources(&ASSASSIN),
            rider: None,
        }),
    ])
    .card();
