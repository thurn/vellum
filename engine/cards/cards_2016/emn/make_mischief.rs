// Generated from the card store by `just card header`: notes go below the end marker.
//! Make Mischief {2}{R}
//! Sorcery
//!
//! Make Mischief deals 1 damage to any target. Create a 1/1 red Devil creature token. It has "When
//! this token dies, it deals 1 damage to any target."
// End of the generated card header.
// Provisional (unread 35bcba922936, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Make Mischief
static DEVIL: CardDef = Token::DevilToken
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();

pub static CARD: CardDef = Printed::MakeMischief
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(1),
            create_tokens(you(), &DEVIL, 1),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop, Join::Stop])
        .refers(&[(1, Reference::It), (2, Reference::It)])])
    .card()
    .creating(&[&DEVIL]);
