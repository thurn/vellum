//! Triggered abilities that trigger an additional time because their controller gained life
//! (`TriggerCause::YouGainLife`), because a player drew a card (`TriggerCause::CardDrawn`), or because an effect named their permanent for as long as its
//! source stays tapped (`TriggerSources::Object`), and what asks whether a player has begun an
//! extra turn this game (`Condition::BegunExtraTurnThisGame`) or whether one card type is common to
//! all of some objects (`Condition::AllShareCardType`).

use vellum_card::effect::build::{
    add_counters, creature, draw, each_opponent, extra_turn, gain_life, if_then, modify,
    permanents, target, this, you, yours,
};
use vellum_card::{
    Ability, CardDef, Condition, Cost, CounterKind, Duration, Effect, Face, Governed, Modification,
    Players, RuleChange, SourceBound, TargetSpec, Trigger, TriggerCause, TriggerSources, Types,
    When,
};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::decision::Opt;
use crate::facade::filter::Filter;
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone;
use crate::facade::table::Capability;
use crate::facade::zone::Place;
use crate::facade::{CardTable, Choice, Decklist, Profile};

const CREATURE: Face = Face {
    types: Types::CREATURE,
    power: Some(1),
    toughness: Some(9),
    has_mana_cost: true,
    ..Face::EMPTY
};
const SORCERY: Face = Face::EMPTY
    .cost(vellum_card::ManaCost::NONE)
    .types(Types::SORCERY);

static COUNTER_ON_THIS: Effect = add_counters(this(), CounterKind::PlusOne, 1);

/// "If you gaining life causes a triggered ability of a permanent you control to trigger, that
/// ability triggers an additional time."
static DOCTOR: CardDef = vellum_card::definition::card(
    "Test Doctor",
    &[CREATURE.abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::TriggersAgain {
            sources: TriggerSources::Permanents(Filter::Any),
            cause: TriggerCause::YouGainLife,
            spells: false,
            another: false,
        },
        when: When::AsUsual,
    })])],
);
/// "Whenever you gain life, put a +1/+1 counter on this creature."
static PRIDEMATE: CardDef = vellum_card::definition::card(
    "Test Pridemate",
    &[CREATURE.abilities(&[Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&COUNTER_ON_THIS)])],
);
/// "Whenever an opponent gains life, put a +1/+1 counter on this creature."
static ENVIER: CardDef = vellum_card::definition::card(
    "Test Envier",
    &[CREATURE.abilities(&[Ability::triggered(
        &const { Trigger::gains_life(Players::EachOpponent) },
    )
    .effect(&COUNTER_ON_THIS)])],
);
/// "If a player drawing a card causes a triggered ability of a permanent you control to trigger,
/// that ability triggers an additional time."
static BRAIN: CardDef = vellum_card::definition::card(
    "Test Brain",
    &[CREATURE.abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::TriggersAgain {
            sources: TriggerSources::Permanents(Filter::Any),
            cause: TriggerCause::CardDrawn,
            spells: false,
            another: false,
        },
        when: When::AsUsual,
    })])],
);
/// "Whenever a player draws their second card each turn, put a +1/+1 counter on this creature."
static SCHOLAR: CardDef = vellum_card::definition::card(
    "Test Scholar",
    &[CREATURE.abilities(&[Ability::triggered(
        &const { Trigger::draws_nth(Players::EachPlayer, 2) },
    )
    .effect(&COUNTER_ON_THIS)])],
);
/// "You draw three cards."
static INSIGHT: CardDef = vellum_card::definition::card(
    "Test Insight",
    &[SORCERY.abilities(&[Ability::spell().effect(&draw(you(), 3))])],
);
/// "Each opponent draws three cards."
static GENEROSITY: CardDef = vellum_card::definition::card(
    "Test Generosity",
    &[SORCERY.abilities(&[Ability::spell().effect(&draw(each_opponent(), 3))])],
);
/// "You gain 1 life."
static BALM: CardDef = vellum_card::definition::card(
    "Test Balm",
    &[SORCERY.abilities(&[Ability::spell().effect(&gain_life(you(), 1))])],
);
/// "{T}: Choose target creature. For as long as this creature remains tapped, if a triggered
/// ability of that creature triggers, that ability triggers an additional time."
static GUEST: CardDef = vellum_card::definition::card(
    "Test Guest",
    &[CREATURE.abilities(&[Ability::activated(Cost::TAP)
        .targeting(&[TargetSpec::creature()])
        .effect(&Effect::ChangeRule {
            rule: &RuleChange {
                players: Players::You,
                what: Governed::TriggersAgain {
                    sources: TriggerSources::Object(target()),
                    cause: TriggerCause::Any,
                    spells: false,
                    another: false,
                },
                when: When::AsUsual,
            },
            duration: Duration::WhileSource(SourceBound::TAPPED),
        })])],
);
/// "If you haven't begun an extra turn this game, take an extra turn after this one. Otherwise,
/// you gain 5 life."
static SLINGSHOT: CardDef = vellum_card::definition::card(
    "Test Slingshot",
    &[SORCERY.abilities(&[Ability::spell().effect(&Effect::If {
        condition: Condition::Not(&Condition::BegunExtraTurnThisGame(Players::You)),
        then: &extra_turn(you()),
        otherwise: Some(&gain_life(you(), 5)),
    })])],
);

const FREE_CREATURE: Face = Face::EMPTY
    .cost(vellum_card::ManaCost::NONE)
    .types(Types::CREATURE)
    .power_toughness(1, 1);
/// "When this creature enters, put a +1/+1 counter on it."
static ENTERER: CardDef = vellum_card::definition::card(
    "Test Enterer",
    &[FREE_CREATURE.abilities(&[Ability::triggered(&Trigger::ENTERS).effect(&COUNTER_ON_THIS)])],
);
/// "When this creature dies, you gain 3 life."
static MARTYR: CardDef = vellum_card::definition::card(
    "Test Martyr",
    &[FREE_CREATURE.abilities(&[Ability::triggered(&Trigger::DIES).effect(&gain_life(you(), 3))])],
);
/// "All creatures get -1/-1 until end of turn."
static SHRIVEL: CardDef = vellum_card::definition::card(
    "Test Shrivel",
    &[SORCERY.abilities(&[Ability::spell().effect(&modify(
        permanents(creature()),
        &[Modification::ModifyPt(-1, -1)],
        Duration::EndOfTurn,
    ))])],
);
/// "If all permanents you control share a card type, you gain 5 life."
static CENSUS: CardDef = vellum_card::definition::card(
    "Test Census",
    &[SORCERY.abilities(&[Ability::spell().effect(&if_then(
        Condition::AllShareCardType(permanents(yours())),
        &gain_life(you(), 5),
    ))])],
);
static RELIC: CardDef =
    vellum_card::definition::card("Test Relic", &[Face::EMPTY.types(Types::ARTIFACT)]);
static GOLEM: CardDef = vellum_card::definition::card(
    "Test Golem",
    &[FREE_CREATURE.types(Types::ARTIFACT.union(Types::CREATURE))],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &DOCTOR,
    &PRIDEMATE,
    &ENVIER,
    &BALM,
    &GUEST,
    &SLINGSHOT,
    &ENTERER,
    &MARTYR,
    &SHRIVEL,
    &CENSUS,
    &RELIC,
    &GOLEM,
    &BRAIN,
    &SCHOLAR,
    &INSIGHT,
    &GENEROSITY,
]);
const DECK: &Decklist = &[
    (20, LAND.name),
    (2, DOCTOR.name),
    (2, PRIDEMATE.name),
    (2, ENVIER.name),
    (4, BALM.name),
    (2, GUEST.name),
    (4, SLINGSHOT.name),
    (2, ENTERER.name),
    (2, MARTYR.name),
    (2, SHRIVEL.name),
    (4, CENSUS.name),
    (2, RELIC.name),
    (2, GOLEM.name),
    (2, BRAIN.name),
    (2, SCHOLAR.name),
    (1, INSIGHT.name),
    (1, GENEROSITY.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn counters(g: &Game, slot: Slot) -> u64 {
    u64::from(g.s.counters_of(slot, CounterKind::PlusOne))
}

/// Both players pass until nothing is on the stack or waits to be put there, and no further, so
/// that it is still the main phase.
fn settle(g: &mut Game) {
    while !(g.s.stack().is_empty() && g.s.triggers().is_empty()) {
        g.current();
        g.choose(Choice(0));
    }
}

/// The starting player casts a card called `name`, which resolves with all that it triggers.
fn play(g: &mut Game, name: &str) {
    let spell = g.give(g.me, name, Zone::Hand);
    g.main(g.me);
    g.pick(cast(spell));
    settle(g);
}

/// The starting player activates the only ability of `source`, targeting `at`.
fn name_a_creature(g: &mut Game, source: Slot, at: Slot) {
    g.main(g.me);
    let d = g.current();
    let activate = (0..d.len())
        .filter_map(|i| d.candidates.option(Choice(i as u16)))
        .find(|opt| matches!(opt, Opt::Activate { slot, .. } if *slot == source))
        .expect("an ability to activate");
    g.pick(activate);
    g.pick_object(at);
    settle(g);
}

/// CR 603.2d: only the abilities of permanents its controller controls, and only where that
/// player's own life gain is the cause.
#[test]
fn gaining_life_has_your_abilities_trigger_once_more() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let mine = g.give(me, PRIDEMATE.name, Zone::Battlefield);
    let theirs = g.give(them, ENVIER.name, Zone::Battlefield);
    play(&mut g, BALM.name);
    assert_eq!((counters(&g, mine), counters(&g, theirs)), (1, 1));

    g.give(me, DOCTOR.name, Zone::Battlefield);
    play(&mut g, BALM.name);
    assert_eq!((counters(&g, mine), counters(&g, theirs)), (3, 2));

    // Two of them make it trigger three times.
    g.give(me, DOCTOR.name, Zone::Battlefield);
    play(&mut g, BALM.name);
    assert_eq!((counters(&g, mine), counters(&g, theirs)), (6, 3));
}

/// "If you gaining life causes": an opponent's life gain does not, whoever's ability it is.
#[test]
fn an_opponents_life_gain_is_not_yours() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    g.give(them, DOCTOR.name, Zone::Battlefield);
    let theirs = g.give(them, ENVIER.name, Zone::Battlefield);
    let mine = g.give(me, PRIDEMATE.name, Zone::Battlefield);
    play(&mut g, BALM.name);
    assert_eq!((counters(&g, mine), counters(&g, theirs)), (1, 1));
}

/// See CR 611.2b: the effect is about the creature chosen, whoever controls it, and ends as its
/// source untaps. Two sources add one each.
#[test]
fn a_named_creature_triggers_again_while_the_source_is_tapped() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let named = g.give(me, PRIDEMATE.name, Zone::Battlefield);
    let other = g.give(me, PRIDEMATE.name, Zone::Battlefield);
    let theirs = g.give(them, ENVIER.name, Zone::Battlefield);
    let guest = g.give(me, GUEST.name, Zone::Battlefield);
    let second = g.give(me, GUEST.name, Zone::Battlefield);

    name_a_creature(&mut g, guest, named);
    play(&mut g, BALM.name);
    assert_eq!((counters(&g, named), counters(&g, other)), (2, 1));

    name_a_creature(&mut g, second, named);
    play(&mut g, BALM.name);
    assert_eq!((counters(&g, named), counters(&g, other)), (5, 2));
    assert_eq!(counters(&g, theirs), 2, "nothing named it");

    g.s.board().set_tapped(guest, false);
    play(&mut g, BALM.name);
    assert_eq!((counters(&g, named), counters(&g, other)), (7, 3));

    g.s.move_object(&mut Sink::off(), second, Zone::Graveyard, Place::Top)
        .unwrap();
    play(&mut g, BALM.name);
    assert_eq!((counters(&g, named), counters(&g, other)), (8, 4));
}

/// CR 500.7: an extra turn that only waits has not begun, and one that began long ago still
/// counts, for the player who took it alone.
#[test]
fn an_extra_turn_counts_once_it_has_begun() {
    let mut g = game();
    assert!(g.t.can(Capability::BegunExtraTurn));
    let (me, them) = (g.me, g.them);
    let life = |g: &Game| g.s.player(me).life();
    let before = life(&g);
    play(&mut g, SLINGSHOT.name);
    play(&mut g, SLINGSHOT.name);
    assert_eq!(life(&g), before, "both spells gave a turn");
    assert!(!g.s.has_begun_extra_turn(me));

    assert_eq!(g.s.begin_turn(&g.t).unwrap(), me);
    assert!(g.s.has_begun_extra_turn(me) && !g.s.has_begun_extra_turn(them));
    play(&mut g, SLINGSHOT.name);
    assert_eq!(life(&g), before + 5);

    assert_eq!(g.s.begin_turn(&g.t).unwrap(), me, "the second extra turn");
    assert_eq!(g.s.begin_turn(&g.t).unwrap(), them);
    assert_eq!(g.s.begin_turn(&g.t).unwrap(), me);
    assert!(g.s.has_begun_extra_turn(me) && !g.s.has_begun_extra_turn(them));
}

/// An extra turn that is skipped never began (see CR 614.10a).
#[test]
fn a_skipped_extra_turn_never_began() {
    let mut g = game();
    let me = g.me;
    play(&mut g, SLINGSHOT.name);
    g.s.skip_turn();
    assert_eq!(g.s.begin_turn(&g.t).unwrap(), g.them);
    assert!(!g.s.has_begun_extra_turn(me));
}

/// An ability that something other than life gain caused triggers as often as ever.
#[test]
fn an_ability_that_life_gain_did_not_cause_triggers_once() {
    let mut g = game();
    let me = g.me;
    g.give(me, DOCTOR.name, Zone::Battlefield);
    play(&mut g, ENTERER.name);
    let entered = *(g.s.battlefield().iter())
        .find(|&&slot| g.s.definition_name(&g.t, slot) == ENTERER.name)
        .expect("it entered");
    assert_eq!(counters(&g, entered), 1);
}

/// CR 603.10a: an ability that triggers as the named creature dies looks back at the effect.
#[test]
fn a_named_creatures_dies_ability_triggers_again() {
    let mut g = game();
    let me = g.me;
    let martyr = g.give(me, MARTYR.name, Zone::Battlefield);
    let guest = g.give(me, GUEST.name, Zone::Battlefield);
    name_a_creature(&mut g, guest, martyr);
    let before = g.s.player(me).life();
    play(&mut g, SHRIVEL.name);
    // State-based actions put it into the graveyard before a player with a spell to cast acts.
    g.give(me, BALM.name, Zone::Hand);
    g.decide();
    settle(&mut g);
    assert_eq!(g.s.object(martyr).zone(), Zone::Graveyard);
    assert_eq!(g.s.player(me).life(), before + 6);
}

/// One type must be common to all of them: an artifact creature shares one with an artifact and
/// another with a creature, but the three share none. None or one always do.
#[test]
fn a_card_type_is_shared_by_all_or_by_none() {
    let mut g = game();
    let me = g.me;
    let gained = |g: &mut Game| {
        let before = g.s.player(me).life();
        play(g, CENSUS.name);
        g.s.player(me).life() - before
    };
    assert_eq!(gained(&mut g), 5, "no permanents");
    g.give(me, RELIC.name, Zone::Battlefield);
    assert_eq!(gained(&mut g), 5, "one permanent");
    g.give(me, GOLEM.name, Zone::Battlefield);
    assert_eq!(gained(&mut g), 5, "two artifacts");
    g.give(me, PRIDEMATE.name, Zone::Battlefield);
    assert_eq!(
        gained(&mut g),
        0,
        "an artifact, an artifact creature and a creature"
    );
}

/// CR 603.2d and CR 121.2: several cards drawn by one instruction hold one second card, whoever
/// draws them, and each permanent that says so adds one trigger to the abilities its controller has.
#[test]
fn a_draw_has_your_abilities_trigger_once_more_for_each_that_says_so() {
    for spell in [INSIGHT.name, GENEROSITY.name] {
        for brains in 0..3 {
            let mut g = game();
            let (me, them) = (g.me, g.them);
            let mine = g.give(me, SCHOLAR.name, Zone::Battlefield);
            let theirs = g.give(them, SCHOLAR.name, Zone::Battlefield);
            for _ in 0..brains {
                g.give(me, BRAIN.name, Zone::Battlefield);
            }
            play(&mut g, spell);
            assert_eq!((counters(&g, mine), counters(&g, theirs)), (1 + brains, 1));
        }
    }
}

/// An ability that life gain caused is not one that a draw caused, nor the other way round.
#[test]
fn a_draw_and_a_life_gain_are_different_causes() {
    let mut g = game();
    let me = g.me;
    let pridemate = g.give(me, PRIDEMATE.name, Zone::Battlefield);
    g.give(me, BRAIN.name, Zone::Battlefield);
    play(&mut g, BALM.name);
    assert_eq!(counters(&g, pridemate), 1);

    let mut g = game();
    let me = g.me;
    let scholar = g.give(me, SCHOLAR.name, Zone::Battlefield);
    g.give(me, DOCTOR.name, Zone::Battlefield);
    play(&mut g, INSIGHT.name);
    assert_eq!(counters(&g, scholar), 1);
}
