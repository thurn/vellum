// Generated from the card store by `just card header`: notes go below the end marker.
//! Cream of the Crop {1}{G}
//! Enchantment
//!
//! Whenever a creature you control enters, you may look at the top X cards of your library, where X
//! is that creature's power. If you do, put one of those cards on top of your library and the rest
//! on the bottom of your library in any order.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CreamOfTheCrop
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Enters,
                vellum_card::Subject::A(creature_you_control()),
            )
        },
    )
    .effect(&may(
        you(),
        &Effect::Dig {
            player: you(),
            library: None,
            look: Amount::Power(Objects::TriggeredOn),
            take: Taken::None,
            top: 1,
            top_optional: false,
            rest: LibraryRest::Bottom(LibraryOrder::Any),
        },
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BEARS: &str = Prop::GreenCreature;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Cream of the Crop reads the last known power of a creature that has died",
    )
    .interaction(&[Card::Shock])
    .battlefield(
        P0,
        &[
            Card::CreamOfTheCrop,
            Card::Forest,
            Card::Forest,
            Card::Mountain,
        ],
    )
    .hand(P0, &[BEARS, Card::Shock])
    .library(P0, &[Card::Island, Card::Forest, Card::Mountain])
    .actions(&[
        ME.casts(BEARS),
        Resolve,
        ME.casts(Card::Shock),
        ME.targets(BEARS),
        Resolve,
        ME.has(Zone::Graveyard, BEARS, 1),
        Resolve,
        ME.yes(),
        ME.picks(Card::Forest),
        ME.library_top(&[Card::Forest, Card::Mountain, Card::Island]),
    ])];
}
