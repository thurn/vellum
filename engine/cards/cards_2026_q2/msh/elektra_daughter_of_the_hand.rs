// Generated from the card store by `just card header`: notes go below the end marker.
//! Elektra, Daughter of the Hand {2}{B}{B}
//! Legendary Creature — Human Ninja Villain, 3/3
//!
//! Sneak {1}{B}{B} (You may cast this spell for {1}{B}{B} if you also return an unblocked attacker
//! you control to hand during the declare blockers step. She enters tapped and attacking.)
//! When Elektra enters, destroy target creature an opponent controls with power 3 or less.
// End of the generated card header.
// Phase draft 679551dcf2bc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElektraDaughterOfTheHand
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
                power_at_most(3),
            ]),
        ))
        .effect(&destroy(target()))])
    .casting(&[CastingOption::keyed(CostKeyword::Sneak, mana("{1}{B}{B}"))])
    .card();
