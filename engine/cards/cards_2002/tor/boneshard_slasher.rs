// Generated from the card store by `just card header`: notes go below the end marker.
//! Boneshard Slasher {1}{B}
//! Creature — Horror, 1/1
//!
//! Flying
//! Threshold — As long as there are seven or more cards in your graveyard, this creature gets +2/+2
//! and has "When this creature becomes the target of a spell or ability, sacrifice it."
// End of the generated card header.
// Provisional (unread ed1e34ccdd6d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoneshardSlasher
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&graveyard_of(&Players::You)),
            Comparison::AtLeast,
            Amount::Fixed(7),
        )),
        modifications: &[Modification::ModifyPt(2, 2), Modification::grant(0)],
    })])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name), (2, Reference::It)])])
    .flavor_words(&[FlavorWord::new(0, "Threshold")])
    .grants(&[
        Ability::triggered(&Trigger::BECOMES_TARGET_OF_SPELL_OR_ABILITY).effect(&sacrifice(this())),
    ])
    .card();
