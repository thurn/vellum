// Generated from the card store by `just card header`: notes go below the end marker.
//! Tandem Lookout {2}{U}
//! Creature — Human Scout, 2/1
//!
//! Soulbond (You may pair this creature with another unpaired creature when either enters. They
//! remain paired for as long as you control both of them.)
//! As long as Tandem Lookout is paired with another creature, each of those creatures has "Whenever
//! this creature deals damage to an opponent, draw a card."
// End of the generated card header.
// Provisional (unread 7fa15fe94705, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TandemLookout
    .abilities(&[
        Ability::soulbond(),
        Ability::soulbond_other(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Pair,
            condition: Some(Condition::Paired(Objects::This)),
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::triggered(&Trigger::DEALS_DAMAGE_TO_AN_OPPONENT).effect(&draw(you(), 1))])
    .card();
