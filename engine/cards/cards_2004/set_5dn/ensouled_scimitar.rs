// Generated from the card store by `just card header`: notes go below the end marker.
//! Ensouled Scimitar {3}
//! Artifact — Equipment
//!
//! {3}: This artifact becomes a 1/5 Spirit artifact creature with flying until end of turn.
//! (Equipment that's a creature can't equip a creature.)
//! Equipped creature gets +1/+5.
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread a4834f7d20dd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EnsouledScimitar
    .abilities(&[
        Ability::activated(Cost::mana(mana("{3}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(5)),
                Modification::AddKeywords(Keywords::FLYING),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                Modification::SetSubtype(Subtype::Spirit),
            ],
            Duration::EndOfTurn,
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 5)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();
