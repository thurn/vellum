// Generated from the card store by `just card header`: notes go below the end marker.
//! An Unearthly Child {1}{U}{U}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I, II, III — Reveal cards from the top of your library until you reveal a Doctor card, a card
//! with doctor's companion, or a Vehicle card. Put that card into your hand and the rest on the
//! bottom of your library in a random order.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Put that card into your hand and the rest on the bottom of your library in a random order."
static TO_HAND: Revealed = Revealed::new(
    PutTo::Hand { reveal: false },
    LibraryRest::Bottom(LibraryOrder::Random),
);

pub static CARD: CardDef = Printed::AnUnearthlyChild
    .abilities(&[Ability::chapters::<1, 3>().effect(&reveal_until_then(
        you(),
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Doctor),
            with_commander_keyword(&CommanderKeyword::DoctorsCompanion),
            Filter::Subtype(Subtype::Vehicle),
        ]),
        &TO_HAND,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CHILD: &str = Card::AnUnearthlyChild;
    const ISLANDS: [&str; 3] = [Card::Island; 3];
    /// A legendary creature with partner, which is no doctor's companion.
    const PARTNER: &str = Card::AkiriLineSlinger;

    /// P0 casts the Saga with these cards on top of their library, and its first chapter resolves.
    const FIRST_CHAPTER: Scenario = Scenario::new("first chapter")
        .battlefield(P0, &ISLANDS)
        .hand(P0, &[CHILD]);

    pub const SCENARIOS: &[Scenario] = &[
        FIRST_CHAPTER
            .titled("An Unearthly Child passes a card with partner for one with doctor's companion")
            .interaction(&[PARTNER, Card::BarbaraWright])
            .library(P0, &[PARTNER, Card::BarbaraWright, Card::Forest])
            .actions(&[
                ME.casts(CHILD),
                Resolve,
                stack(1),
                Resolve,
                ME.has(Zone::Hand, Card::BarbaraWright, 1),
                ME.has_cards(Zone::Hand, 1),
                ME.library_top(&[Card::Forest]),
            ]),
        FIRST_CHAPTER
            .titled("An Unearthly Child finds a Vehicle before the Doctor below it")
            .interaction(&[Card::SmugglersCopter, Card::NightNurseHealerOfHeroes])
            .library(
                P0,
                &[
                    Card::Forest,
                    Card::SmugglersCopter,
                    Card::NightNurseHealerOfHeroes,
                ],
            )
            .actions(&[
                ME.casts(CHILD),
                Resolve,
                Resolve,
                ME.has(Zone::Hand, Card::SmugglersCopter, 1),
                ME.has_cards(Zone::Hand, 1),
                ME.library_top(&[Card::NightNurseHealerOfHeroes, Card::Forest]),
            ]),
        // A card with changeling is every creature type in a library too, so it is a Doctor card.
        FIRST_CHAPTER
            .titled("An Unearthly Child finds a card with changeling, which is a Doctor")
            .interaction(&[Card::ChangelingOutcast])
            .library(P0, &[Card::Forest, Card::ChangelingOutcast, Card::Island])
            .actions(&[
                ME.casts(CHILD),
                Resolve,
                Resolve,
                ME.has(Zone::Hand, Card::ChangelingOutcast, 1),
                ME.library_top(&[Card::Island, Card::Forest]),
            ]),
        FIRST_CHAPTER
            .titled("An Unearthly Child with nothing to find leaves the library as it was")
            .library(P0, &[Card::Forest, Card::Forest])
            .actions(&[
                ME.casts(CHILD),
                Resolve,
                Resolve,
                ME.has_cards(Zone::Hand, 0),
                ME.has_cards(Zone::Library, 2),
            ]),
    ];
}
