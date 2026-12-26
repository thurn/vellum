//! What a finished game for ante reports ([`State::settlement`]) of the cards that Darkpact,
//! Bronze Tablet, Tempest Efreet and Timmerian Fiends gave another owner.

use vellum_cards::{CARDS, names};
use vellum_engine::{Decision, GameTable, Layout, Outcome, Scratch, Seat, State, concede};
use vellum_scenario::prelude::{ME, P0, P1, Resolve, Scenario, THEM};
use vellum_scenario::{DecisionVisitor, visit_with_layout};

/// The settlement by card name, had `loser` conceded at the last decision seen, or had the game
/// been drawn there with no loser.
struct Settled {
    loser: Option<Seat>,
    cards: Vec<(&'static str, Seat, Seat)>,
}

impl DecisionVisitor for Settled {
    fn decision<L: Layout>(&mut self, t: &GameTable, s: &State<L>, _: &Decision<L>) {
        let mut s = s.clone();
        match self.loser {
            Some(loser) => concede(&mut s, t, &mut Scratch::new(), loser),
            None => s.end_game(Outcome::Draw),
        }
        self.cards = (s.settlement().iter())
            .map(|card| (t.def(card.card).name, card.from, card.to))
            .collect();
        self.cards.sort_unstable_by_key(|card| card.0);
    }
}

/// Who gained which card once `loser` concedes at the last action of `scenario`, or once the game
/// is drawn there with no loser.
fn settled(scenario: &Scenario, loser: Option<Seat>) -> Vec<(&'static str, Seat, Seat)> {
    let mut settled = Settled {
        loser,
        cards: Vec::new(),
    };
    if let Err(failure) = visit_with_layout(&CARDS, scenario, &mut settled) {
        panic!("{}: {failure}", scenario.name);
    }
    settled.cards
}

/// Neither card is in the ante, so each stays its new owner's whoever wins.
#[test]
fn both_cards_of_a_bronze_tablet_trade_are_settled() {
    let trade = Scenario::new("Bronze Tablet trades itself for a creature")
        .for_ante()
        .battlefield(
            P0,
            const {
                &[
                    names::BRONZE_TABLET,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                ]
            },
        )
        .battlefield(P1, &[names::GRIZZLY_BEARS])
        .actions(
            const {
                &[
                    ME.activates(names::BRONZE_TABLET, 2),
                    Resolve,
                    THEM.no(),
                    THEM.passes(),
                ]
            },
        );
    for loser in [Some(P0), Some(P1), None] {
        assert_eq!(
            settled(&trade, loser),
            [
                (names::BRONZE_TABLET, P0, P1),
                (names::GRIZZLY_BEARS, P1, P0)
            ],
            "{loser:?} lost"
        );
    }
}

/// The card taken from the ante is no longer a prize, and the library's top card is one.
#[test]
fn a_card_darkpact_took_from_the_ante_is_settled() {
    let pact = Scenario::new("Darkpact takes a creature from the ante")
        .battlefield(P0, &[names::SWAMP; 3])
        .hand(P0, &[names::DARKPACT])
        .library(P0, &[names::PLAINS])
        .ante(P1, &[names::GRIZZLY_BEARS])
        .actions(const { &[ME.casts(names::DARKPACT), Resolve, ME.passes()] });
    let taken = (names::GRIZZLY_BEARS, P1, P0);
    assert_eq!(settled(&pact, Some(P1)), [taken]);
    assert_eq!(settled(&pact, Some(P0)), [taken, (names::PLAINS, P0, P1)]);
}

/// The revealed card is in a hand and the Efreet in a graveyard, each its new owner's for good,
/// also when nobody wins.
#[test]
fn both_cards_of_a_tempest_efreet_trade_are_settled() {
    let trade = Scenario::new("Tempest Efreet trades itself for a card in a hand")
        .for_ante()
        .battlefield(P0, &[names::TEMPEST_EFREET])
        .hand(P1, &[names::GRIZZLY_BEARS])
        .actions(
            const {
                &[
                    ME.activates(names::TEMPEST_EFREET, 1),
                    Resolve,
                    THEM.no(),
                    THEM.passes(),
                ]
            },
        );
    for loser in [Some(P0), Some(P1), None] {
        assert_eq!(
            settled(&trade, loser),
            [
                (names::GRIZZLY_BEARS, P1, P0),
                (names::TEMPEST_EFREET, P0, P1)
            ],
            "{loser:?} lost"
        );
    }
}

/// The artifact and the Fiends each go to their new owner's graveyard, and stay theirs also when
/// nobody wins.
#[test]
fn both_cards_of_a_timmerian_fiends_trade_are_settled() {
    let trade = Scenario::new("Timmerian Fiends trade themselves for an artifact")
        .for_ante()
        .battlefield(
            P0,
            const {
                &[
                    names::TIMMERIAN_FIENDS,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                ]
            },
        )
        .battlefield(P1, &[names::BRONZE_TABLET])
        .actions(
            const {
                &[
                    ME.activates(names::TIMMERIAN_FIENDS, 1),
                    Resolve,
                    THEM.no(),
                    THEM.passes(),
                ]
            },
        );
    for loser in [Some(P0), Some(P1), None] {
        assert_eq!(
            settled(&trade, loser),
            [
                (names::BRONZE_TABLET, P1, P0),
                (names::TIMMERIAN_FIENDS, P0, P1)
            ],
            "{loser:?} lost"
        );
    }
}
