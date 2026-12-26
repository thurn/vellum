// Generated from the card store by `just card header`: notes go below the end marker.
//! Plate Armor {2}{W}
//! Artifact — Equipment
//!
//! Equipped creature gets +3/+3 and has ward {1}. (Whenever equipped creature becomes the target of
//! a spell or ability an opponent controls, counter it unless that player pays {1}.)
//! Equip {3}. This ability costs {1} less to activate for each other Equipment you control. ({3}:
//! Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each other Equipment you control."
const OTHER_EQUIPMENT: &Amount = &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Equipment),
    Filter::Whose(&Players::You),
]))));

pub static CARD: CardDef = Printed::PlateArmor
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(3, 3), Modification::grant(0)],
        }),
        Ability::equip(mana("{3}")).costs_less_by(OTHER_EQUIPMENT),
    ])
    .grants(&[Ability::ward(Cost::mana(mana("{1}")))])
    .card();
