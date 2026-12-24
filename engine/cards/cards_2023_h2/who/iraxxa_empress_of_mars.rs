// Generated from the card store by `just card header`: notes go below the end marker.
//! Iraxxa, Empress of Mars {2}{R}{R}
//! Legendary Creature — Alien Warrior, 5/4
//!
//! Trample
//! Battle cry (Whenever this creature attacks, each other attacking creature gets +1/+0 until end
//! of turn.)
//! Paradox — Whenever you cast a spell from anywhere other than your hand, create a 2/2 red Alien
//! Warrior creature token.
// End of the generated card header.
// Provisional (unread e9ee922966fc, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Iraxxa, Empress of Mars
static ALIEN_WARRIOR: CardDef = Token::AlienWarriorToken.card();

pub static CARD: CardDef = Printed::IraxxaEmpressOfMars
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::battle_cry(),
        Ability::triggered(&const { Trigger::casts_outside_hand(Players::You, Filter::Any) })
            .effect(&create_tokens(you(), &ALIEN_WARRIOR, 1)),
    ])
    .flavor_words(&[FlavorWord::new(1, "Paradox")])
    .card()
    .creating(&[&ALIEN_WARRIOR]);
