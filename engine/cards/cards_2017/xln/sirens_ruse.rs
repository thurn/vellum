// Generated from the card store by `just card header`: notes go below the end marker.
//! Siren's Ruse {1}{U}
//! Instant
//!
//! Exile target creature you control, then return that card to the battlefield under its owner's
//! control. If a Pirate was exiled this way, draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SirensRuse
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            creature_you_control(),
        ))
        .effect(&sequence(&[
            exile(target()),
            put_onto_battlefield(&onto_battlefield(those())),
            if_then(
                Condition::ExiledMatching(Filter::Subtype(Subtype::Pirate)),
                &draw(you(), 1),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RUSE: &str = Card::SirensRuse;
    const VRASKA: &str = Card::VraskaRelicSeeker;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "a Pirate token exiled by Siren's Ruse never returns, and its exile still draws a card",
    )
    .interaction(&[VRASKA])
    .battlefield(P0, &[VRASKA, Card::Island, Card::Island])
    .hand(P0, &[RUSE])
    .actions(&[
        ME.activates(VRASKA, 0),
        Resolve,
        ME.controls("Pirate Token", 1),
        ME.casts(RUSE),
        Resolve,
        ME.controls("Pirate Token", 0),
        ME.has_cards(Zone::Hand, 1),
    ])];
}
