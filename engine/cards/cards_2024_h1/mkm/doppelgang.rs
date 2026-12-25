// Generated from the card store by `just card header`: notes go below the end marker.
//! Doppelgang {X}{X}{X}{G}{U}
//! Sorcery
//!
//! For each of X target permanents, create X tokens that are copies of that permanent.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Doppelgang
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly_x(TargetKind::Permanent, Filter::Any))
        .effect(&Effect::CreateCopies {
            player: you(),
            of: target(),
            count: Amount::X,
            except: None,
            arrival: &Arrival::NONE,
        })])
    .card();
