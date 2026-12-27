// Generated from the card store by `just card header`: notes go below the end marker.
//! Kazuul, Tyrant of the Cliffs {3}{R}{R}
//! Legendary Creature — Ogre Warrior, 5/4
//!
//! Whenever a creature an opponent controls attacks, if you're the defending player, create a 3/3
//! red Ogre creature token unless that creature's controller pays {3}.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static OGRE: CardDef = Token::OgreToken.card();
const ATTACKED: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::EachOpponent),
        Filter::AttackingYouOrYourPlaneswalkers,
    ])),
);

pub static CARD: CardDef = Printed::KazuulTyrantOfTheCliffs
    .abilities(&[Ability::triggered(&ATTACKED).effect(&unless_pays(
        &create_tokens(you(), &OGRE, 1),
        controller_of(that_card()),
        mana("{3}"),
    ))])
    .card()
    .creating(&[&OGRE]);
