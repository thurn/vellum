// Generated from the card store by `just card header`: notes go below the end marker.
//! Freya Crescent {R}
//! Legendary Creature — Rat Knight, 1/1
//!
//! Jump — During your turn, Freya Crescent has flying.
//! {T}: Add {R}. Spend this mana only to cast an Equipment spell or activate an equip ability.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EQUIPMENT_OR_EQUIP: ManaRestriction = ManaRestriction {
    cast: Filter::Subtype(Subtype::Equipment),
    from: ZoneSet::ALL,
    also: AlsoPays::EquipAbilities,
    rider: None,
};

pub static CARD: CardDef = Printed::FreyaCrescent
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::TurnOf(Players::You)),
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)).spent_only(&EQUIPMENT_OR_EQUIP),
    ])
    .flavor_words(&[FlavorWord::new(0, "Jump")])
    .card();
