// Generated from the card store by `just card header`: notes go below the end marker.
//! Bison Whistle {1}{G}
//! Artifact
//!
//! {1}, {T}: Look at the top card of your library. If it's a Bison card, you may put it onto the
//! battlefield. If it's a creature card, you may reveal it and put it into your hand. Otherwise,
//! you may put it into your graveyard.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BisonWhistle
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&Effect::Choice(
            ChoiceEffect::LookThenOffer {
                first: Filter::Subtype(Subtype::Bison),
                second: creature(),
            },
        )),
    ])
    .card();
