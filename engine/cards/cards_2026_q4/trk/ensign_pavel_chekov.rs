// Generated from the card store by `just card header`: notes go below the end marker.
//! Ensign Pavel Chekov {3}{U}
//! Legendary Creature — Human Pilot, 1/5
//!
//! Strange new worlds — When Ensign Chekov enters, each opponent exiles the top X cards of their
//! library, where X is the number of differently named lands you control. For each opponent, choose
//! a land card that player owns exiled this way. You may play the chosen cards for as long as they
//! remain exiled.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LAND_NAMES: Amount =
    Amount::Distinct(Quality::Name, &permanents(Filter::All(&[land(), yours()])));

pub static CARD: CardDef = Printed::EnsignPavelChekov
    .abilities(&[when_enters(&sequence(&[
        exile(top_of_library_amount(&Players::EachOpponent, &LAND_NAMES)),
        Effect::Choice(ChoiceEffect::ChooseOwnedFrom {
            from: Objects::ExiledThisWay,
            owners: Players::EachOpponent,
            filter: land(),
        }),
        permit_cast(
            you(),
            those(),
            Duration::Indefinite,
            CastTerms::PLAIN.played(),
        ),
    ]))])
    .flavor_words(&[FlavorWord::new(0, "Strange new worlds")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CHEKOV: &str = Card::EnsignPavelChekov;
    const BOARD: Scenario = Scenario::new("Chekov")
        .battlefield(
            P0,
            &[Card::Island, Card::Island, Card::Island, Card::Forest],
        )
        .hand(P0, &[CHEKOV]);
    pub const SCENARIOS: &[Scenario] = &[
        BOARD
            .titled("You play the chosen land and not the other one")
            .library(P1, &[Card::Swamp, Card::Mountain, Card::Plains])
            .actions(&[
                ME.casts(CHEKOV),
                Resolve,
                Resolve,
                ME.picks(Card::Mountain),
                THEM.has(Zone::Exile, Card::Swamp, 1),
                THEM.has_cards(Zone::Exile, 2),
                // To pass, or to play the Mountain.
                ME.deciding(DecisionKind::Priority, 2),
                ME.plays(Card::Mountain),
                ME.controls(Card::Mountain, 1),
                THEM.has_cards(Zone::Exile, 1),
            ]),
        BOARD
            .titled("You choose a land of each opponent who exiled one")
            .seats(4)
            .library(P1, &[Card::Swamp, Card::Mountain, Card::Plains])
            .library(P2, &[Prop::Vanilla, Prop::Removal, Card::Plains])
            .library(P3, &[Prop::Vanilla, Card::Plains, Card::Island])
            .actions(&[
                ME.casts(CHEKOV),
                Resolve,
                Resolve,
                ME.picks(Card::Swamp),
                Player(P2).has_cards(Zone::Exile, 2),
                Player(P3).has_cards(Zone::Exile, 2),
                // To pass, or to play the Swamp or the Plains.
                ME.deciding(DecisionKind::Priority, 3),
                ME.plays(Card::Plains),
                Player(P2).has_cards(Zone::Exile, 2),
                Player(P3).has_cards(Zone::Exile, 1),
            ]),
    ];
}
