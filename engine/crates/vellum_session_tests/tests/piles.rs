//! Cards separated into a face-down pile and a face-up pile, and the choice of one: what each
//! prompt shows, and what its clicks answer. The player who chooses is never told a card of the
//! face-down pile ([CR 700.3a]): "Each of the affected objects must be put into exactly one of
//! those piles, unless the effect specifies otherwise."
//!
//! [CR 700.3a]: https://yawgatog.com/resources/magic-rules/#R7003a

use crate::play;

use play::Play;
use vellum_cards::names::{
    CURATOR_OF_DESTINIES, FOREST, GRIZZLY_BEARS, HILL_GIANT, HOSTILE_NEGOTIATIONS,
    INTRUDE_ON_THE_MIND, ISLAND, LIGHTNING_BOLT, MOUNTAIN, PLAINS, SWAMP, WHIMS_OF_THE_FATES,
};
use vellum_engine::card::Purpose;
use vellum_engine::{Choice, Decision, Layout, Observation, Opt, TurnStep};
use vellum_scenario::{P0, P1, Scenario};
use vellum_search::{Agent, AgentDecision};
use vellum_session::prompt::{ButtonId, ShapeBody};
use vellum_session::protocol::{Candidate, Kind, ObjectId, Side, ZoneName};

const YOURS: Scenario = Scenario::new("curator")
    .battlefield(P0, &[ISLAND; 6])
    .hand(P0, &[CURATOR_OF_DESTINIES])
    .library(
        P0,
        &[GRIZZLY_BEARS, LIGHTNING_BOLT, PLAINS, PLAINS, SWAMP, FOREST],
    )
    .library(P1, &[ISLAND; 4]);

/// Casts the Curator and passes to the prompt that separates the cards.
fn to_the_piles(play: &mut Play) {
    play.choose(|c| matches!(c, Candidate::Cast { .. }));
    while play.decision().kind == Kind::Priority {
        play.choose(|c| *c == Candidate::Pass);
    }
    assert!(play.decision().prompt.is(Purpose::Separate));
}

fn in_library(play: &Play, name: &str) -> Vec<ObjectId> {
    play.named(name, ZoneName::Library, Side::YOU)
}

/// The cards of a pile, in the order in which it shows them.
fn in_order(slots: &[ObjectId]) -> String {
    let cards: Vec<String> = slots.iter().map(|slot| format!("#{slot}")).collect();
    cards.join(" ")
}

/// All five cards open face up. A click puts a card into the face-down pile or back, and Done
/// picks the face-down pile's cards, here with one of two Plains among them.
#[test]
fn cards_are_separated_by_clicks() {
    let mut play = Play::scenario(&YOURS);
    to_the_piles(&mut play);
    let library = play.view.players.you().library.clone();
    let mut top: Vec<ObjectId> = library.iter().rev().take(5).copied().collect();
    let mut sorted = top.clone();
    sorted.sort_unstable();
    assert_eq!(
        play.prompt(),
        format!(
            "split separate: Divide Cards Into Piles\n\
             pile none \"\" face down:\n\
             pile none \"\": {}\n\
             eligible {}\n\
             confirm[Done]*\n",
            in_order(&top),
            in_order(&sorted),
        )
    );
    let bolt = in_library(&play, LIGHTNING_BOLT)[0];
    let plains = in_library(&play, PLAINS)[1];
    play.on(bolt);
    play.on(top[0]);
    play.on(plains);
    play.on(top[0]);
    let ShapeBody::Split { piles } = &play.decision().prompt.body else {
        panic!("two piles:\n{}", play.prompt());
    };
    assert_eq!(piles[0].cards, [bolt, plains]);
    let first = top.remove(0);
    top.push(first);
    top.retain(|slot| ![bolt, plains].contains(slot));
    assert_eq!(piles[1].cards, top);
    assert_eq!(play.press(ButtonId::Confirm), None, "Done answers");
    // The opponent takes its first answer, the face-down pile.
    let hand = [LIGHTNING_BOLT, PLAINS].map(|name| play.named(name, ZoneName::Hand, Side::YOU));
    assert!(hand.iter().all(|cards| cards.len() == 1), "{hand:?}");
}

/// One card is put into the face-down pile without the prompt (the player's "Choose for me"). The
/// cards still to separate are all listed, wherever it lay among them, and it is not.
#[test]
fn separating_goes_on_after_one_pick_was_made_for_the_player() {
    let mut play = Play::scenario(&YOURS);
    to_the_piles(&mut play);
    let plains = in_library(&play, PLAINS);
    let offered = (play.decision().candidates.iter())
        .find_map(|c| match c.option {
            Candidate::Object { slot } if plains.contains(&slot) => Some(slot),
            _ => None,
        })
        .expect("a Plains is offered");
    play.choose(|c| *c == Candidate::Object { slot: offered });
    assert!(play.decision().prompt.is(Purpose::Separate));
    let ShapeBody::Split { piles } = &play.decision().prompt.body else {
        panic!("two piles:\n{}", play.prompt());
    };
    assert_eq!(piles[1].cards.len(), 4, "{}", play.prompt());
    assert!(!piles[1].cards.contains(&offered), "{}", play.prompt());
}

/// An opponent that casts its one spell and puts the first two cards it can into the first pile.
#[derive(Default)]
struct TwoFaceDown {
    down: usize,
}

impl<L: Layout> Agent<L> for TwoFaceDown {
    fn choose(&mut self, _: Observation<'_, L>, d: &Decision<L>, _: AgentDecision) -> Choice {
        let at = if d.prompt.purpose.separates() && self.down < 2 {
            self.down += 1;
            (d.candidates.options()).position(|o| matches!(o, Opt::Object(_)))
        } else {
            (d.candidates.options()).position(|o| matches!(o, Opt::Cast { .. }))
        };
        Choice::at(at.unwrap_or(0))
    }
}

/// The player who chooses sees the face-down pile as cards with no name beside the face-up pile,
/// each pile with its label, and a button for each. The face-up pile goes to the opponent's hand
/// when its button is pressed.
#[test]
fn the_chooser_sees_no_card_of_the_face_down_pile() {
    let theirs = Scenario::new("their curator")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P1, &[ISLAND; 6])
        .hand(P1, &[CURATOR_OF_DESTINIES])
        .library(P0, &[ISLAND; 4])
        .library(
            P1,
            &[
                GRIZZLY_BEARS,
                LIGHTNING_BOLT,
                PLAINS,
                HILL_GIANT,
                SWAMP,
                FOREST,
            ],
        );
    let mut play = Play::against(&theirs, Some(Box::new(TwoFaceDown::default())));
    while !play.decision().prompt.is(Purpose::ChoosePile) {
        play.choose(|c| *c == Candidate::Pass);
    }
    let ShapeBody::Mode { piles, .. } = play.decision().prompt.body.clone() else {
        panic!("a choice of piles:\n{}", play.prompt());
    };
    assert_eq!(
        play.prompt(),
        format!(
            "mode choose-pile: Select a pile\n\
             pile none \"Pile 1\" closed face down: {}\n\
             pile none \"Pile 2\" closed: {}\n\
             0[Choose]* 1[Choose]*\n",
            in_order(&piles[0].cards),
            in_order(&piles[1].cards),
        )
    );
    let named = |slots: &[ObjectId]| -> Vec<bool> {
        slots
            .iter()
            .map(|&slot| play.object(slot).name.is_some())
            .collect()
    };
    assert_eq!(named(&piles[0].cards), [false; 2], "face down");
    assert_eq!(named(&piles[1].cards), [true; 3], "face up");
    assert_eq!(play.press(ButtonId::Option { index: 1 }), None);
    let zone = |slot: ObjectId| play.object(slot).zone;
    assert!(
        piles[0]
            .cards
            .iter()
            .all(|&slot| zone(slot) == ZoneName::Graveyard)
    );
}

/// Two piles of revealed cards both lie face up, and the player who chooses sees every card.
#[test]
fn the_chooser_sees_both_piles_of_revealed_cards() {
    let theirs = Scenario::new("their intrusion")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P1, &[ISLAND; 5])
        .hand(P1, &[INTRUDE_ON_THE_MIND])
        .library(P0, &[ISLAND; 4])
        .library(
            P1,
            &[
                GRIZZLY_BEARS,
                LIGHTNING_BOLT,
                PLAINS,
                HILL_GIANT,
                SWAMP,
                FOREST,
            ],
        );
    let mut play = Play::against(&theirs, Some(Box::new(TwoFaceDown::default())));
    while !play.decision().prompt.is(Purpose::ChooseRevealedPile) {
        play.choose(|c| *c == Candidate::Pass);
    }
    let ShapeBody::Mode { piles, .. } = play.decision().prompt.body.clone() else {
        panic!("a choice of piles:\n{}", play.prompt());
    };
    assert_eq!([piles[0].cards.len(), piles[1].cards.len()], [2, 3]);
    for pile in &piles {
        assert!(!pile.face_down, "{}", play.prompt());
        assert!((pile.cards.iter()).all(|&slot| play.object(slot).name.is_some()));
    }
    assert_eq!(play.press(ButtonId::Option { index: 0 }), None);
    let zone = |slot: ObjectId| play.object(slot).zone;
    assert!((piles[1].cards.iter()).all(|&slot| zone(slot) == ZoneName::Graveyard));
}

/// Of two piles exiled face down, the player who looked sees the cards of both as they choose
/// which to turn face up.
#[test]
fn both_exiled_piles_show_their_cards_to_who_turns_one_up() {
    let mine = Scenario::new("negotiations")
        .battlefield(P0, &[SWAMP; 4])
        .hand(P0, &[HOSTILE_NEGOTIATIONS])
        .library(P0, &[PLAINS, PLAINS, PLAINS, FOREST, FOREST, FOREST])
        .library(P1, &[ISLAND; 4]);
    let mut play = Play::scenario(&mine);
    play.choose(|c| matches!(c, Candidate::Cast { .. }));
    while play.decision().kind == Kind::Priority {
        play.choose(|c| *c == Candidate::Pass);
    }
    assert!(play.decision().prompt.is(Purpose::ExiledPiles));
    let ShapeBody::Mode { piles, .. } = &play.decision().prompt.body else {
        panic!("a choice of piles:\n{}", play.prompt());
    };
    for pile in piles {
        assert_eq!(pile.cards.len(), 3, "{}", play.prompt());
        for &card in &pile.cards {
            assert!(play.object(card).name.is_some(), "{}", play.prompt());
        }
    }
}

/// Permanents separated into three piles are asked for in two prompts of two piles each. The
/// second lists as many lands as the first left, though those of the first pile are like them.
#[test]
fn the_second_of_three_piles_is_taken_from_what_the_first_left() {
    let mine = Scenario::new("whims")
        .battlefield(P0, &[MOUNTAIN; 6])
        .hand(P0, &[WHIMS_OF_THE_FATES])
        .library(P0, &[ISLAND; 4])
        .library(P1, &[ISLAND; 4]);
    let mut play = Play::scenario(&mine);
    play.choose(|c| matches!(c, Candidate::Cast { .. }));
    while play.decision().kind == Kind::Priority {
        play.choose(|c| *c == Candidate::Pass);
    }
    let listed = |play: &Play| -> Vec<ObjectId> {
        assert!(play.decision().prompt.is(Purpose::SeparateRevealed));
        let ShapeBody::Split { piles } = &play.decision().prompt.body else {
            panic!("two piles:\n{}", play.prompt());
        };
        assert!(piles[1].cards.is_empty(), "{}", play.prompt());
        piles[0].cards.clone()
    };
    let lands = listed(&play);
    assert_eq!(lands.len(), 6, "{}", play.prompt());
    // All six start in pile one. Move four out to leave two in it.
    for index in [0, 2, 3, 5] {
        play.on(lands[index]);
    }
    assert_eq!(play.press(ButtonId::Confirm), None);
    let left = listed(&play);
    assert_eq!(left.len(), 4, "{}", play.prompt());
    play.on(left[0]);
    play.on(left[3]);
    assert_eq!(play.press(ButtonId::Confirm), None);
    // Each pile has two lands, so two are sacrificed whichever chance chose.
    let gone = play.named(MOUNTAIN, ZoneName::Graveyard, Side::YOU);
    assert_eq!(gone.len(), 2);
}

/// The waiting seat gets the same public piles as the chooser, but no decision.
#[test]
fn permanent_piles_show_the_consequence_and_the_source_of_a_restriction() {
    use vellum_cards::names::{FIGHT_OR_FLIGHT, LILIANA_OF_THE_VEIL, STAND_OR_FALL};
    use vellum_engine::DecisionKind;

    for (card, title, instruction, combat) in [
        (
            LILIANA_OF_THE_VEIL,
            "The target sacrifices the second pile",
            "Choose a pile to sacrifice.",
            None,
        ),
        (
            FIGHT_OR_FLIGHT,
            "Only creatures in the pile their controller chose attack",
            "Choose which creatures can attack this turn.",
            Some(DecisionKind::Attacker),
        ),
        (
            STAND_OR_FALL,
            "Only creatures in the pile their controller chose block",
            "Choose which creatures can block this turn.",
            Some(DecisionKind::Blocker),
        ),
    ] {
        check_permanent_piles(card, title, instruction, combat);
    }
}

fn check_permanent_piles(
    card: &str,
    title: &str,
    instruction: &str,
    combat: Option<vellum_engine::DecisionKind>,
) {
    use crate::common::english;
    use vellum_engine::{DecisionKind, Scratch, observe_with_resolving};
    use vellum_session::protocol::{DesignationView, Moment, RefusalView, player_view};
    use vellum_session::{DecisionId, SessionId, Status, StopsSetting};

    let board = (vellum_cards::scenarios().iter())
        .filter(|(name, _)| *name == card)
        .flat_map(|(_, scenarios)| scenarios.iter())
        .find(|s| s.name == title)
        .expect("a scenario with two piles");
    let mut saw_piles = false;
    let mut saw_combat = false;
    vellum_scenario::visit(&vellum_cards::CARDS, board, |t, s, d| {
        let choosing = d.prompt.purpose == Purpose::ChooseRevealedPile;
        if !choosing && Some(d.kind) != combat {
            return;
        }
        for seat in [P0, P1] {
            let mut scratch = Scratch::new();
            let (obs, entry) = observe_with_resolving(s, t, &mut scratch, seat);
            let resolving = entry.as_ref().map(|(_, entry)| entry);
            let moment = if seat == d.decider {
                Moment::Deciding(
                    DecisionId {
                        session: SessionId(1),
                        seq: 1,
                    },
                    d,
                    resolving,
                )
            } else {
                Moment::WaitingForHuman {
                    resolving,
                    decision: Some(d),
                }
            };
            let view = player_view(t, obs, moment, StopsSetting::SMART, &[]);
            let marked = |first| {
                view.objects
                    .iter()
                    .filter(|o| {
                        o.designations
                            .contains(&DesignationView::PileChoice { first })
                    })
                    .map(|o| o.slot)
                    .collect::<Vec<_>>()
            };
            let marks = [marked(true), marked(false)];
            if choosing {
                assert_eq!([marks[0].len(), marks[1].len()], [1, 1], "{card}");
            } else {
                assert!(marks.iter().all(Vec::is_empty));
            }
            let Status::Deciding { decision } = &view.status else {
                assert_ne!(seat, d.decider);
                continue;
            };
            assert_eq!(seat, d.decider);
            if choosing {
                saw_piles = true;
                assert_eq!(english(&decision.prompt.subtitle), instruction);
                let ShapeBody::Mode { piles, .. } = &decision.prompt.body else {
                    panic!("no piles")
                };
                assert_eq!(piles[0].cards, marks[0]);
                assert_eq!(piles[1].cards, marks[1]);
            } else {
                saw_combat = true;
                let source = view
                    .objects
                    .iter()
                    .find(|o| o.name.as_deref() == Some(card))
                    .unwrap()
                    .slot;
                let by = Some(source);
                let reason = if d.kind == DecisionKind::Attacker {
                    RefusalView::CantAttack { by }
                } else {
                    RefusalView::CantBlock { by }
                };
                assert!(
                    decision.refused.iter().any(|r| r.reason == reason),
                    "{card}: {:?}",
                    decision.refused
                );
            }
        }
    })
    .unwrap();
    assert!(saw_piles, "{card}");
    assert_eq!(saw_combat, combat.is_some(), "{card}");
}

/// Bend or Break's piles are public (see CR 700.3a): both seats see the first player's piles while
/// the second separates, and every pile while one is chosen. The first player's first pile is
/// empty.
#[test]
fn earlier_piles_stay_marked_for_every_seat() {
    use vellum_cards::names::BEND_OR_BREAK;
    use vellum_engine::{Scratch, observe_with_resolving};
    use vellum_scenario::prelude::{ME, Pick, Resolve, THEM};
    use vellum_session::protocol::{DesignationView, Moment, player_view};
    use vellum_session::{DecisionId, SessionId, Status, StopsSetting};

    const BOARD: Scenario = Scenario::new("two players' piles")
        .battlefield(P0, &[MOUNTAIN; 4])
        .battlefield(P1, &[ISLAND, FOREST])
        .hand(P0, &[BEND_OR_BREAK, MOUNTAIN])
        .actions(&[
            ME.casts(BEND_OR_BREAK),
            Resolve,
            ME.done_picking(),
            THEM.picks_up_to(ISLAND),
            THEM.done_picking(),
            THEM.answers(vellum_engine::DecisionKind::Mode, Pick::Number { n: 0 }),
            ME.answers(vellum_engine::DecisionKind::Mode, Pick::Number { n: 1 }),
        ]);
    // Marked in the first and second pile: at each later pick, then at each choice.
    let mut seen = Vec::new();
    vellum_scenario::visit(&vellum_cards::CARDS, &BOARD, |t, s, d| {
        let choosing = d.prompt.purpose == Purpose::ChooseRevealedPile;
        let later = d.prompt.purpose == Purpose::SeparateRevealed && d.decider == P1;
        if !choosing && !later {
            return;
        }
        for seat in [P0, P1] {
            let mut scratch = Scratch::new();
            let (obs, entry) = observe_with_resolving(s, t, &mut scratch, seat);
            let resolving = entry.as_ref().map(|(_, entry)| entry);
            let moment = if seat == d.decider {
                let id = DecisionId {
                    session: SessionId(1),
                    seq: 1,
                };
                Moment::Deciding(id, d, resolving)
            } else {
                Moment::WaitingForHuman {
                    resolving,
                    decision: Some(d),
                }
            };
            let view = player_view(t, obs, moment, StopsSetting::SMART, &[]);
            let marked = [true, false].map(|first| {
                let mark = DesignationView::PileChoice { first };
                let marked = view.objects.iter();
                marked.filter(|o| o.designations.contains(&mark)).count()
            });
            seen.push((choosing, marked));
            let Status::Deciding { decision } = &view.status else {
                continue;
            };
            let about = decision.prompt.about.len();
            if let ShapeBody::Mode { piles, .. } = &decision.prompt.body {
                assert_eq!(about, piles[0].cards.len());
                assert_eq!(about + piles[1].cards.len(), if about == 0 { 4 } else { 2 });
            } else {
                assert!(about <= 1, "only the separator's own pile: {about}");
            }
        }
    })
    .unwrap();
    for (choosing, marked) in &seen {
        assert_eq!(*marked, if *choosing { [1, 5] } else { [0, 4] });
    }
    assert!(seen.iter().any(|(choosing, _)| *choosing));
    assert!(seen.iter().any(|(choosing, _)| !*choosing));
}
