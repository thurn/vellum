// Generated from the card store by `just card header`: notes go below the end marker.
//! Sawblade Slinger {3}{G}
//! Creature — Human Archer, 4/3
//!
//! When this creature enters, choose up to one —
//! • Destroy target artifact an opponent controls.
//! • This creature fights target Zombie an opponent controls.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MODAL: Modal = Modal::choose(
    ModeCount::up_to(&Amount::Fixed(1), 2),
    &[
        Mode::new(
            &destroy(target()),
            &[TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::EachOpponent),
            ]))],
        ),
        Mode::new(
            &fight(this(), target()),
            &[TargetSpec::permanent(Filter::All(&[
                Filter::Subtype(Subtype::Zombie),
                Filter::Whose(&Players::EachOpponent),
            ]))],
        ),
    ],
);

pub static CARD: CardDef = Printed::SawbladeSlinger
    .abilities(&[Ability::triggered(&Trigger::ENTERS).choosing(&MODAL)])
    .card();
