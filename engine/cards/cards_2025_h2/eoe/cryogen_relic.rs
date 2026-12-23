// Generated from the card store by `just card header`: notes go below the end marker.
//! Cryogen Relic {1}{U}
//! Artifact
//!
//! When this artifact enters or leaves the battlefield, draw a card.
//! {1}{U}, Sacrifice this artifact: Put a stun counter on up to one target tapped creature. (If a
//! permanent with a stun counter would become untapped, remove one from it instead.)
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Draw a card", said once for both triggers.
static DRAW: Effect = draw(you(), 1);

pub static CARD: CardDef = Printed::CryogenRelic
    .abilities(&[
        when_enters(&DRAW),
        when_leaves(&DRAW).in_paragraph_before(),
        Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
            ))
            .effect(&add_counters(target(), CounterKind::Stun, 1)),
    ])
    .card();
