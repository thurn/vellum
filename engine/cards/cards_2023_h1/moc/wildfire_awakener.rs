// Generated from the card store by `just card header`: notes go below the end marker.
//! Wildfire Awakener {X}{1}{R}{W}
//! Creature — Human Wizard, 3/2
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! When this creature enters, create X 1/1 red Elemental creature tokens with "Whenever this token
//! becomes tapped, it deals 1 damage to target player."
// End of the generated card header.
// Provisional (unread 7d78e7208788, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Wildfire Awakener
static ELEMENTAL: CardDef = Token::ElementalTokenR
    .abilities(&[Ability::triggered(&Trigger::BECOMES_TAPPED)
        .target(&TargetSpec::player())
        .effect(&deal_damage_to(target_player(), 1))])
    .card();

pub static CARD: CardDef = Printed::WildfireAwakener
    .keywords(Keywords::CONVOKE)
    .abilities(&[when_enters(&create_tokens_arriving(
        you(),
        &ELEMENTAL,
        Amount::X,
        Arrival::NONE,
    ))])
    .card()
    .creating(&[&ELEMENTAL]);
