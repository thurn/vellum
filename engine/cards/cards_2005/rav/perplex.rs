// Generated from the card store by `just card header`: notes go below the end marker.
//! Perplex {1}{U}{B}
//! Instant
//!
//! Counter target spell unless its controller discards their hand.
//! Transmute {1}{U}{B} ({1}{U}{B}, Discard this card: Search your library for a card with the same
//! mana value as this card, reveal it, put it into your hand, then shuffle. Transmute only as a
//! sorcery.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Perplex
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(TargetKind::Spell, Filter::Any))
            .effect(&Effect::Unless {
                effect: &counter(target()),
                player: controller_of(target()),
                cost: Cost::part(&CostPart::DiscardHand),
            }),
        Ability::transmute(mana("{1}{U}{B}")),
    ])
    .card();
