// Generated from the card store by `just card header`: notes go below the end marker.
//! Cutthroat il-Dal {3}{B}
//! Creature — Human Rogue, 4/1
//!
//! Hellbent — This creature has shadow as long as you have no cards in hand. (It can block or be
//! blocked by only creatures with shadow.)
// End of the generated card header.
// Provisional (unread 7309bffb12aa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CutthroatIlDal
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&hand_of(&Players::You)),
            Comparison::Equal,
            Amount::Fixed(0),
        )),
        modifications: &[Modification::AddKeywords(Keywords::SHADOW)],
    })])
    .flavor_words(&[FlavorWord::new(0, "Hellbent")])
    .card();
