// Generated from the card store by `just card header`: notes go below the end marker.
//! Dalakos, Crafter of Wonders {1}{U}{R}
//! Legendary Creature — Merfolk Artificer, 2/4
//!
//! {T}: Add {C}{C}. Spend this mana only to cast artifact spells or activate abilities of
//! artifacts.
//! Equipped creatures you control have flying and haste.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ARTIFACT_MANA: ManaRestriction = ManaRestriction {
    cast: Filter::Types(Types::ARTIFACT),
    from: ZoneSet::ALL,
    also: AlsoPays::AbilitiesOf(&Filter::Types(Types::ARTIFACT)),
    rider: None,
};

pub static CARD: CardDef = Printed::DalakosCrafterOfWonders
    .abilities(&[
        Ability::tap_for_mana(ManaSet::of(ManaColor::Colorless, 2)).spent_only(&ARTIFACT_MANA),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[creature_you_control(), Filter::Equipped])),
            condition: None,
            modifications: &[Modification::AddKeywords(
                Keywords::FLYING.union(Keywords::HASTE),
            )],
        }),
    ])
    .card();
