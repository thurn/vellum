// Generated from the card store by `just card header`: notes go below the end marker.
//! Descendant of Kiyomaro {1}{W}{W}
//! Creature — Human Soldier, 2/3
//!
//! As long as you have more cards in hand than each opponent, this creature gets +1/+2 and has
//! "Whenever this creature deals combat damage, you gain 3 life."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DescendantOfKiyomaro
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&hand_of(&Players::You)),
            Comparison::MoreThan,
            Amount::Most(
                Players::EachOpponent,
                &Amount::Count(&hand_of(&Players::You)),
            ),
        )),
        modifications: &[Modification::ModifyPt(1, 2), Modification::grant(0)],
    })])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .grants(&[Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE).effect(&gain_life(you(), 3))])
    .card();
