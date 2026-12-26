// Generated from the card store by `just card header`: notes go below the end marker.
//! Tilonalli's Skinshifter {2}{R}
//! Creature — Human Shaman, 0/1
//!
//! Haste
//! Whenever this creature attacks, it becomes a copy of another target nonlegendary attacking
//! creature until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TilonallisSkinshifter
    .keywords(Keywords::HASTE)
    .abilities(&[whenever_attacks(&Effect::BecomeCopy {
        objects: this(),
        of: target(),
        except: None,
        duration: Duration::EndOfTurn,
    })
    .target(
        &TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                creature(),
                Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY)),
                Filter::Attacking,
            ]),
        )
        .other(),
    )])
    .card();
