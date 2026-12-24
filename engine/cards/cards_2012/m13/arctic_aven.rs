// Generated from the card store by `just card header`: notes go below the end marker.
//! Arctic Aven {2}{U}
//! Creature — Bird Wizard, 2/1
//!
//! Flying
//! This creature gets +1/+1 as long as you control a Plains.
//! {W}: This creature gains lifelink until end of turn. (Damage dealt by this creature also causes
//! you to gain that much life.)
// End of the generated card header.
// Provisional (unread 12579d0c6151, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcticAven
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Subtype(Subtype::Plains),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::mana(mana("{W}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::LIFELINK)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
