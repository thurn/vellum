// Generated from the card store by `just card header`: notes go below the end marker.
//! Ronin Warclub {3}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+1.
//! Whenever a creature you control enters, attach this Equipment to that creature.
//! Equip {5} ({5}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread 01ab4a5cf484, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::RoninWarclub
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 1)],
        }),
        Ability::triggered(&TRIGGER_0).effect(&attach(this(), that_card())),
        Ability::equip(mana("{5}")),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();
