// Generated from the card store by `just card header`: notes go below the end marker.
//! Lantern Bearer {U}
//! Creature — Spirit, 1/1
//!
//! Flying
//! Disturb {2}{U} (You may cast this card from your graveyard transformed for its disturb cost.)
//!
//! Lanterns' Lift
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+1 and has flying.
//! If Lanterns' Lift would be put into a graveyard from anywhere, exile it instead.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::LanternBearer,
    PrintedShape::LanternBearer,
    &[
        Printed::LanternBearer
            .keywords(Keywords::FLYING)
            .casting(&[CastingOption::Disturb(mana("{2}{U}"))]),
        Printed::LanternsLift
            .abilities(&[
                Ability::spell().target(&TargetSpec::creature()),
                Ability::static_ability(&LayerSpec {
                    affected: Objects::AttachedTo,
                    condition: None,
                    modifications: &[
                        Modification::ModifyPt(1, 1),
                        Modification::AddKeywords(Keywords::FLYING),
                    ],
                }),
                Ability::replacing(&Replacement::put_into(
                    &Filter::Named("Lanterns' Lift"),
                    Zone::Graveyard,
                    Zone::Exile,
                )),
            ])
            .casting(&[CastingOption::Disturb(mana("{2}{U}"))]),
    ],
);
