// Generated from the card store by `just card header`: notes go below the end marker.
//! Rakdos Pit Dragon {2}{R}{R}
//! Creature — Dragon, 3/3
//!
//! {R}{R}: This creature gains flying until end of turn.
//! {R}: This creature gets +1/+0 until end of turn.
//! Hellbent — This creature has double strike as long as you have no cards in hand.
// End of the generated card header.
// Provisional (unread 5fc0ac4798a0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RakdosPitDragon
    .abilities(&[
        Ability::activated(Cost::mana(mana("{R}{R}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&hand_of(&Players::You)),
                Comparison::Equal,
                Amount::Fixed(0),
            )),
            modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
        }),
    ])
    .flavor_words(&[FlavorWord::new(2, "Hellbent")])
    .card();
