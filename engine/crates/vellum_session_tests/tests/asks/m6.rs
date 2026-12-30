//! The prompts of the filmed M6 mechanics, in Arena's words (the messages cite each
//! recording): the discards of connive and recruit, modular's question, the play of a hidden card and
//! landcycling's search.

use super::*;
use vellum_cards::names;
use vellum_cards::props::Prop;
use vellum_scenario::prelude::{
    CounterKind, DecisionKind, ME, P0, P1, Permanent, Resolve, Scenario, THEM, TurnStep, Zone,
    advance_to,
};
use vellum_session::prompt::Held;

/// Ledger Shredder connives after dying to the second of three Lightning Bolts.
const CONNIVE: Scenario = Scenario::new("Ledger Shredder connives for the second spell")
    .interaction(&[names::LIGHTNING_BOLT])
    .at(2, P1, TurnStep::PrecombatMain)
    .battlefield(P0, &[names::LEDGER_SHREDDER])
    .hand(P0, &[Prop::Vanilla])
    .library(P0, &[names::ISLAND, names::ISLAND])
    .battlefield(P1, &[names::MOUNTAIN; 3])
    .hand(P1, &[names::LIGHTNING_BOLT; 3])
    .library(P1, &[names::ISLAND, names::ISLAND])
    .actions(&[
        THEM.casts(names::LIGHTNING_BOLT),
        THEM.targets_player(ME),
        Resolve,
        THEM.casts(names::LIGHTNING_BOLT),
        THEM.targets_player(ME),
        THEM.casts(names::LIGHTNING_BOLT),
        THEM.targets(names::LEDGER_SHREDDER),
        Resolve,
        ME.has(Zone::Graveyard, names::LEDGER_SHREDDER, 1),
        Resolve,
        ME.picks(Prop::Vanilla),
    ]);

/// Patient Instructor enters and its controller recruits.
const RECRUIT: Scenario = Scenario::new("Patient Instructor recruits")
    .battlefield(P0, &[names::PLAINS; 3])
    .hand(P0, &[names::PATIENT_INSTRUCTOR, Prop::Vanilla])
    .library(P0, &[names::ISLAND, names::ISLAND])
    .actions(&[
        ME.casts(names::PATIENT_INSTRUCTOR),
        Resolve,
        Resolve,
        ME.picks(Prop::Vanilla),
    ]);

/// Arcbound Ravager sacrifices itself, and its dies trigger asks about its counter.
const MODULAR: Scenario = Scenario::new("Arcbound Ravager's modular asks")
    .interaction(&[names::MYR_RETRIEVER])
    .battlefield(P0, &[names::MYR_RETRIEVER])
    .permanents(
        P0,
        &[Permanent::new(names::ARCBOUND_RAVAGER).counters(CounterKind::PlusOne, 1)],
    )
    .actions(&[
        ME.activates(names::ARCBOUND_RAVAGER, 0),
        ME.picks(names::ARCBOUND_RAVAGER),
        ME.has(Zone::Graveyard, names::ARCBOUND_RAVAGER, 1),
        Resolve,
        ME.yes(),
    ]);

/// Shelldock Isle hides a land and, in its controller's next turn, offers to play it.
const HIDEAWAY: Scenario = Scenario::new("Shelldock Isle offers the hidden land")
    .hand(P0, &[names::SHELLDOCK_ISLE])
    .battlefield(P0, &[names::ISLAND])
    .library(
        P0,
        &[
            names::ISLAND,
            names::PLAINS,
            names::PLAINS,
            names::PLAINS,
            names::PLAINS,
            names::PLAINS,
        ],
    )
    .library(P1, &[names::PLAINS; 20])
    .actions(&[
        ME.plays(names::SHELLDOCK_ISLE),
        Resolve,
        ME.picks(names::ISLAND),
        advance_to(3, TurnStep::PrecombatMain),
        ME.activates(names::SHELLDOCK_ISLE, 3),
        Resolve,
        ME.chooses(DecisionKind::CastOffer, names::ISLAND),
    ]);

/// Gix, and the lands that pay for its ability.
static RAID_BOARD: [&str; 8] = {
    let mut board = [names::SWAMP; 8];
    board[0] = names::GIX_YAWGMOTH_PRAETOR;
    board
};

/// Gix, Yawgmoth Praetor exiles a land and a creature, and offers to play them.
static RAID: Scenario = Scenario::new("Gix offers a land and a creature")
    .battlefield(P0, &RAID_BOARD)
    .hand(P0, &[names::MOUNTAIN, names::MOUNTAIN])
    .library(P1, &[names::FOREST, Prop::Vanilla, names::PLAINS])
    .actions(&[
        ME.activates(names::GIX_YAWGMOTH_PRAETOR, 1),
        ME.x(2),
        Resolve,
        ME.chooses(DecisionKind::CastOffer, names::FOREST),
        ME.chooses(DecisionKind::CastOffer, Prop::Vanilla),
    ]);

/// Generous Ent forestcycles and searches its library.
const LANDCYCLING: Scenario = Scenario::new("Generous Ent forestcycles")
    .hand(P0, &[names::GENEROUS_ENT])
    .battlefield(P0, &[names::ISLAND])
    .library(P0, &[names::ISLAND, names::FOREST, names::PLAINS])
    .library(P1, &[names::PLAINS])
    .actions(&[
        ME.activates(names::GENEROUS_ENT, 1),
        Resolve,
        ME.picks_up_to(names::FOREST),
    ]);

/// What `scenario` asks with `purpose`, each as its title, then its subtitle.
fn said(scenario: &Scenario, purpose: Purpose) -> Vec<(String, String)> {
    let mut seen = Vec::new();
    for (decision, ..) in asked_in(std::slice::from_ref(scenario)) {
        if decision.prompt.is(purpose) {
            let words = (
                english(&decision.prompt.title),
                english(&decision.prompt.subtitle),
            );
            if !seen.contains(&words) {
                seen.push(words);
            }
        }
    }
    seen
}

#[test]
fn a_connive_discard_says_what_a_nonland_card_gets() {
    // `_IBqPx0gcag` 7:59.5.
    assert_eq!(
        said(&CONNIVE, Purpose::Discard),
        [(
            "Discard a card. (If you discard a nonland card, put a +1/+1 counter on the \
             conniving creature.)"
                .to_owned(),
            String::new()
        )]
    );
}

#[test]
fn connive_two_names_both_required_discards() {
    use crate::play::Play;
    use vellum_session::prompt::ButtonId;
    use vellum_session::protocol::{Candidate, Kind, StackItem, ZoneName};

    let mut play = Play::scenario(&library::actions::connive::CONNIVE_TWO[0]);
    while play.decision().kind == Kind::Priority {
        play.choose(|c| *c == Candidate::Pass);
    }
    play.press(ButtonId::Auto);
    play.press(ButtonId::Confirm);
    let soldier = play.named("Soldier Token", ZoneName::Battlefield, Side::YOU)[0];
    play.on(soldier);
    while play.decision().kind == Kind::Priority {
        play.choose(|c| *c == Candidate::Pass);
    }
    let decision = play.decision();
    assert!(decision.prompt.is(Purpose::Discard));
    assert!(!decision.cancellable);
    assert_eq!(
        english(&decision.prompt.title),
        "Discard 2 cards. (Put a +1/+1 counter on the conniving creature for each nonland \
         card discarded this way.)"
    );
    let recovery = play.named(names::BALA_GED_RECOVERY, ZoneName::Hand, Side::YOU)[0];
    let island = play.named(names::ISLAND, ZoneName::Hand, Side::YOU)[0];
    assert!(play.prompt().contains("confirm(Submit 0)"));
    assert!(play.on(recovery).unwrap().contains("confirm(Submit 1)"));
    assert!(play.on(island).unwrap().contains("confirm[Submit 2]"));

    // Even a complete selection stays private until the player submits it.
    let other = play.game.opponent_view();
    assert_eq!(other.status, Status::WaitingForHuman);
    assert!(matches!(
        other.stack.as_slice(),
        [StackItem::Ability { name, .. }] if name == names::RAFFINE_SCHEMING_SEER
    ));
    let mut hand = other.objects.iter().filter(|o| o.zone == ZoneName::Hand);
    assert_eq!(hand.clone().count(), 3);
    assert!(hand.all(|o| o.name.is_none()));
    assert_eq!(play.press(ButtonId::Confirm), None);
    for slot in [recovery, island] {
        assert_eq!(play.object(slot).zone, ZoneName::Graveyard);
    }
}

#[test]
fn a_recruit_discard_says_what_a_nonland_card_creates() {
    assert_eq!(
        said(&RECRUIT, Purpose::Discard),
        [(
            "Discard a card. (If you discard a nonland card, create a 1/1 white Human Soldier \
             creature token.)"
                .to_owned(),
            String::new()
        )]
    );
}

#[test]
fn modular_asks_to_put_its_counters_on_a_creature() {
    // `fCpA9w_6hI0` 3:40.5.
    assert_eq!(
        said(&MODULAR, Purpose::May),
        [(
            "Put +1/+1 counters on target creature?".to_owned(),
            String::new()
        )]
    );
}

#[test]
fn the_play_of_a_hidden_card_is_offered_as_arena_offers_it() {
    // `SN9QFe2kM4Y` 28:26.0, `jD7VqaT8VC8` 41:50.0.
    assert_eq!(
        said(&HIDEAWAY, Purpose::CastOffer),
        [(
            "Select Card to Cast".to_owned(),
            "Play the exiled card without paying its mana cost?".to_owned()
        )]
    );
}

/// The subtitle and the button labels of each cast offer of a scenario, as the player sees them.
struct Offers(Vec<(String, Vec<String>)>);

impl DecisionVisitor for Offers {
    fn decision<L: Layout>(&mut self, t: &GameTable, s: &State<L>, d: &Decision<L>) {
        if d.prompt.purpose != Purpose::CastOffer {
            return;
        }
        let resolving = s.stack().last();
        let id = DecisionId {
            session: SessionId(1),
            seq: 1,
        };
        let mut x = Scratch::new();
        let shown = player_view(
            t,
            Observation::new(view(s, t, &mut x), d.decider),
            Moment::Deciding(id, d, resolving),
            StopsSetting::SMART,
            &[],
        );
        let held = Held::opening(&shown, s, t, Some(d)).expect("a held prompt");
        let prompt = held.view();
        let labels = prompt.buttons.iter().map(|button| english(&button.label));
        self.0.push((english(&prompt.subtitle), labels.collect()));
    }
}

#[test]
fn an_offer_of_a_land_and_a_spell_names_both() {
    let mut offers = Offers(Vec::new());
    visit_with_layout(&CARDS, &RAID, &mut offers).unwrap_or_else(|e| panic!("{e}"));
    let [(question, both), (_, one)] = &offers.0[..] else {
        panic!("not two offers: {:?}", offers.0);
    };
    assert_eq!(
        question,
        "Play lands and cast spells from among cards exiled this way without paying their mana \
         costs?"
    );
    for card in [names::FOREST, Prop::Vanilla] {
        assert!(both.iter().any(|label| label.contains(card)), "{both:?}");
    }
    // The creature is offered alone once the land is played, under the one word "Cast".
    assert!(one.contains(&"Cast".to_owned()), "{one:?}");
}

#[test]
fn landcycling_searches_for_the_land_type() {
    // `krskVfn2v5Q` 41:43.0.
    assert_eq!(
        said(&LANDCYCLING, Purpose::Search),
        [(
            "Choose Up To One".to_owned(),
            "Search for a Forest card.".to_owned()
        )]
    );
}

#[test]
fn amass_with_two_armies_asks_for_an_army() {
    let (_, scenarios) = (vellum_cards::scenarios().iter())
        .find(|(card, _)| *card == names::MORIA_SCAVENGER)
        .expect("Moria Scavenger has scenarios");
    assert_eq!(
        said(&scenarios[0], Purpose::Choose),
        [("Choose an Army.".to_owned(), String::new())]
    );
}
