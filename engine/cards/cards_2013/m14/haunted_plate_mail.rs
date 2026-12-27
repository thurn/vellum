// Generated from the card store by `just card header`: notes go below the end marker.
//! Haunted Plate Mail {4}
//! Artifact — Equipment
//!
//! Equipped creature gets +4/+4.
//! {0}: Until end of turn, this permanent becomes a 4/4 Spirit artifact creature that's no longer
//! an Equipment. Activate only if you control no creatures.
//! Equip {4} ({4}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HauntedPlateMail
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(4, 4)],
        }),
        Ability::activated(Cost::mana(ManaCost::NONE))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::Equal,
                Amount::Fixed(0),
            ))
            .effect(&modify(
                this(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
                    Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                    Modification::SetSubtype(Subtype::Spirit),
                    Modification::RemoveSubtype(Subtype::Equipment),
                ],
                Duration::EndOfTurn,
            )),
        Ability::equip(mana("{4}")),
    ])
    .card();
