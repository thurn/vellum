// Generated from the card store by `just card header`: notes go below the end marker.
//! Nezumi Linkbreaker {B}
//! Creature — Rat Warlock, 1/1
//!
//! When this creature dies, create a 1/1 red Mercenary creature token with "{T}: Target creature
//! you control gets +1/+0 until end of turn. Activate only as a sorcery."
// End of the generated card header.
// Provisional (unread 50861524bd15, proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Nezumi Linkbreaker
static MERCENARY: CardDef = Token::MercenaryToken
    .abilities(&[Ability::activated(Cost::TAP)
        .as_a_sorcery()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))])
    .card();

pub static CARD: CardDef = Printed::NezumiLinkbreaker
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &MERCENARY, 1))])
    .card()
    .creating(&[&MERCENARY]);
