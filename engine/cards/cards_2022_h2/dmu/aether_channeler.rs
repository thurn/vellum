// Generated from the card store by `just card header`: notes go below the end marker.
//! Aether Channeler {2}{U}
//! Creature — Human Wizard, 2/1
//!
//! When this creature enters, choose one —
//! • Create a 1/1 white Bird creature token with flying.
//! • Return another target nonland permanent to its owner's hand.
//! • Draw a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BIRD: CardDef = Token::BirdTokenW.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::AetherChanneler
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(&create_tokens(you(), &BIRD, 1), &[]),
            Mode::new(
                &return_to_hand(target()),
                &[TargetSpec::one(TargetKind::Permanent, nonland()).other()],
            ),
            Mode::new(&draw(you(), 1), &[]),
        ])),
    ])
    .card()
    .creating(&[&BIRD]);
