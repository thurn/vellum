// Generated from the card store by `just card header`: notes go below the end marker.
//! Saiba Trespassers {4}{U}
//! Artifact Creature — Moonfolk Rogue, 3/5
//!
//! Channel — {3}{U}, Discard this card: Tap up to two target creatures you don't control. Those
//! creatures don't untap during their controller's next untap step.
// End of the generated card header.
// Provisional (unread cfde6407bd05, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SaibaTrespassers
    .abilities(&[Ability::channel(mana("{3}{U}"))
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Whose(&Players::You)),
            ]),
        ))
        .effect(&sequence(&[
            Effect::Tap(target()),
            skip_next_untap(target()),
        ]))])
    .card();
