// Generated from the card store by `just card header`: notes go below the end marker.
//! Whetwheel {4}
//! Artifact
//!
//! {X}{X}, {T}: Target player mills X cards.
//! Morph {3} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time
//! for its morph cost.)
// End of the generated card header.
// Provisional (unread aa003634013a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Whetwheel
    .abilities(&[
        Ability::activated(Cost::of(mana("{X}{X}"), &[CostPart::TAP]))
            .target(&TargetSpec::player())
            .effect(&Effect::Mill {
                player: target_player(),
                count: Amount::X,
            }),
    ])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{3}")))])
    .card();
