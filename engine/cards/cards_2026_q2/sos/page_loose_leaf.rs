// Generated from the card store by `just card header`: notes go below the end marker.
//! Page, Loose Leaf {2}
//! Legendary Artifact Creature — Construct, 0/2
//!
//! {T}: Add {C}.
//! Grandeur — Discard another card named Page, Loose Leaf: Reveal cards from the top of your
//! library until you reveal an instant or sorcery card. Put that card into your hand and the rest
//! on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TO_HAND: Revealed = Revealed::new(
    PutTo::Hand { reveal: false },
    LibraryRest::Bottom(LibraryOrder::Random),
);

pub static CARD: CardDef = Printed::PageLooseLeaf
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Named(
            "Page, Loose Leaf",
        ))]))
        .effect(&reveal_until_then(you(), instant_or_sorcery(), &TO_HAND)),
    ])
    .flavor_words(&[FlavorWord::new(1, "Grandeur")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PAGE: &str = Card::PageLooseLeaf;
    const SPELL: &str = Card::Unsummon;

    pub const SCENARIOS: &[Scenario] =
        &[Scenario::new("Page discards a namesake to find an instant")
            .interaction(&[SPELL])
            .battlefield(P0, &[PAGE])
            .hand(P0, &[PAGE])
            .library(P0, &[Card::Island, SPELL, Card::Island])
            .actions(&[
                ME.activates(PAGE, 1),
                ME.has(Zone::Graveyard, PAGE, 1),
                Resolve,
                ME.has(Zone::Hand, SPELL, 1),
                ME.has(Zone::Battlefield, PAGE, 1),
            ])];
}
