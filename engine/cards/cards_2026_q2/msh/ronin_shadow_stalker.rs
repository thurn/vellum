// Generated from the card store by `just card header`: notes go below the end marker.
//! Ronin, Shadow Stalker {2}{B}
//! Legendary Creature — Human Rogue Hero, 3/3
//!
//! Pay 2 life: Add two mana of any one color. Spend this mana only to cast Equipment spells or
//! activate equip abilities. Activate only once each turn.
//! {T}, Sacrifice an Equipment attached to Ronin: Target creature gets -4/-4 until end of turn.
//! Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EQUIPMENT_OR_EQUIP: ManaRestriction = ManaRestriction {
    cast: Filter::Subtype(Subtype::Equipment),
    from: ZoneSet::ALL,
    also: AlsoPays::EquipAbilities,
    rider: None,
};
pub static CARD: CardDef = Printed::RoninShadowStalker
    .abilities(&[
        Ability::mana(
            Cost::of_parts(&[CostPart::Life(2)]),
            ManaSet::any_color(2),
        )
        .spent_only(&EQUIPMENT_OR_EQUIP)
        .once_each_turn(),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::sacrifice(Filter::All(&[
                Filter::Subtype(Subtype::Equipment),
                Filter::AttachedTo(&Objects::This),
            ])),
        ]))
        .as_a_sorcery()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-4, -4)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
