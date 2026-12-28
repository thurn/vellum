//! Teamwork ([CR 702.194a]): "As an additional cost to cast this spell, you may tap any number of
//! creatures you control with total power N or more." What may pay it beside a crew cost's rules
//! and the spell's mana, and "becomes tapped to pay a teamwork cost".
//!
//! [CR 702.194a]: https://yawgatog.com/resources/magic-rules/#R702194a

use vellum_card::prelude::*;
use vellum_card::{Castings, FaceIx, Subject};

use super::LAND;
use super::cast::{BEAR, Game};
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::zone::Place;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile, TurnStep};

/// A {0} sorcery with teamwork 2: "You gain 1 life. If it was cast using teamwork, you gain 5 life."
static RALLY: CardDef = card("Test Rally", &[spell(ManaCost::NONE, Keywords::NONE)]);

/// The same for {G}.
static GREEN_RALLY: CardDef = card("Test Green Rally", &[spell(mana("{G}"), Keywords::NONE)]);

/// The same for {1}, with convoke.
static SHARED_RALLY: CardDef = card(
    "Test Shared Rally",
    &[spell(mana("{1}"), Keywords::CONVOKE)],
);

const EFFECT: Effect = sequence(&[
    gain_life(Players::You, 1),
    if_then(
        Condition::Paid(CastingKind::Teamwork),
        &gain_life(Players::You, 5),
    ),
]);
const ABILITIES: &[Ability] = &[Ability::spell().effect(&EFFECT)];
const TWO: &[CastingOption] = &[CastingOption::Teamwork(2)];

const fn spell(cost: ManaCost, keywords: Keywords) -> Face {
    Face {
        types: Types::SORCERY,
        cost,
        keywords,
        casting: TWO,
        abilities: ABILITIES,
        has_mana_cost: true,
        ..Face::EMPTY
    }
}

/// "Whenever this creature becomes tapped to pay a teamwork cost, you gain 1 life."
static AGENT: CardDef = card(
    "Test Agent",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(2, 2)
        .abilities(&[
            Ability::triggered(&Trigger::tapped_for_teamwork(Subject::This))
                .effect(&gain_life(Players::You, 1)),
        ])],
);

static VEHICLE: CardDef = card(
    "Test Vehicle",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .power_toughness(3, 3)
        .abilities(&[Ability::crew(2)])],
);

static CUFFS: CardDef = card(
    "Test Cuffs",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&ATTACHED_CANT_CREW)])],
);

/// "This creature crews Vehicles as though its power were 2 greater."
static HELMSMAN: CardDef = card(
    "Test Helmsman",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[Ability::rule_change(&crews_with(
            Objects::This,
            CrewPower::PlusToCrew(2),
        ))])],
);

static WRETCH: CardDef = card(
    "Test Wretch",
    &[Face::EMPTY.types(Types::CREATURE).power_toughness(-1, 3)],
);

static DRUID: CardDef = card(
    "Test Druid",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(2, 2)
        .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &BEAR,
    &RALLY,
    &GREEN_RALLY,
    &SHARED_RALLY,
    &VEHICLE,
    &CUFFS,
    &HELMSMAN,
    &WRETCH,
    &DRUID,
]);
const DECK: &Decklist = &[
    (20, "Test Land"),
    (6, "Test Bear"),
    (2, "Test Rally"),
    (2, "Test Green Rally"),
    (2, "Test Shared Rally"),
    (2, "Test Vehicle"),
    (2, "Test Cuffs"),
    (2, "Test Helmsman"),
    (2, "Test Wretch"),
    (2, "Test Druid"),
];

/// The game with a creature that asks whether it was tapped for teamwork.
static WATCHED_CARDS: CardTable = CardTable::new(&[&LAND, &BEAR, &RALLY, &AGENT]);
const WATCHED_DECK: &Decklist = &[
    (30, "Test Land"),
    (4, "Test Bear"),
    (2, "Test Rally"),
    (4, "Test Agent"),
];

fn cast(slot: Slot, costs: Castings) -> Opt {
    Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs,
    }
}

const TEAMWORK: Castings = Castings::only(0);

fn offers(g: &mut Game, slot: Slot, costs: Castings) -> bool {
    let d = g.decide();
    (0..d.len()).any(|i| d.candidates.option(Choice::at(i)) == Some(cast(slot, costs)))
}

fn life(g: &Game) -> i64 {
    i64::from(g.s.player(g.me).life())
}

/// The game with `creatures` on the caster's battlefield and `rally` in their hand.
fn game(rally: &str, creatures: &[&str]) -> (Game, Slot, Vec<Slot>) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let creatures = (creatures.iter())
        .map(|name| g.give(me, name, Zone::Battlefield))
        .collect();
    let rally = g.give(me, rally, Zone::Hand);
    (g, rally, creatures)
}

#[test]
fn the_cost_is_optional_and_read_as_the_spell_resolves() {
    let (mut g, rally, creatures) = game("Test Rally", &["Test Bear"]);
    assert!(offers(&mut g, rally, Castings::NONE));
    g.pick(cast(rally, TEAMWORK));
    assert!(g.s.object(creatures[0]).is_tapped());
    g.pass_both();
    assert_eq!(life(&g), 26);

    let me = g.me;
    let other = g.give(me, "Test Rally", Zone::Hand);
    assert!(
        !offers(&mut g, other, TEAMWORK),
        "the only creature is tapped"
    );
    g.pick(cast(other, Castings::NONE));
    g.pass_both();
    assert_eq!(life(&g), 27);
}

/// What a card says of crewing is not said of teamwork.
#[test]
fn a_crew_rule_changes_nothing_for_teamwork() {
    let (mut g, rally, creatures) = game("Test Rally", &["Test Bear", "Test Cuffs"]);
    g.s.board().attach(creatures[1], creatures[0]);
    assert!(offers(&mut g, rally, TEAMWORK));

    let (mut g, rally, _) = game("Test Rally", &["Test Helmsman", "Test Vehicle"]);
    assert!(!offers(&mut g, rally, TEAMWORK));
}

#[test]
fn a_creature_with_negative_power_is_never_offered() {
    let (mut g, rally, creatures) = game(
        "Test Rally",
        &["Test Wretch", "Test Helmsman", "Test Helmsman"],
    );
    g.pick(cast(rally, TEAMWORK));
    let tapped: Vec<_> = (creatures.iter())
        .map(|&slot| g.s.object(slot).is_tapped())
        .collect();
    assert_eq!(tapped, [false, true, true]);
}

/// See CR 118.3: a creature tapped for the spell's mana can't be tapped for its teamwork cost too.
#[test]
fn a_creature_pays_the_mana_or_the_teamwork_cost() {
    let (mut g, rally, _) = game("Test Green Rally", &["Test Druid"]);
    assert!(offers(&mut g, rally, Castings::NONE));
    assert!(!offers(&mut g, rally, TEAMWORK));

    let (mut g, rally, creatures) = game("Test Green Rally", &["Test Druid", "Test Bear"]);
    assert!(offers(&mut g, rally, TEAMWORK));
    g.pick(cast(rally, TEAMWORK));
    assert!(creatures.iter().all(|&slot| g.s.object(slot).is_tapped()));
}

/// A creature that convokes the spell can't be tapped for its teamwork cost too.
#[test]
fn a_creature_convokes_the_spell_or_pays_its_teamwork_cost() {
    let (mut g, rally, _) = game("Test Shared Rally", &["Test Bear"]);
    assert!(offers(&mut g, rally, Castings::NONE));
    assert!(!offers(&mut g, rally, TEAMWORK));

    let (mut g, rally, creatures) = game("Test Shared Rally", &["Test Bear", "Test Helmsman"]);
    assert!(offers(&mut g, rally, TEAMWORK));
    g.pick(cast(rally, TEAMWORK));
    while g.current().kind != DecisionKind::Priority {
        g.choose(Choice::at(0));
    }
    assert!(creatures.iter().all(|&slot| g.s.object(slot).is_tapped()));
}

/// Only a card that asks which creatures were tapped makes a tap past the power matter.
#[test]
fn a_tap_past_the_power_is_offered_where_a_card_triggers_on_it() {
    let (mut g, rally, creatures) = game("Test Rally", &["Test Bear", "Test Helmsman"]);
    g.pick(cast(rally, TEAMWORK));
    g.pick_object(creatures[0]);
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert!(!g.s.object(creatures[1]).is_tapped());

    let mut g = Game::with(&WATCHED_CARDS, WATCHED_DECK, Profile::EXACT);
    let me = g.me;
    let bear = g.give(me, "Test Bear", Zone::Battlefield);
    let agents = [0; 2].map(|_| g.give(me, "Test Agent", Zone::Battlefield));
    let rally = g.give(me, "Test Rally", Zone::Hand);
    g.pick(cast(rally, TEAMWORK));
    g.pick_object(bear);
    assert_eq!(g.current().kind, DecisionKind::ChooseUpTo);
    g.pick(Opt::Object(agents[0]));
    // The last creature is alike, and may still be tapped or not.
    g.pick(Opt::Object(agents[1]));
    assert_eq!(g.s.stack().len(), 3, "each agent triggers above the spell");
    g.pass_both();
    g.pass_both();
    assert_eq!(life(&g), 22);
    g.pass_both();
    assert_eq!(life(&g), 28);
}

/// A {0} sorcery with teamwork 2 and "You may cast this spell as though it had flash if it's cast
/// using teamwork": "You gain 1 life."
static AMBUSH: CardDef = card(
    "Test Ambush",
    &[Face {
        casting: &[CastingOption::TeamworkFlash(2)],
        abilities: &[Ability::spell().effect(&gain_life(Players::You, 1))],
        ..spell(ManaCost::NONE, Keywords::NONE)
    }],
);

/// Test Ambush for {9}, which no game here has the mana for.
static DEAR_AMBUSH: CardDef = card(
    "Test Dear Ambush",
    &[Face {
        casting: &[CastingOption::TeamworkFlash(2)],
        ..spell(ManaCost::generic(9), Keywords::NONE)
    }],
);

/// "You may cast spells from your hand without paying their mana costs."
static LARGESSE: CardDef = card(
    "Test Largesse",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange::cast_without_paying(
            Players::You,
            Filter::Any,
            Some(Zone::Hand),
        ))])],
);

/// A {0} instant: "Copy target spell."
static ECHO: CardDef = card(
    "Test Echo",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&copy_spell(target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Whenever you cast a spell using teamwork, you gain 1 life."
static ASSISTANT: CardDef = card(
    "Test Assistant",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::triggered(&Trigger::casts_using_teamwork(
            Players::You,
            Filter::Any,
        ))
        .effect(&gain_life(Players::You, 1))])],
);

const fn timing_rule(players: Players, when: When) -> RuleChange {
    RuleChange {
        players,
        what: Governed::CastSpells(Filter::Any),
        when,
    }
}

/// "You may cast spells as though they had flash."
static ORRERY: CardDef = card(
    "Test Orrery",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&timing_rule(
            Players::You,
            When::AsInstant,
        ))])],
);

/// "Players can cast spells only any time they could cast a sorcery."
static ORDER: CardDef = card(
    "Test Order",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&timing_rule(
            Players::EachPlayer,
            When::OnlyAsSorcery,
        ))])],
);

static FLASH_CARDS: CardTable = CardTable::new(&[
    &LAND,
    &BEAR,
    &HELMSMAN,
    &AMBUSH,
    &RALLY,
    &ECHO,
    &ASSISTANT,
    &ORRERY,
    &ORDER,
    &DEAR_AMBUSH,
    &LARGESSE,
]);
const FLASH_DECK: &Decklist = &[
    (30, "Test Land"),
    (4, "Test Bear"),
    (2, "Test Helmsman"),
    (2, "Test Ambush"),
    (2, "Test Rally"),
    (1, "Test Echo"),
    (3, "Test Assistant"),
    (1, "Test Orrery"),
    (1, "Test Order"),
    (1, "Test Dear Ambush"),
    (1, "Test Largesse"),
];

/// A game with these permanents of the caster's and Test Ambush in their hand.
fn ambush_game(permanents: &[&str]) -> (Game, Slot, Vec<Slot>) {
    let mut g = Game::with(&FLASH_CARDS, FLASH_DECK, Profile::EXACT);
    let me = g.me;
    let permanents = (permanents.iter())
        .map(|name| g.give(me, name, Zone::Battlefield))
        .collect();
    let ambush = g.give(me, "Test Ambush", Zone::Hand);
    (g, ambush, permanents)
}

/// Gives the caster priority in the other player's beginning of combat.
fn their_turn(g: &mut Game) {
    g.at(g.them, TurnStep::BeginningOfCombat);
    g.s.board().set_priority(g.me);
}

/// Whether the open decision offers the cast, without passing on from one that offers nothing.
fn offered_now(g: &mut Game, slot: Slot, costs: Castings) -> bool {
    let d = g.current();
    (0..d.len()).any(|i| d.candidates.option(Choice::at(i)) == Some(cast(slot, costs)))
}

/// Whether the spell may be cast now without teamwork, and whether it may be with it.
fn ways(g: &mut Game, slot: Slot) -> (bool, bool) {
    (
        offered_now(g, slot, Castings::NONE),
        offered_now(g, slot, TEAMWORK),
    )
}

/// See CR 601.3c. The cost is optional while a sorcery could be cast, and has to be paid at any
/// other time, which takes creatures with the whole power.
#[test]
fn flash_for_teamwork_needs_the_cost_outside_sorcery_timing() {
    for (creatures, payable) in [
        (&["Test Bear"][..], true),
        (&["Test Helmsman", "Test Helmsman"], true),
        (&["Test Bear", "Test Bear"], true),
        (&["Test Helmsman"], false),
        (&[], false),
    ] {
        let (mut g, ambush, _) = ambush_game(creatures);
        assert_eq!(ways(&mut g, ambush), (true, payable), "{creatures:?}");
        their_turn(&mut g);
        assert_eq!(ways(&mut g, ambush), (false, payable), "{creatures:?}");
    }

    let (mut g, ambush, creatures) = ambush_game(&["Test Bear"]);
    their_turn(&mut g);
    g.pick(cast(ambush, TEAMWORK));
    assert!(g.s.object(creatures[0]).is_tapped());
    let before = life(&g);
    g.pass_both();
    assert_eq!(life(&g), before + 1);
}

/// The caster's own main phase is no time for a sorcery while a spell is on the stack.
#[test]
fn flash_for_teamwork_is_needed_in_response_to_a_spell() {
    let (mut g, ambush, _) = ambush_game(&["Test Bear"]);
    let rally = g.give(g.me, "Test Rally", Zone::Hand);
    g.pick(cast(rally, Castings::NONE));
    assert_eq!(ways(&mut g, ambush), (false, true));
}

/// A spell that something else gives flash may still use teamwork, which it does not need, and one
/// that only a sorcery's timing allows can't be cast for it.
#[test]
fn other_rules_on_timing_apply_to_flash_for_teamwork() {
    let (mut g, ambush, _) = ambush_game(&["Test Bear", "Test Orrery"]);
    their_turn(&mut g);
    assert_eq!(ways(&mut g, ambush), (true, true));

    let (mut g, ambush, _) = ambush_game(&["Test Bear", "Test Order"]);
    assert_eq!(ways(&mut g, ambush), (true, true));
    their_turn(&mut g);
    assert_eq!(ways(&mut g, ambush), (false, false));
}

/// Not paying the mana cost gives a spell no flash, and its teamwork cost is still paid
/// (see CR 118.9d).
#[test]
fn a_free_spell_still_pays_for_flash_with_teamwork() {
    let (mut g, _, _) = ambush_game(&["Test Bear", "Test Largesse"]);
    let dear = g.give(g.me, "Test Dear Ambush", Zone::Hand);
    let free = |g: &mut Game| {
        let ways = [Castings::NONE, TEAMWORK].map(Castings::with_free);
        ways.map(|costs| offered_now(g, dear, costs))
    };
    assert_eq!(free(&mut g), [true, true]);
    their_turn(&mut g);
    assert_eq!(free(&mut g), [false, true]);
}

/// Each of the caster's own abilities triggers above the spell, and none does for a spell cast
/// without teamwork or for a copy of one cast with it (see CR 707.10).
#[test]
fn casting_a_spell_using_teamwork_triggers_for_its_caster_alone() {
    let (mut g, ambush, _) = ambush_game(&["Test Bear", "Test Assistant", "Test Assistant"]);
    let (me, them) = (g.me, g.them);
    g.give(them, "Test Assistant", Zone::Battlefield);
    let echo = g.give(me, "Test Echo", Zone::Hand);
    let rally = g.give(me, "Test Rally", Zone::Hand);

    g.pick(cast(rally, Castings::NONE));
    assert_eq!(g.s.stack().len(), 1);
    g.pass_both();
    assert_eq!(life(&g), 21);

    g.pick(cast(ambush, TEAMWORK));
    assert_eq!(g.s.stack().len(), 3);
    g.pass_both();
    g.pass_both();
    assert_eq!(life(&g), 23);

    g.pick(cast(echo, Castings::NONE));
    g.pass_both();
    assert_eq!(g.s.stack().len(), 2, "the copy triggers nothing");
    g.pass_both();
    g.pass_both();
    assert_eq!(life(&g), 25);
    assert_eq!(i64::from(g.s.player(them).life()), 20);
}

/// The ability is its controller's as the spell is cast, and resolves after its source has left.
#[test]
fn a_teamwork_cast_trigger_follows_control_and_outlasts_its_source() {
    let (mut g, ambush, permanents) = ambush_game(&["Test Bear", "Test Assistant"]);
    let (them, assistant) = (g.them, permanents[1]);
    g.s.board().set_controller(assistant, them);
    g.pick(cast(ambush, TEAMWORK));
    assert_eq!(g.s.stack().len(), 1, "the other player cast nothing");

    let (mut g, ambush, permanents) = ambush_game(&["Test Bear", "Test Assistant"]);
    g.pick(cast(ambush, TEAMWORK));
    assert_eq!(g.s.stack().len(), 2);
    g.s.move_object(
        &mut crate::facade::replacement::event::Sink::off(),
        permanents[1],
        Zone::Graveyard,
        Place::Top,
    )
    .unwrap();
    g.pass_both();
    assert_eq!(life(&g), 21);
}
