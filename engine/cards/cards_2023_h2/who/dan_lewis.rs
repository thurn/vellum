// Generated from the card store by `just card header`: notes go below the end marker.
//! Dan Lewis {1}{R}
//! Legendary Creature — Human, 2/2
//!
//! Noncreature, non-Equipment artifacts you control are Equipment in addition to their other types
//! and have "Equipped creature gets +1/+0" and equip {1}.
//! Doctor's companion (You can have two commanders if the other is the Doctor.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DanLewis
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Not(&Filter::Types(Types::CREATURE)),
                Filter::Not(&Filter::Subtype(Subtype::Equipment)),
                yours(),
            ])),
            condition: None,
            modifications: &[
                Modification::AddSubtype(Subtype::Equipment),
                Modification::grant(0),
                Modification::grant(1),
            ],
        }),
        Ability::commander_keyword(CommanderKeyword::DoctorsCompanion),
    ])
    .grants(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
        Ability::equip(mana("{1}")),
    ])
    .card();
