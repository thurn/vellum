// Generated from the card store by `just card header`: notes go below the end marker.
//! Slayer of the Wicked {3}{W}
//! Creature — Human Soldier, 3/2
//!
//! When this creature enters, you may destroy target Vampire, Werewolf, or Zombie.
// End of the generated card header.
// Phase draft 4e6db0e656cb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SlayerOfTheWicked
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Vampire),
                Filter::Subtype(Subtype::Werewolf),
                Filter::Subtype(Subtype::Zombie),
            ]),
        ))
        .effect(&may(you(), &destroy(target())))])
    .card();
