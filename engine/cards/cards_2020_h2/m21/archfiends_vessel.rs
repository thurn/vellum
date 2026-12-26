// Generated from the card store by `just card header`: notes go below the end marker.
//! Archfiend's Vessel {B}
//! Creature — Human Cleric, 1/1
//!
//! Lifelink (Damage dealt by this creature also causes you to gain that much life.)
//! When this creature enters, if it entered from your graveyard or you cast it from your graveyard,
//! exile it. If you do, create a 5/5 black Demon creature token with flying.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static DEMON: CardDef = Token::DemonToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::ArchfiendsVessel
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::EnteredOrCastFromYour(Zone::Graveyard))
        .effect(&sequence(&[
            exile(this()),
            if_then(if_you_do(), &create_tokens(you(), &DEMON, 1)),
        ]))])
    .card()
    .creating(&[&DEMON]);
