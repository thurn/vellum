// Generated from the card store by `just card header`: notes go below the end marker.
//! Glen Elendra Pranksters {3}{U}
//! Creature — Faerie Wizard, 1/3
//!
//! Flying
//! Whenever you cast a spell during an opponent's turn, you may return target creature you control
//! to its owner's hand.
// End of the generated card header.
// Provisional (unread bb3bd7b8ff2e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlenElendraPranksters
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any))
            .triggers_while(&Condition::TurnOf(Players::EachOpponent))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&may(you(), &return_to_hand(target()))),
    ])
    .card();
