// Generated from the card store by `just card header`: notes go below the end marker.
//! Deicide {1}{W}
//! Instant
//!
//! Exile target enchantment. If the exiled card is a God card, search its controller's graveyard,
//! hand, and library for any number of cards with the same name as that card and exile them. Then
//! that player shuffles.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The card in exile, which an instruction after the exile names.
const EXILED: Objects = those();

pub static CARD: CardDef = Printed::Deicide
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Types(Types::ENCHANTMENT)))
        .effect(&sequence(&[
            exile(target()),
            if_then(
                Condition::CardIs(EXILED, Filter::Subtype(Subtype::God)),
                &search_zones(
                    you(),
                    &Players::ControllerOf(EXILED),
                    &[Zone::Graveyard, Zone::Hand, Zone::Library],
                    Filter::SameNameAs(&EXILED),
                    Found::Exile,
                ),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DEICIDE: &str = Card::Deicide;
    const GOD: &str = Card::ThassaGodOfTheSea;
    const ANTHEM: &str = Card::GloriousAnthem;
    const CONFISCATE: &str = Card::Confiscate;

    pub const SCENARIOS: &[Scenario] = &[
        // The God is no creature below devotion, but the card in exile is a God card.
        Scenario::new("Deicide exiles the other copies of a God card")
            .interaction(&[GOD])
            .hand(P0, &[DEICIDE])
            .battlefield(P0, &[Card::Plains, Card::Plains])
            .battlefield(P1, &[GOD])
            .graveyard(P1, &[GOD])
            .hand(P1, &[GOD])
            .library(P1, &[GOD, Card::Island])
            .actions(&[
                ME.casts(DEICIDE),
                Resolve,
                ME.picks_up_to(GOD),
                ME.picks_up_to(GOD),
                ME.picks_up_to(GOD),
                THEM.has(Zone::Exile, GOD, 4),
                THEM.has(Zone::Library, GOD, 0),
            ]),
        Scenario::new("Deicide searches nothing for a card that is no God")
            .interaction(&[ANTHEM])
            .hand(P0, &[DEICIDE])
            .battlefield(P0, &[Card::Plains, Card::Plains])
            .battlefield(P1, &[ANTHEM])
            .graveyard(P1, &[ANTHEM])
            .hand(P1, &[ANTHEM])
            .actions(&[
                ME.casts(DEICIDE),
                Resolve,
                THEM.has(Zone::Exile, ANTHEM, 1),
                THEM.has(Zone::Graveyard, ANTHEM, 1),
                THEM.has(Zone::Hand, ANTHEM, 1),
            ]),
        // A token is no card, so there is no God card in exile.
        Scenario::new("Deicide searches nothing for a token copy of a God")
            .interaction(&[GOD])
            .hand(P0, &[DEICIDE])
            .battlefield(P0, &[Card::Plains, Card::Plains])
            .permanents(P1, &[Permanent::token(GOD)])
            .graveyard(P1, &[GOD])
            .hand(P1, &[GOD])
            .actions(&[
                ME.casts(DEICIDE),
                Resolve,
                THEM.has(Zone::Graveyard, GOD, 1),
                THEM.has(Zone::Hand, GOD, 1),
            ]),
        // P0 controls P1's God, so P0's zones are searched, and neither P1's nor P2's.
        Scenario::new("Deicide searches the controller of a stolen God, not its owner")
            .interaction(&[GOD, CONFISCATE])
            .seats(3)
            .hand(P0, &[CONFISCATE, DEICIDE, GOD])
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .battlefield(P1, &[GOD])
            .graveyard(P1, &[GOD])
            .hand(P2, &[GOD])
            .actions(&[
                ME.casts(CONFISCATE),
                ME.targets(GOD),
                Resolve,
                ME.casts(DEICIDE),
                ME.targets(GOD),
                Resolve,
                ME.picks_up_to(GOD),
                ME.has(Zone::Hand, GOD, 0),
                THEM.has(Zone::Graveyard, GOD, 1),
                THEM.has(Zone::Exile, GOD, 1),
            ]),
    ];
}
