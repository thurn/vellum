// Generated from the card store by `just card header`: notes go below the end marker.
//! Jorubai Murk Lurker {2}{U}
//! Creature — Leech, 1/3
//!
//! This creature gets +1/+1 as long as you control a Swamp.
//! {1}{B}: Target creature gains lifelink until end of turn. (Damage dealt by the creature also
//! causes its controller to gain that much life.)
// End of the generated card header.
// Phase draft e90e69141f41: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JorubaiMurkLurker
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Subtype(Subtype::Swamp),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::mana(mana("{1}{B}")))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::LIFELINK)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
