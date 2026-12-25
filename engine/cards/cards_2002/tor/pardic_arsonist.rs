// Generated from the card store by `just card header`: notes go below the end marker.
//! Pardic Arsonist {2}{R}{R}
//! Creature — Human Barbarian, 3/3
//!
//! Threshold — As long as there are seven or more cards in your graveyard, this creature has "When
//! this creature enters, it deals 3 damage to any target."
// End of the generated card header.
// Provisional (unread 220ea2095d90, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PardicArsonist
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&graveyard_of(&Players::You)),
            Comparison::AtLeast,
            Amount::Fixed(7),
        )),
        modifications: &[Modification::grant(0)],
    })])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name), (2, Reference::It)])])
    .flavor_words(&[FlavorWord::new(0, "Threshold")])
    .grants(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(3))])
    .card();
