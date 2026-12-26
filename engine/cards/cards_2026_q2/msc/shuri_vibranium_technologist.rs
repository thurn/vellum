// Generated from the card store by `just card header`: notes go below the end marker.
//! Shuri, Vibranium Technologist {2}{W/U}
//! Legendary Creature — Human Artificer Hero, 2/2
//!
//! Vigilance
//! When Shuri enters, choose one —
//! • Create a 1/1 colorless Robot Hero artifact creature token with flying.
//! • Draw a card.
// End of the generated card header.
// Provisional (unread 76e4d972e9b3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static ROBOT_HERO: CardDef = unprinted_token(
    "Robot Hero Token",
    Supertypes::NONE,
    Types::ARTIFACT.union(Types::CREATURE),
    Subtypes::of(&[Subtype::Robot, Subtype::Hero]),
    Colors::NONE,
    Some((1, 1)),
)
.keywords(Keywords::FLYING)
.card();

pub static CARD: CardDef = Printed::ShuriVibraniumTechnologist
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(&create_tokens(you(), &ROBOT_HERO, 1), &[]),
            Mode::new(&draw(you(), 1), &[]),
        ])),
    ])
    .card()
    .creating(&[&ROBOT_HERO]);
