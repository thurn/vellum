// Generated from the card store by `just card header`: notes go below the end marker.
//! Giant Inheritance {4}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +5/+5 and has "Whenever this creature attacks, create a Monster Role
//! token attached to up to one target attacking creature." (Enchanted creature gets +1/+1 and has
//! trample.)
//! When this Aura is put into a graveyard from the battlefield, return it to its owner's hand.
// End of the generated card header.
// Provisional (unread 3d90b289b614, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{MONSTER_ROLE, create_role};

pub static CARD: CardDef = Printed::GiantInheritance
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(5, 5), Modification::grant(0)],
        }),
        Ability::triggered(&Trigger::DIES).effect(&return_to_hand(that_card_from_your_graveyard())),
    ])
    .grants(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
        ))
        .effect(&Effect::Keyword(&create_role(&MONSTER_ROLE, target())))])
    .card()
    .creating(&[&MONSTER_ROLE]);
