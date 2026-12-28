// Generated from the card store by `just card header`: notes go below the end marker.
//! Blinding Beam {2}{W}
//! Instant
//!
//! Choose one —
//! • Tap two target creatures.
//! • Creatures don't untap during target player's next untap step.
//! Entwine {1} (Choose both if you pay the entwine cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlindingBeam
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &Effect::Tap(target()),
            &[TargetSpec::exactly(
                2,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            )],
        ),
        Mode::new(
            &Effect::Keyword(&KeywordEffect::NextTime(NextTime::KeepAllTapped(
                target_player(),
                Types::CREATURE,
            ))),
            &[TargetSpec::player()],
        ),
    ]))])
    .casting(&[CastingOption::Entwine {
        cost: mana("{1}"),
        parts: &[],
    }])
    .card();
