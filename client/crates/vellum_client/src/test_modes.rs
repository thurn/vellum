//! Mode registrations for tests that start solo games and hosted rooms without the app.

use crate::session::ModeFactory;
use vellum_protocol::{COMMANDER_FORMAT, DANDAN_MODE};

pub(crate) fn installed_modes() -> ModeFactory {
    use crate::session::Selection;
    use vellum_cards::decks;
    use vellum_module::{
        AssignedDeck, Assignment, BuiltList, Deck, DeckList, DeckRole, Format, Mode, Modes,
    };

    const SHARED: Mode = Mode::new(
        DANDAN_MODE,
        vellum_module::Msg::screen_dandan,
        Format::shared_deck(),
        &[Deck {
            key: "forgetful-fish",
            title: "Fish",
            lists: &[DeckList {
                role: DeckRole::SharedLibrary,
                cards: decks::FORGETFUL_FISH,
            }],
        }],
    );
    const POD: Mode = Mode {
        assign: Some(|input, _| {
            let host = input.seats[0].deck.unwrap();
            let mut others = input
                .decks
                .iter()
                .map(|deck| deck.key)
                .cycle()
                .skip_while(|&key| key != host)
                .skip(1);
            Ok(input
                .seats
                .iter()
                .map(|choice| {
                    let key = choice.deck.unwrap_or_else(|| others.next().unwrap());
                    let deck = decks::named(key).unwrap();
                    Assignment {
                        seat: choice.seat,
                        deck: AssignedDeck::Built(vec![
                            BuiltList {
                                role: DeckRole::Commander,
                                cards: vec![(1, deck.commanders[0].to_owned())],
                            },
                            BuiltList {
                                role: DeckRole::Library,
                                cards: decks::owned(deck.list),
                            },
                        ]),
                    }
                })
                .collect())
        }),
        ..Mode::new(
            COMMANDER_FORMAT,
            vellum_module::Msg::screen_commander,
            Format::commander(),
            &[
                Deck {
                    key: "commander-adeline",
                    title: "Adeline",
                    lists: &[],
                },
                Deck {
                    key: "commander-urza",
                    title: "Urza",
                    lists: &[],
                },
                Deck {
                    key: "commander-reki",
                    title: "Reki",
                    lists: &[],
                },
                Deck {
                    key: "commander-griselbrand",
                    title: "Griselbrand",
                    lists: &[],
                },
            ],
        )
    };
    ModeFactory::new(
        |id| Selection::find(id, &Modes::new(&[SHARED, POD]).unwrap(), &[]),
        &[(DANDAN_MODE, "shared-v1"), (COMMANDER_FORMAT, "pod-v1")],
    )
}
