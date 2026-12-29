//! The line of a card's text that offers a way to cast it: left out of the other copies in the
//! choice of how to cast, and out of the text of a spell cast another way.

use crate::common::english;
use crate::play::Play;
use vellum_cards::CARDS;
use vellum_cards::names::{
    A_LITTLE_CHAT, CONTROL_MAGIC, COUNTERSPELL, DIVINATION, GRIZZLY_BEARS, ISLAND, NIGHT_CLUBBER,
    OMNISCIENCE, SILVERQUILL_THE_DISPUTANT, SWAMP, THIEVING_SKYDIVER,
};
use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::{Observation, TurnStep};
use vellum_scenario::Action::Resolve;
use vellum_scenario::prelude::ME;
use vellum_scenario::{Action, P0, P1, Scenario};
use vellum_session::StopsSetting;
use vellum_session::prompt::ButtonId;
use vellum_session::protocol::{
    Candidate, CastingName, Moment, Side, StackItem, ZoneName, player_view,
};

const BASE: Scenario = Scenario::new("keyword lines")
    .at(3, P0, TurnStep::PrecombatMain)
    .library(P0, &[SWAMP; 6])
    .library(P1, &[SWAMP; 6]);

/// The line under the title of the choice that a click on `card` opens, and the text of each way
/// where it differs from the printed one.
fn choice(scenario: &Scenario, card: &str) -> (String, Vec<Option<String>>) {
    let mut play = Play::scenario(scenario);
    let slot = play.named(card, ZoneName::Hand, Side::YOU)[0];
    assert!(play.on(slot).is_some(), "the choice opens");
    let decision = play.decision();
    let texts = (decision.candidates.iter())
        .filter(|c| matches!(c.option, Candidate::Cast { .. }))
        .map(|c| c.text.clone())
        .collect();
    (english(&decision.prompt.subtitle), texts)
}

/// Dig Up the Body in Arena (`pKgGyMU878o 33:19.9`).
#[test]
fn the_plain_copy_of_a_casualty_spell_leaves_casualty_out() {
    let scenario = BASE
        .hand(P0, &[A_LITTLE_CHAT])
        .battlefield(P0, &[ISLAND, ISLAND, GRIZZLY_BEARS]);
    let (subtitle, texts) = choice(&scenario, A_LITTLE_CHAT);
    assert_eq!(subtitle, "Choose options.");
    let rest = "Look at the top two cards of your library. Put one of them into your hand and the \
                other on the bottom of your library.";
    assert_eq!(texts, [Some(rest.to_owned()), None]);
}

/// Night Clubber in Arena (`pKgGyMU878o 26:36.6`).
#[test]
fn the_plain_copy_of_a_blitz_creature_leaves_blitz_out() {
    let scenario = BASE.hand(P0, &[NIGHT_CLUBBER]).battlefield(P0, &[SWAMP; 3]);
    let (subtitle, texts) = choice(&scenario, NIGHT_CLUBBER);
    assert_eq!(subtitle, "Click an option below to select it.");
    let rest = "When this creature enters, creatures your opponents control get -1/-1 until end of \
                turn.";
    assert_eq!(texts, [Some(rest.to_owned()), None]);
}

/// Sowing Mycospawn in Arena (`FHDdnadkX70 10:58.8`): the line that says what a kicked spell does
/// stays on both copies.
#[test]
fn the_plain_copy_of_a_kicker_spell_keeps_what_kicking_it_does() {
    let scenario = BASE
        .hand(P0, &[THIEVING_SKYDIVER])
        .battlefield(P0, &[ISLAND; 4]);
    let (_, texts) = choice(&scenario, THIEVING_SKYDIVER);
    let [Some(plain), None] = &texts[..] else {
        panic!("expected one text of its own: {texts:?}");
    };
    assert!(
        !plain.lines().any(|line| line.starts_with("Kicker")),
        "{plain}"
    );
    assert!(plain.contains("if it was kicked"), "{plain}");
}

/// Both players' text of Night Clubber on the stack, cast with `costs`, where it differs from the
/// printed one.
fn on_the_stack(costs: Castings) -> Vec<Option<String>> {
    let cast = Action::Cast {
        player: P0,
        card: NIGHT_CLUBBER,
        face: FaceIx::FRONT,
        costs,
    };
    // The opponent can counter the spell, so the game stops while it is on the stack.
    let scenario = BASE
        .hand(P0, &[NIGHT_CLUBBER])
        .battlefield(P0, &[SWAMP; 3])
        .battlefield(P1, &[ISLAND; 2])
        .hand(P1, &[COUNTERSPELL])
        .actions(Vec::leak(vec![cast, Resolve]));
    let mut seen = Vec::new();
    vellum_scenario::visit(&CARDS, &scenario, |t, s, _| {
        for viewer in [P0, P1] {
            let moment = Moment::Thinking {
                resolving: None,
                decision: None,
            };
            let observed = Observation::new(s, viewer);
            let view = player_view(t, observed, moment, StopsSetting::SMART, &[]);
            if let Some(StackItem::Spell { slot, .. }) = view.stack.last() {
                let object = view.objects.iter().find(|object| object.slot == *slot);
                seen.push(object.and_then(|object| object.text.clone()));
            }
        }
    })
    .unwrap_or_else(|e| panic!("{e}"));
    assert!(seen.len() >= 2, "the spell is seen on the stack");
    seen
}

/// Arena dims the blitz line of a Night Clubber cast for its mana cost (`pKgGyMU878o 26:38.1`),
/// so both players see how it was cast.
#[test]
fn a_spell_on_the_stack_leaves_out_the_way_it_was_not_cast() {
    for text in on_the_stack(Castings::only(0)) {
        assert_eq!(text, None);
    }
    for text in on_the_stack(Castings::NONE) {
        assert!(!text.expect("a text without blitz").contains("Blitz"));
    }
}

/// The ability that copies the spell says "Casualty 1" on the stack (`pKgGyMU878o 33:28.0`), not
/// the copying in words made for a card that has no keyword for it.
#[test]
fn the_ability_that_casualty_triggers_says_its_keyword() {
    casualty_trigger_says_its_keyword(A_LITTLE_CHAT, &[ISLAND, ISLAND, GRIZZLY_BEARS], &[]);
}

/// So does the ability of a casualty that a permanent gives the spell, which its card doesn't print.
#[test]
fn the_ability_that_a_given_casualty_triggers_says_its_keyword() {
    casualty_trigger_says_its_keyword(
        DIVINATION,
        &[
            SILVERQUILL_THE_DISPUTANT,
            GRIZZLY_BEARS,
            ISLAND,
            ISLAND,
            ISLAND,
        ],
        &[ME.picks(GRIZZLY_BEARS)],
    );
}

fn casualty_trigger_says_its_keyword(
    card: &'static str,
    mine: &'static [&'static str],
    pays: &[Action],
) {
    let cast = Action::Cast {
        player: P0,
        card,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };
    let scenario = BASE
        .hand(P0, Vec::leak(vec![card]))
        .battlefield(P0, mine)
        .battlefield(P1, &[ISLAND; 2])
        .hand(P1, &[COUNTERSPELL])
        .actions(Vec::leak([&[cast], pays, &[Resolve]].concat()));
    let mut said = Vec::new();
    vellum_scenario::visit(&CARDS, &scenario, |t, s, _| {
        let moment = Moment::Thinking {
            resolving: None,
            decision: None,
        };
        let observed = Observation::new(s, P1);
        let view = player_view(t, observed, moment, StopsSetting::SMART, &[]);
        if let Some(StackItem::Ability { text, .. }) = view.stack.last() {
            said.push(text.clone());
        }
    })
    .unwrap_or_else(|e| panic!("{e}"));
    assert!(!said.is_empty(), "the ability is seen on the stack");
    for text in said {
        assert_eq!(text.as_deref(), Some("Casualty 1"));
    }
}

/// Casualty is an additional cost, so it can be paid for a spell cast without paying its mana
/// cost, and the choice says so of the free cast that pays it.
#[test]
fn a_free_cast_offers_casualty_too() {
    let scenario = BASE
        .hand(P0, &[A_LITTLE_CHAT])
        .battlefield(P0, &[OMNISCIENCE, GRIZZLY_BEARS]);
    let mut play = Play::scenario(&scenario);
    let slot = play.named(A_LITTLE_CHAT, ZoneName::Hand, Side::YOU)[0];
    assert!(play.on(slot).is_some(), "the choice opens");
    let ways: Vec<_> = (play.decision().candidates.iter())
        .filter_map(|c| match &c.option {
            Candidate::Cast { casting_costs, .. } => {
                let casualty = (casting_costs.iter()).any(|c| c.kind == CastingName::Casualty);
                let says = (c.text.as_deref()).is_none_or(|text| text.contains("Casualty"));
                Some((casualty, says))
            }
            _ => None,
        })
        .collect();
    assert_eq!(ways, [(false, false), (true, true)]);
}

/// A creature that its controller doesn't own can be sacrificed for casualty, and goes to its
/// owner's graveyard. It is the only one that can pay, and the player is still asked, as Arena
/// asks for a lone permanent to bargain with (`Ex72dU81FNg` 1:12:32).
#[test]
fn casualty_takes_a_creature_that_another_player_owns() {
    let scenario = BASE
        .hand(P0, &[CONTROL_MAGIC, A_LITTLE_CHAT])
        .battlefield(P0, &[ISLAND; 6])
        .battlefield(P1, &[GRIZZLY_BEARS]);
    let mut play = Play::scenario(&scenario);
    let aura = play.named(CONTROL_MAGIC, ZoneName::Hand, Side::YOU)[0];
    play.choose(|option| matches!(option, Candidate::Cast { slot, .. } if *slot == aura));
    play.choose(|option| matches!(option, Candidate::Object { .. }));
    let slot = play.named(A_LITTLE_CHAT, ZoneName::Hand, Side::YOU)[0];
    assert!(play.on(slot).is_some(), "the choice opens");
    play.choose(|option| {
        matches!(option, Candidate::Cast { casting_costs, .. }
            if casting_costs.iter().any(|c| c.kind == CastingName::Casualty))
    });
    let bears = play.named(GRIZZLY_BEARS, ZoneName::Battlefield, Side::YOU);
    let asked = play.prompt();
    assert!(
        asked.contains("Sacrifice a creature with power 1 or greater."),
        "{asked}"
    );
    let target = bears[0];
    let picked = play.on(target).expect("a pick does not submit");
    assert!(picked.contains("confirm[Submit 1]"), "{picked}");
    assert_eq!(play.press(ButtonId::Confirm), None);
    let graveyard = play.named(GRIZZLY_BEARS, ZoneName::Graveyard, Side::OPPONENT);
    assert_eq!(graveyard.len(), 1);
}

/// A successful cast alone cannot show whether the choice quoted the mana actually due.
#[test]
fn cast_options_show_the_reduced_dash_and_the_increased_graveyard_cost() {
    use vellum_cards::names::{MOUNTAIN, RISEN_EXECUTIONER, SCREAMREACH_BRAWLER, WARBRINGER};

    let scenario = BASE
        .hand(P0, &[SCREAMREACH_BRAWLER])
        .graveyard(P0, &[RISEN_EXECUTIONER, GRIZZLY_BEARS])
        .battlefield(P0, &[WARBRINGER, MOUNTAIN, SWAMP, SWAMP, SWAMP, SWAMP]);
    let play = Play::scenario(&scenario);
    let mana = |kind| {
        play.decision().candidates.iter().find_map(|candidate| {
            let Candidate::Cast { casting_costs, .. } = &candidate.option else {
                return None;
            };
            casting_costs
                .iter()
                .find(|cost| cost.kind == kind)
                .map(|cost| cost.mana.as_str())
        })
    };
    assert_eq!(mana(CastingName::Dash), Some("{R}"));
    assert_eq!(mana(CastingName::FromGraveyard), Some("{3}{B}{B}"));
}

/// A layout check cannot tell that a type line omits the creature types that let a
/// Shapeshifter share a Sliver's abilities. Check the public views and the hidden hand.
#[test]
fn both_seats_see_changeling_on_the_spell_permanent_and_token() {
    use vellum_cards::names::{CLOUDSHREDDER_SLIVER, IRREGULAR_COHORT, PLAINS};
    use vellum_session::protocol::Keyword;

    const COHORT: Scenario = BASE
        .hand(P0, &[IRREGULAR_COHORT; 2])
        .battlefield(
            P0,
            &[
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                CLOUDSHREDDER_SLIVER,
            ],
        )
        .hand(P1, &[COUNTERSPELL])
        .battlefield(P1, &[ISLAND; 2])
        .actions(&[
            Action::cast(P0, IRREGULAR_COHORT),
            Resolve,
            Resolve,
            Action::cast(P0, IRREGULAR_COHORT),
        ]);
    let mut seen = [[false; 3]; 2];
    vellum_scenario::visit(&CARDS, &COHORT, |t, s, _| {
        for (viewer, stages) in [P0, P1].into_iter().zip(&mut seen) {
            let view = player_view(
                t,
                Observation::new(s, viewer),
                Moment::Playing,
                StopsSetting::SMART,
                &[],
            );
            for object in &view.objects {
                if viewer == P1 && object.zone == ZoneName::Hand && object.owner != Side::YOU {
                    assert_eq!(object.name, None);
                    assert_eq!(object.type_line, None);
                }
                if !object.token && object.name.as_deref() != Some(IRREGULAR_COHORT) {
                    continue;
                }
                match object.zone {
                    ZoneName::Stack => stages[0] = true,
                    ZoneName::Battlefield => {
                        assert!(object.keywords.contains(&Keyword::Flying));
                        assert!(
                            object
                                .granted
                                .iter()
                                .any(|line| line.contains("Haste") || line.contains("haste"))
                        );
                        stages[if object.token { 2 } else { 1 }] = true;
                    }
                    _ => continue,
                }
                let line = object.type_line.as_deref().unwrap_or_default();
                assert!(line.ends_with(" — Shapeshifter (All)"), "{line:?}");
            }
        }
    })
    .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(seen, [[true; 3]; 2]);
}

/// Mistform Ultimus says in words that it is every creature type, so it has no keyword for the
/// client to show. Its type line is marked as a changeling's is, in hand and on the battlefield.
#[test]
fn a_card_that_says_it_is_every_creature_type_is_marked_as_a_changeling_is() {
    use vellum_cards::names::MISTFORM_ULTIMUS;

    const BOTH: Scenario = BASE
        .hand(P0, &[MISTFORM_ULTIMUS])
        .battlefield(P0, &[MISTFORM_ULTIMUS]);
    let play = Play::scenario(&BOTH);
    for zone in [ZoneName::Hand, ZoneName::Battlefield] {
        let slot = play.named(MISTFORM_ULTIMUS, zone, Side::YOU)[0];
        let object = play.view.objects.iter().find(|o| o.slot == slot).unwrap();
        assert_eq!(
            object.type_line.as_deref(),
            Some("Legendary Creature — Illusion (All)")
        );
        assert_eq!(object.keywords, []);
    }
}

/// Another object can make a permanent every creature type, as Maskwood Nexus does. Each seat's
/// type line keeps the type the card prints and is marked as a changeling's is. A land that
/// becomes a creature without a creature type of its own says so in words.
#[test]
fn a_permanent_made_every_creature_type_keeps_its_own_and_is_marked() {
    use vellum_cards::names::{
        CHANGELING_OUTCAST, MASKWOOD_NEXUS, MUTAVAULT, NATURES_REVOLT, OMO_QUEEN_OF_VESUVA,
    };
    use vellum_engine::state::CounterKind;
    use vellum_scenario::Permanent;

    // The visitor sees the board at the decision that this action answers.
    const PLAY: &[Action] = &[ME.plays(ISLAND)];
    const NEXUS: Scenario = BASE.battlefield(
        P0,
        &[MASKWOOD_NEXUS, GRIZZLY_BEARS, CHANGELING_OUTCAST, SWAMP],
    );
    const ANIMATED: Scenario =
        BASE.battlefield(P0, &[MASKWOOD_NEXUS, NATURES_REVOLT, SWAMP, MUTAVAULT]);
    const OMO: Scenario = BASE.permanents(
        P0,
        &[
            Permanent::new(OMO_QUEEN_OF_VESUVA),
            Permanent::new(GRIZZLY_BEARS).counters(CounterKind::Everything, 1),
        ],
    );
    let line = |scenario: &Scenario, name: &str| {
        let scenario = scenario.hand(P0, &[ISLAND]).actions(PLAY);
        let mut lines = [None, None];
        vellum_scenario::visit(&CARDS, &scenario, |t, s, _| {
            lines = [P0, P1].map(|viewer| {
                let obs = Observation::new(s, viewer);
                let view = player_view(t, obs, Moment::Playing, StopsSetting::SMART, &[]);
                let object = (view.objects.iter()).find(|o| o.name.as_deref() == Some(name));
                Some(object.unwrap().type_line.clone())
            });
        })
        .unwrap_or_else(|e| panic!("{e}"));
        let lines = lines.map(|line| line.expect("the visitor saw the board"));
        assert_eq!(lines[0], lines[1], "both seats read the same line");
        lines[0].clone()
    };
    let bear = Some("Creature — Bear (All)".to_owned());
    assert_eq!(line(&NEXUS, GRIZZLY_BEARS), bear);
    assert_eq!(line(&OMO, GRIZZLY_BEARS), bear);
    let outcast = Some("Creature — Shapeshifter (All)".to_owned());
    assert_eq!(line(&NEXUS, CHANGELING_OUTCAST), outcast);
    assert_eq!(line(&NEXUS, SWAMP), None);
    let swamp = Some("Basic Land Creature — Swamp, All creature types".to_owned());
    assert_eq!(line(&ANIMATED, SWAMP), swamp);
    let vault = Some("Land Creature — All creature types".to_owned());
    assert_eq!(line(&ANIMATED, MUTAVAULT), vault);
}
