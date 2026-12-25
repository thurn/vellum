// Generated from the card store by `just card header`: notes go below the end marker.
//! Armguard Familiar {1}{U}
//! Artifact Creature — Equipment Beast, 2/1
//!
//! Ward {2} (Whenever this permanent becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {2}.)
//! Equipped creature gets +2/+1 and has ward {2}.
//! Reconfigure {4} ({4}: Attach to target creature you control; or unattach from a creature.
//! Reconfigure only as a sorcery. While attached, this isn't a creature.)
// End of the generated card header.
// Provisional (unread caad1e2059fb, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArmguardFamiliar
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 1), Modification::grant(0)],
        }),
        Ability::reconfigure_attach(mana("{4}")),
        Ability::reconfigure_unattach(mana("{4}")),
    ])
    .grants(&[Ability::ward(Cost::mana(mana("{2}")))])
    .card();
