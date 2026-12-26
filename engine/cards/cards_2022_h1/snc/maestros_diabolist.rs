// Generated from the card store by `just card header`: notes go below the end marker.
//! Maestros Diabolist {U}{B}{R}
//! Creature — Vampire Warrior, 1/4
//!
//! Deathtouch, haste
//! Whenever this creature attacks, if you don't control a Devil token, create a tapped and
//! attacking 1/1 red Devil creature token with "When this token dies, it deals 1 damage to any
//! target."
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Maestros Diabolist
static DEVIL: CardDef = Token::DevilToken
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();

pub static CARD: CardDef = Printed::MaestrosDiabolist
    .keywords(Keywords::DEATHTOUCH.union(Keywords::HASTE))
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .only_if(&Condition::Not(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Devil),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
                Filter::Token,
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )))
        .effect(&create_attacking_tokens(you(), &DEVIL, 1, each_opponent()))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card()
    .creating(&[&DEVIL]);
