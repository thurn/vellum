// Generated from the card store by `just card header`: notes go below the end marker.
//! Gadget Technician {2}{U}{R}
//! Creature — Goblin Artificer, 3/2
//!
//! When this creature enters or is turned face up, create a 1/1 colorless Thopter artifact creature
//! token with flying.
//! Disguise {U/R}{U/R} (You may cast this card face down for {3} as a 2/2 creature with ward {2}.
//! Turn it face up any time for its disguise cost.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Gadget Technician
static THOPTER: CardDef = Token::ThopterTokenC11.keywords(Keywords::FLYING).card();

pub static CARD: CardDef =
    Printed::GadgetTechnician
        .abilities(&[
            Ability::triggered(&Trigger::ENTERS.also(&Trigger::TURNED_FACE_UP))
                .effect(&create_tokens(you(), &THOPTER, 1)),
        ])
        .casting(&[CastingOption::Disguise(Cost::mana(mana("{U/R}{U/R}")))])
        .card()
        .creating(&[&THOPTER]);
