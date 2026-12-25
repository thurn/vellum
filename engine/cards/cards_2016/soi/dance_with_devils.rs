// Generated from the card store by `just card header`: notes go below the end marker.
//! Dance with Devils {3}{R}
//! Instant
//!
//! Create two 1/1 red Devil creature tokens. They have "When this token dies, it deals 1 damage to
//! any target."
// End of the generated card header.
// Provisional (unread 17524d66da56, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Dance with Devils
static DEVIL: CardDef = Token::DevilToken
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();

pub static CARD: CardDef = Printed::DanceWithDevils
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &DEVIL, 2))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&DEVIL]);
