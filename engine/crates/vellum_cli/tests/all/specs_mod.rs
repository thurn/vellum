use describe::reach;
use start::{at_checkpoint, start_review};
use vellum_scenario::{Action, Scenario};

use crate::common::TEST;
use vellum_cli::specs::*;
use vellum_session::Status;

#[test]
fn a_marked_land_spec_keeps_the_hand_twin_and_shows_marks_to_each_seat() {
    use vellum_card_names::names::CRYPTIC_SPIRES;
    use vellum_session::protocol::{Side, ZoneName};

    let spec = spec(&TEST, CRYPTIC_SPIRES).unwrap();
    let moment = spec
        .moments()
        .iter()
        .find(|m| m.name == "it-enters-tapped-and-makes-a-circled-color-a-turn-later")
        .expect("the marked land's play and payment moment");
    for seat in View::ALL {
        let (_, views) = trace(&TEST, moment, seat).unwrap();
        let side = if seat == View::Yours {
            Side::YOU
        } else {
            Side::OPPONENT
        };
        let mut opening_hand =
            (views[0].objects.iter()).filter(|o| o.zone == ZoneName::Hand && o.owner == side);
        if seat == View::Yours {
            let marks: Vec<_> = opening_hand
                .filter(|o| o.name.as_deref() == Some(CRYPTIC_SPIRES))
                .map(|o| o.chosen.as_deref())
                .collect();
            assert_eq!(marks, [Some("White and Blue"); 2]);
        } else {
            assert!(opening_hand.all(|o| o.name.is_none() && o.chosen.is_none()));
        }
        assert!(views.iter().any(|view| view.objects.iter().any(|o| {
            o.zone == ZoneName::Battlefield
                && o.name.as_deref() == Some(CRYPTIC_SPIRES)
                && o.chosen.as_deref() == Some("White and Blue")
                && o.tapped
        })));
    }
}

#[test]
fn cipher_keeps_the_hosts_offer_and_the_encoded_card_for_both_seats() {
    use vellum_card_names::names::HIDDEN_STRINGS;
    use vellum_session::prompt::Purpose;
    use vellum_session::protocol::ZoneName;

    let spec = spec(&TEST, HIDDEN_STRINGS).unwrap();
    let offer = spec
        .moments()
        .iter()
        .find(|moment| {
            let view = reach(&TEST, moment, View::Yours).unwrap();
            matches!(view.status, Status::Deciding { decision }
            if decision.prompt.is(Purpose::CastEncodedCopy))
        })
        .expect("the creature offers a copy of the encoded spell");
    for seat in [View::Yours, View::Theirs] {
        let view = reach(&TEST, offer, seat).unwrap();
        let host = view
            .objects
            .iter()
            .find(|o| o.zone == ZoneName::Exile && o.name.as_deref() == Some(HIDDEN_STRINGS))
            .and_then(|card| card.exiled_with)
            .expect("encoded card names its host");
        assert!(
            view.objects
                .iter()
                .any(|o| o.slot == host && o.zone == ZoneName::Battlefield)
        );
    }
}

#[test]
fn a_forced_target_does_not_hide_the_resolution_question() {
    use vellum_card_names::names::FERTILE_IMAGINATION;
    use vellum_session::prompt::Purpose;

    let spec = spec(&TEST, FERTILE_IMAGINATION).unwrap();
    let moment = spec
        .moments()
        .iter()
        .find(|m| m.name.ends_with("-ask-1"))
        .expect("the card type question after the sole opponent is targeted");
    let yours = reach(&TEST, moment, View::Yours).unwrap();
    assert!(matches!(yours.status, Status::Deciding { decision }
        if decision.prompt.is(Purpose::CardType)));
    reach(&TEST, moment, View::Theirs).expect("the opponent takes no extra targeting step");
}

#[test]
fn a_trigger_with_one_target_still_asks_whether_to_move_the_counters() {
    use vellum_card_names::names::ARCBOUND_RAVAGER;
    use vellum_session::protocol::Candidate;

    let spec = spec(&TEST, ARCBOUND_RAVAGER).unwrap();
    let moment = spec
        .moments()
        .iter()
        .find(|m| m.name == "sacrifices-itself-and-modular-still-triggers-ask-2")
        .expect("the modular question after the sole target was chosen automatically");
    let yours = reach(&TEST, moment, View::Yours).unwrap();
    assert!(matches!(yours.status, Status::Deciding { decision }
        if decision.candidates.iter().any(|c| c.option == Candidate::Yes)));
    reach(&TEST, moment, View::Theirs).unwrap();
}

/// The engine asks for the number of targets and then for each one. The prompt takes them all
/// in one pick, so no moment opens between the count and the last target, whether the scenario
/// names that target or the engine takes it as the only one left.
#[test]
fn no_moment_stops_between_a_target_count_and_its_targets() {
    use vellum_card_names::names::{BEHOLD_THE_SINISTER_SIX, HEROES_HANGOUT};
    use vellum_session::prompt::{PartName, Purpose};

    for card in [BEHOLD_THE_SINISTER_SIX, HEROES_HANGOUT] {
        let spec = spec(&TEST, card).unwrap();
        let mut asked = 0;
        for moment in spec.moments() {
            let view = reach(&TEST, moment, View::Yours).unwrap();
            let Status::Deciding { decision } = view.status else {
                continue;
            };
            if !decision.prompt.is(Purpose::Target) {
                continue;
            }
            assert_eq!(
                decision.prompt.part,
                PartName::Count,
                "{card}, {}: the prompt takes the count with the targets",
                moment.name
            );
            asked += 1;
        }
        assert!(asked > 0, "{card}: a moment asks for the targets");
    }
}

#[test]
fn a_question_that_a_back_face_asks_is_a_moment() {
    use vellum_card_names::names::SEPHIROTH_FABLED_SOLDIER;
    use vellum_session::prompt::Purpose;

    let spec = spec(&TEST, SEPHIROTH_FABLED_SOLDIER).unwrap();
    let moment = spec
        .moments()
        .iter()
        .find(|m| m.name == "sacrificing-two-of-three-creatures-draws-two-cards-ask-3")
        .expect("the back face's attack asks which creatures to sacrifice");
    let yours = reach(&TEST, moment, View::Yours).unwrap();
    assert!(matches!(yours.status, Status::Deciding { decision }
        if decision.prompt.is(Purpose::Sacrifice)));
    reach(&TEST, moment, View::Theirs).unwrap();
}

#[test]
fn a_card_without_hand_written_scenarios_gets_playable_moments() {
    let spec = spec(&TEST, vellum_card_names::names::HOLY_STRENGTH).unwrap();
    let moment = spec
        .moments()
        .iter()
        .find(|m| m.name.starts_with("generated-"))
        .expect("a moment from a generated scenario");
    for view in View::ALL {
        assert!(reach(&TEST, moment, view).is_ok(), "{view:?}");
    }
}

/// A game for ante is dealt only in Large, where every other moment starts in Small.
#[test]
fn a_card_only_for_ante_gets_moments_that_play_from_both_seats() {
    use vellum_card_names::names::DEMONIC_ATTORNEY;

    let spec = spec(&TEST, DEMONIC_ATTORNEY).unwrap();
    let moment = spec.moments().first().expect("a moment of the card");
    for view in View::ALL {
        reach(&TEST, moment, view).unwrap();
    }
}

#[test]
fn review_shares_the_payment_choice_and_its_result() {
    use vellum_card_names::names::MANA_TITHE;
    const ARTIFACT: &str = vellum_cards::props::ARTIFACT.card;
    use vellum_session::CandidateIndex;
    use vellum_session::protocol::{Candidate, ZoneName};

    let spec = spec(&TEST, MANA_TITHE).unwrap();
    let payment = spec
        .checkpoints()
        .examples
        .iter()
        .find(|c| c.moment.group == "The controller pays {1}" && c.moment.title == "Pay {1}.")
        .expect("Mana Tithe's artifact payment checkpoint");
    assert_eq!(payment.first, View::Yours);
    for (answer, expected) in [
        (Candidate::Yes, ZoneName::Battlefield),
        (Candidate::No, ZoneName::Graveyard),
    ] {
        let (send, receive) = std::sync::mpsc::channel();
        let sessions = start_review(&TEST, &payment.moment, move |updates, live| {
            if at_checkpoint(&updates, live) {
                let _ = send.send(updates);
            }
        })
        .unwrap();
        let [payer, caster] = receive
            .recv_timeout(std::time::Duration::from_secs(5))
            .unwrap();
        assert_eq!(caster.view.status, Status::WaitingForHuman);
        let Status::Deciding { decision } = payer.view.status else {
            panic!("payer has no prompt")
        };
        assert!(decision.prompt.is(vellum_engine::card::Purpose::UnlessPays));
        let index = decision
            .candidates
            .iter()
            .position(|c| c.option == answer)
            .unwrap();
        sessions
            .choose(decision.id, CandidateIndex(u16::try_from(index).unwrap()))
            .unwrap();
        let views = receive
            .recv_timeout(std::time::Duration::from_secs(5))
            .unwrap();
        for update in views {
            assert!(
                update
                    .view
                    .objects
                    .iter()
                    .any(|o| { o.name.as_deref() == Some(ARTIFACT) && o.zone == expected }),
                "{:?}",
                update
                    .view
                    .objects
                    .iter()
                    .map(|o| (o.name.clone(), o.zone))
                    .collect::<Vec<_>>()
            );
        }
    }
}

#[test]
fn counter_review_starts_before_the_target_spell_is_cast() {
    use vellum_card_names::names::MANA_TITHE;
    const ARTIFACT: &str = vellum_cards::props::ARTIFACT.card;
    use vellum_session::protocol::ZoneName;

    let spec = spec(&TEST, MANA_TITHE).expect("Mana Tithe has a spec");
    let counter = spec
        .checkpoints()
        .examples
        .iter()
        .find(|c| c.moment.group == "A controller who can't pay isn't asked")
        .expect("a review example for the controller who cannot pay");
    assert_eq!(counter.first, View::Yours);
    assert_eq!(counter.review_casts.len(), 2);

    let (send, receive) = std::sync::mpsc::channel();
    let casts = std::sync::Mutex::new(counter.review_casts);
    let sessions = start_review(&TEST, &counter.moment, move |updates, live| {
        if live {
            let steps = recorded_cast_moves(&mut casts.lock().unwrap(), &updates);
            if at_checkpoint(&updates, live) {
                let _ = send.send((updates, steps));
            }
        }
    })
    .unwrap();
    let next = || {
        receive
            .recv_timeout(std::time::Duration::from_secs(5))
            .unwrap()
    };
    for (actor, card) in [(0, ARTIFACT), (1, MANA_TITHE)] {
        let (views, steps) = next();
        let Status::Deciding { decision } = &views[actor].view.status else {
            panic!("expected the {card} caster to act");
        };
        assert!(steps[actor].is_none());
        let (id, index) = steps[1 - actor].expect("the observer can play the cast");
        assert_eq!(id, decision.id);
        assert_eq!(
            vellum_words::Words::english().format(&decision.candidates[usize::from(index.0)].label),
            format!("Cast {card}")
        );
        sessions.choose(id, index).unwrap();
    }
    let (views, steps) = next();
    assert!(steps.iter().all(Option::is_none));
    for update in views {
        assert!(!matches!(update.view.status, Status::Deciding { decision }
                if decision.prompt.is(vellum_engine::card::Purpose::UnlessPays)));
        assert!(
            update
                .view
                .objects
                .iter()
                .any(|o| { o.name.as_deref() == Some(ARTIFACT) && o.zone == ZoneName::Graveyard })
        );
    }
}

/// A scripted action that never fits says so when the game ends without it: which action
/// waited, and the decision it fit no candidate of, not just that the game ended.
#[test]
fn a_stalled_script_names_the_decision_it_missed() {
    use vellum_card_names::names::{COUNTERSPELL, ISLAND};
    use vellum_scenario::{P0, Permanent};
    static MOMENT: Moment = Moment::new(
        "stalled",
        "Stalled",
        Scenario::new("Counterspell with nothing to counter")
            .permanents(P0, &[Permanent::new(ISLAND), Permanent::new(ISLAND)])
            .hand(P0, &[COUNTERSPELL])
            .library(P0, &[ISLAND])
            .library(vellum_scenario::P1, &[ISLAND])
            .at(
                2,
                vellum_scenario::P1,
                vellum_engine::TurnStep::PrecombatMain,
            ),
    )
    .play(&[Action::cast(P0, COUNTERSPELL)]);
    let error = reach(&TEST, &MOMENT, View::Yours)
        .expect_err("Counterspell has no target")
        .to_string();
    assert!(error.contains("Counterspell"), "{error}");
    assert!(error.contains("fit no candidate"), "{error}");
}

/// Asking for one card's spec generates that card and no other.
#[test]
fn a_spec_generates_only_its_card() {
    use vellum_card_names::names::COUNTERSPELL;
    let library = Library::new(&TEST);
    let spec = library
        .find(&slug(COUNTERSPELL))
        .expect("Counterspell has a spec");
    assert!(library.specs.iter().all(|s| s.generated.get().is_none()));
    assert!(!spec.moments().is_empty());
    let generated: Vec<&str> = library
        .specs
        .iter()
        .filter(|s| s.generated.get().is_some())
        .map(|s| s.card)
        .collect();
    assert_eq!(generated, [COUNTERSPELL]);
}

/// Generating a spec plays every moment from both seats: a moment is kept only once it
/// reaches a live decision from each.
/// A stand-in pays for the viewer while the spell that asks resolves: every view they
/// watch meanwhile keeps that spell on the stack, where its card still lies.
#[test]
fn a_spell_that_asks_a_stand_in_stays_on_the_watched_stack() {
    use vellum_session::protocol::{StackItem, ZoneName};
    let (_, moment) = find(&TEST, "mana-tithe", "the-controller-pays-1").expect("the moment");
    let (_, views) = describe::trace(&TEST, moment, View::Yours).expect("the moment plays");
    let mut watched = 0;
    for view in &views {
        if matches!(view.status, Status::Deciding { .. }) {
            continue;
        }
        for card in view.objects.iter().filter(|o| o.zone == ZoneName::Stack) {
            watched += 1;
            assert!(
                view.stack.iter().any(
                    |item| matches!(item, StackItem::Spell { slot, .. } if *slot == card.slot)
                ),
                "turn {} {:?}: {:?} lies on the stack, which lists {:?}",
                view.turn.number,
                view.turn.step,
                card.name,
                view.stack
            );
        }
    }
    assert!(watched > 0, "no view shows a spell on the stack");
}

#[test]
fn moments_are_named_uniquely() {
    let specs = vellum_cli::specs::sample(&TEST);
    generate(&specs);
    for spec in specs {
        let moments = spec.moments();
        for (i, m) in moments.iter().enumerate() {
            assert!(
                moments[..i].iter().all(|n| n.name != m.name),
                "{}: two moments are named {}",
                spec.card,
                m.name
            );
        }
    }
}

#[test]
fn spent_kind_recording_key_stays_stable_across_witnesses() {
    use std::sync::OnceLock;
    use vellum_cli::Catalog;
    use vellum_engine::CardTable;
    use vellum_engine::card::{CardDef, Face, ManaCost, Types};
    use vellum_scenario::P0;

    const BLACK_MANA: ManaCost = ManaCost::new(0, [0, 0, 1, 0, 0, 0]);
    static WITNESS_ALPHA: CardDef = Face::EMPTY
        .named("Test Black Recording Witness Alpha")
        .types(Types::CREATURE)
        .cost(BLACK_MANA)
        .power_toughness(1, 1)
        .card();
    static WITNESS_BETA: CardDef = Face::EMPTY
        .named("Test Black Recording Witness Beta")
        .types(Types::CREATURE)
        .cost(BLACK_MANA)
        .power_toughness(1, 1)
        .card();
    fn cards_alpha() -> &'static CardTable {
        static TABLE: OnceLock<CardTable> = OnceLock::new();
        TABLE.get_or_init(|| {
            let sewers = vellum_cards::CARDS
                .get("Undercity Sewers")
                .expect("Undercity Sewers");
            let pool: &'static [&'static CardDef] = Vec::leak(vec![sewers, &WITNESS_ALPHA]);
            CardTable::overriding(&vellum_cards::CARDS, pool)
        })
    }
    fn cards_beta() -> &'static CardTable {
        static TABLE: OnceLock<CardTable> = OnceLock::new();
        TABLE.get_or_init(|| {
            let sewers = vellum_cards::CARDS
                .get("Undercity Sewers")
                .expect("Undercity Sewers");
            let pool: &'static [&'static CardDef] = Vec::leak(vec![sewers, &WITNESS_BETA]);
            CardTable::overriding(&vellum_cards::CARDS, pool)
        })
    }

    fn key(card_slug: &str, moments: &'static [Moment], needle: &str) -> (String, &'static Moment) {
        let moment = moments
            .iter()
            .find(|m| m.name.contains(needle))
            .unwrap_or_else(|| panic!("missing moment containing {needle:?}"));
        (format!("{card_slug}/{}", moment.name), moment)
    }

    let catalog_alpha: &'static Catalog = Box::leak(Box::new(Catalog {
        cards: cards_alpha(),
        derived_scenarios: |def| vellum_cards::derive::for_card_with(cards_alpha(), def).scenarios,
        ..TEST
    }));
    let catalog_beta: &'static Catalog = Box::leak(Box::new(Catalog {
        cards: cards_beta(),
        derived_scenarios: |def| vellum_cards::derive::for_card_with(cards_beta(), def).scenarios,
        ..TEST
    }));

    let sewers = vellum_cards::CARDS
        .get("Undercity Sewers")
        .expect("Undercity Sewers");
    let scenarios_alpha: &'static [Scenario] =
        Vec::leak(vellum_cards::derive::for_card_with(cards_alpha(), sewers).scenarios);
    let scenarios_beta: &'static [Scenario] =
        Vec::leak(vellum_cards::derive::for_card_with(cards_beta(), sewers).scenarios);
    let moments_alpha: &'static [Moment] =
        Vec::leak(auto::generate(catalog_alpha, sewers, scenarios_alpha).moments);
    let moments_beta: &'static [Moment] =
        Vec::leak(auto::generate(catalog_beta, sewers, scenarios_beta).moments);
    let card_slug = slug(sewers.name);

    let (blue_key, _) = key(&card_slug, moments_alpha, "spend-blue-mana");
    let (black_alpha_key, black_alpha) = key(&card_slug, moments_alpha, "spend-black-mana");
    let (black_beta_key, black_beta) = key(&card_slug, moments_beta, "spend-black-mana");

    assert_eq!(black_alpha_key, black_beta_key);
    assert_ne!(blue_key, black_alpha_key);
    assert!(black_alpha.play.iter().any(|action| matches!(
        action,
        Action::Cast { player: P0, card, .. } if *card == WITNESS_ALPHA.name
    )));
    assert!(black_beta.play.iter().any(|action| matches!(
        action,
        Action::Cast { player: P0, card, .. } if *card == WITNESS_BETA.name
    )));
    for view in View::ALL {
        assert!(
            reach(catalog_alpha, black_alpha, view).is_ok(),
            "alpha {view:?}"
        );
        assert!(
            reach(catalog_beta, black_beta, view).is_ok(),
            "beta {view:?}"
        );
    }
}

#[test]
fn activated_and_nonactivated_cards_keep_groups_and_seat_plays() {
    use vellum_card_names::names::{CURRENCY_CONVERTER, MANA_TITHE};

    for (card, expect_follow_on) in [(CURRENCY_CONVERTER, true), (MANA_TITHE, false)] {
        let spec = spec(&TEST, card).unwrap();
        let moments = spec.moments();
        let generated = spec.generated.get().unwrap();
        assert!(!moments.is_empty(), "{card} should generate moments");
        let again = fresh(&TEST, &[card]).pop().unwrap();
        again.moments();
        crate::script_check::assert_same_discovery(generated, again.generated.get().unwrap());

        // Each scenario group stays contiguous in the final moment order.
        let mut seen_groups = Vec::new();
        let mut last_group: Option<&str> = None;
        for m in moments {
            if last_group != Some(m.group) {
                assert!(
                    !seen_groups.contains(&m.group),
                    "{card}: group {:?} appeared non-contiguously",
                    m.group
                );
                seen_groups.push(m.group);
                last_group = Some(m.group);
            }
        }
        if expect_follow_on {
            assert_eq!(
                seen_groups.first().copied(),
                Some(""),
                "{card}: definition probes should come first"
            );
        }

        let follow_on = moments
            .iter()
            .find(|m| m.name.ends_with("-pass") || m.name.ends_with("-next-turn"));
        assert_eq!(
            follow_on.is_some(),
            expect_follow_on,
            "{card}: follow-on presence mismatch"
        );

        // Follow-ons start after a hidden setup. Check the reset and all
        // later scripts against a new game built independently for each seat.
        if let Some(m) = follow_on {
            for view in View::ALL {
                let (_, shown) = trace(&TEST, m, view).unwrap();
                let mut digest = vellum_session::protocol::ViewDigest::default();
                digest.add_views(&shown);
                let play = generated
                    .played
                    .iter()
                    .find(|p| p.name == m.name && p.view == view)
                    .unwrap();
                assert_eq!(digest.finish(), play.digest);
            }
        }

        // Every moment has both seats recorded independently in `played`.
        for m in moments {
            for view in View::ALL {
                assert!(
                    generated
                        .played
                        .iter()
                        .any(|p| p.name == m.name && p.view == view && p.panic.is_none()),
                    "{card}: missing {:?} play for {}",
                    view,
                    m.name
                );
            }
        }
    }
}
