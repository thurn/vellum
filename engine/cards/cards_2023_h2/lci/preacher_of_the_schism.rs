// Generated from the card store by `just card header`: notes go below the end marker.
//! Preacher of the Schism {2}{B}
//! Creature — Vampire Cleric, 2/4
//!
//! Deathtouch
//! Whenever this creature attacks the player with the most life or tied for most life, create a 1/1
//! white Vampire creature token with lifelink.
//! Whenever this creature attacks while you have the most life or are tied for most life, you draw
//! a card and you lose 1 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static VAMPIRE: CardDef = Token::VampireToken.keywords(Keywords::LIFELINK).card();

static ATTACKS_THE_LEADER: Trigger = Trigger::ATTACKS.attacking(Players::MostLife);

/// "While you have the most life or are tied for most life."
const YOU_HAVE_THE_MOST_LIFE: Condition = Condition::Compare(
    Amount::Life(Players::You),
    Comparison::AtLeast,
    Amount::Most(Players::EachPlayer, &Amount::Life(Players::You)),
);

pub static CARD: CardDef = Printed::PreacherOfTheSchism
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::triggered(&ATTACKS_THE_LEADER).effect(&create_tokens(you(), &VAMPIRE, 1)),
        Trigger::ATTACKS
            .while_(&YOU_HAVE_THE_MOST_LIFE)
            .effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)])),
    ])
    .card()
    .creating(&[&VAMPIRE]);
