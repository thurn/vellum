// Generated from the card store by `just card header`: notes go below the end marker.
//! Vraska's Finisher {2}{B}
//! Creature — Gorgon Assassin, 3/2
//!
//! When this creature enters, destroy target creature or planeswalker an opponent controls that was
//! dealt damage this turn.
// End of the generated card header.
// Provisional (unread 7068a1a3f122, proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VraskasFinisher
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]),
                Filter::Whose(&Players::EachOpponent),
                Filter::DealtDamageThisTurn,
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
