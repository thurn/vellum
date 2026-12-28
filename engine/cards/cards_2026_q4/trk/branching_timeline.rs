// Generated from the card store by `just card header`: notes go below the end marker.
//! Branching Timeline {6}{G}{G}
//! Sorcery
//!
//! Strange new worlds — Reveal the top X cards of your library, where X is the number of
//! differently named lands you control. Put all permanent cards revealed this way onto the
//! battlefield tapped and the rest on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LAND_NAMES: Amount = Amount::Distinct(
    Quality::Name,
    &permanents(Filter::All(&[Filter::Types(Types::LAND), yours()])),
);

pub static CARD: CardDef = Printed::BranchingTimeline
    .abilities(&[Ability::spell().effect(&Effect::Dig {
        player: you(),
        library: None,
        look: LAND_NAMES,
        take: Taken::RevealAllMatching {
            filter: Filter::Types(Types::PERMANENT),
            to: PutTo::Battlefield { tapped: true },
        },
        top: 0,
        top_optional: false,
        rest: LibraryRest::Bottom(LibraryOrder::Random),
    })])
    .flavor_words(&[FlavorWord::new(0, "Strange new worlds")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SELF: &str = Card::BranchingTimeline;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "two land names put the permanent among two cards onto the battlefield tapped",
    )
    .hand(P0, &[SELF])
    .battlefield(
        P0,
        &[
            Card::Forest,
            Card::Forest,
            Card::Forest,
            Card::Forest,
            Card::Forest,
            Card::Forest,
            Card::Forest,
            Card::Island,
        ],
    )
    .library(P0, &[Prop::Vanilla, Prop::Sorcery, Card::Island])
    .actions(&[
        ME.casts(SELF),
        Resolve,
        ME.tapped(Prop::Vanilla, 1),
        ME.has(Zone::Library, Prop::Sorcery, 1),
    ])];
}
