// Generated from the card store by `just card header`: notes go below the end marker.
//! Blightcaster {3}{B}
//! Creature — Human Wizard, 2/3
//!
//! Whenever you cast an enchantment spell, you may have target creature get -2/-2 until end of
//! turn.
// End of the generated card header.
// Provisional (unread 59438bf4e5e8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Blightcaster
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Types(Types::ENCHANTMENT),
    ))
    .target(&TargetSpec::creature())
    .effect(&may(
        you(),
        &modify(
            target(),
            &[Modification::ModifyPt(-2, -2)],
            Duration::EndOfTurn,
        ),
    ))])
    .card();
