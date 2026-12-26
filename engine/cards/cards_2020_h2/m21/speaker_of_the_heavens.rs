// Generated from the card store by `just card header`: notes go below the end marker.
//! Speaker of the Heavens {W}
//! Creature — Human Cleric, 1/1
//!
//! Vigilance, lifelink (Attacking doesn't cause this creature to tap. Damage dealt by this creature
//! also causes you to gain that much life.)
//! {T}: Create a 4/4 white Angel creature token with flying. Activate only if you have at least 7
//! life more than your starting life total and only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ANGEL: CardDef = Token::AngelToken.keywords(Keywords::FLYING).card();

/// "Activate only if you have at least 7 life more than your starting life total."
const SEVEN_ABOVE_STARTING: Condition = Condition::Compare(
    Amount::Life(Players::You),
    Comparison::AtLeast,
    Amount::Plus(7, &Amount::StartingLife(Players::You)),
);

pub static CARD: CardDef = Printed::SpeakerOfTheHeavens
    .keywords(Keywords::LIFELINK.union(Keywords::VIGILANCE))
    .abilities(&[Ability::activated(Cost::TAP)
        .as_a_sorcery()
        .only_if(&SEVEN_ABOVE_STARTING)
        .effect(&create_tokens(you(), &ANGEL, 1))])
    .card()
    .creating(&[&ANGEL]);
