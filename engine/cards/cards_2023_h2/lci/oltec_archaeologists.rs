// Generated from the card store by `just card header`: notes go below the end marker.
//! Oltec Archaeologists {4}{W}
//! Creature — Human Artificer Scout, 4/4
//!
//! When this creature enters, choose one —
//! • Return target artifact card from your graveyard to your hand.
//! • Scry 3. (Look at the top three cards of your library, then put any number of them on the
//! bottom and the rest on top in any order.)
// End of the generated card header.
// Provisional (unread 9550f5de035a, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OltecArchaeologists
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(
                &return_to_hand(target()),
                &[TargetSpec::one(
                    TargetKind::GraveyardCard,
                    Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
                )],
            ),
            Mode::new(&scry(you(), 3), &[]),
        ])),
    ])
    .card();
