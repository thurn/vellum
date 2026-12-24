// Generated from the card store by `just card header`: notes go below the end marker.
//! Refurbished Familiar {3}{B}
//! Artifact Creature — Zombie Rat, 2/1
//!
//! Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
//! Flying
//! When this creature enters, each opponent discards a card. For each opponent who can't, you draw
//! a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The number of opponents, each of whom is told to discard a card.
static OPPONENTS: Amount = Amount::PlayersWho(Players::EachOpponent, &Condition::All(&[]));

/// "For each opponent who can't": the opponents less the cards they discarded.
static COULD_NOT: Amount = Amount::Difference(&OPPONENTS, &Amount::ThatMany);

/// Every opponent chooses and discards at once, and only then do you draw.
static DISCARD_THEN_DRAW: Effect = sequence(&[
    discard(each_opponent(), 1),
    Effect::Draw {
        player: Players::You,
        count: COULD_NOT,
    },
]);

pub static CARD: CardDef = Printed::RefurbishedFamiliar
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::affinity(&AFFINITY_FOR_ARTIFACTS),
        when_enters(&DISCARD_THEN_DRAW),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FAMILIAR: &str = Card::RefurbishedFamiliar;
    const SWAMP: &str = Card::Swamp;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Of two opponents, the one with no card draws you a card")
                .seats(3)
                .hand(P0, &[FAMILIAR])
                .hand(P2, &[SWAMP])
                .battlefield(P0, &[SWAMP; 4])
                .library(P0, &[SWAMP, SWAMP, SWAMP])
                .actions(&[
                    ME.casts(FAMILIAR),
                    Resolve,
                    Resolve,
                    ME.has_cards(Zone::Hand, 1),
                    THEM.has_cards(Zone::Graveyard, 0),
                    Player(P2).has(Zone::Graveyard, SWAMP, 1),
                ]),
        ];
}
