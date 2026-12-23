// Generated from the card store by `just card header`: notes go below the end marker.
//! Elegy Acolyte {2}{B}{B}
//! Creature — Human Cleric, 4/4
//!
//! Lifelink
//! Whenever one or more creatures you control deal combat damage to a player, you draw a card and
//! lose 1 life.
//! Void — At the beginning of your end step, if a nonland permanent left the battlefield this turn
//! or a spell was warped this turn, create a 2/2 colorless Robot artifact creature token.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Elegy Acolyte
static ROBOT: CardDef = Token::RobotTokenC22.card();

pub static CARD: CardDef = Printed::ElegyAcolyte
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::triggered(&Trigger::combat_damage_batch(
            Filter::All(&[creature(), yours()]),
            Players::EachPlayer,
        ))
        .effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::VOID)
            .effect(&create_tokens(you(), &ROBOT, 1)),
    ])
    .card()
    .creating(&[&ROBOT]);
