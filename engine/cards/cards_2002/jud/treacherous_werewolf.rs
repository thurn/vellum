// Generated from the card store by `just card header`: notes go below the end marker.
//! Treacherous Werewolf {2}{B}
//! Creature — Werewolf Minion, 2/2
//!
//! Threshold — As long as there are seven or more cards in your graveyard, this creature gets +2/+2
//! and has "When this creature dies, you lose 4 life."
// End of the generated card header.
// Provisional (unread 1787f40e59d8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TreacherousWerewolf
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&graveyard_of(&Players::You)),
            Comparison::AtLeast,
            Amount::Fixed(7),
        )),
        modifications: &[Modification::ModifyPt(2, 2), Modification::grant(0)],
    })])
    .wordings(&[Wording::of(0).says_you()])
    .flavor_words(&[FlavorWord::new(0, "Threshold")])
    .grants(&[Ability::triggered(&Trigger::DIES).effect(&lose_life(you(), 4))])
    .card();
