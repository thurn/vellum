// Generated from the card store by `just card header`: notes go below the end marker.
//! Enthralling Victor {3}{R}
//! Creature — Human Warrior, 3/2
//!
//! When this creature enters, gain control of target creature an opponent controls with power 2 or
//! less until end of turn. Untap that creature. It gains haste until end of turn. (It can attack
//! and {T} this turn.)
// End of the generated card header.
// Provisional (unread 851c3e8dda74, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EnthrallingVictor
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
                power_at_most(2),
            ]),
        ))
        .effect(&sequence(&[
            modify(target(), &[Modification::Control], Duration::EndOfTurn),
            Effect::Untap(target()),
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
