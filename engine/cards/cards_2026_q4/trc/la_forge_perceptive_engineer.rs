// Generated from the card store by `just card header`: notes go below the end marker.
//! La Forge, Perceptive Engineer {1}{U}
//! Legendary Creature — Human Artificer, 1/4
//!
//! Vigilance (Attacking doesn't cause this creature to tap.)
//! {T}: Add {U}. Spend this mana only to cast an artifact spell.
// End of the generated card header.
// Provisional (unread c973b87104e1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LaForgePerceptiveEngineer
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)).spent_only(&ManaRestriction {
            cast: Filter::Types(Types::ARTIFACT),
            from: ZoneSet::ALL,
            also: AlsoPays::Nothing,
            rider: None,
        }),
    ])
    .card();
