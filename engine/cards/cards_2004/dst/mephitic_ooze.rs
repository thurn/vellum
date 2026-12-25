// Generated from the card store by `just card header`: notes go below the end marker.
//! Mephitic Ooze {4}{B}
//! Creature — Ooze, 0/5
//!
//! This creature gets +1/+0 for each artifact you control.
//! Whenever this creature deals combat damage to a creature, destroy that creature. The creature
//! can't be regenerated.
// End of the generated card header.
// Provisional (unread bd9087b19853, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MephiticOoze
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                ]))),
                &Amount::Fixed(0),
                PtSigns::Plus,
            )],
        }),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_CREATURE)
            .effect(&destroy_without_regeneration(that_card())),
    ])
    .wordings(&[Wording::of(1).refers(&[
        (1, Reference::That(ReferenceNoun::Creature)),
        (2, Reference::The(ReferenceNoun::Creature)),
    ])])
    .card();
