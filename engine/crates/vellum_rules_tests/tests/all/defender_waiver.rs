//! "Can attack as though it didn't have defender" ([`vellum_card::Governed::AttackDespiteDefender`],
//! `RuleKind::IgnoresDefender`): conditional static waivers (Drowsing Tyrannodon), one-shot
//! waivers (Wall of One Thousand Cuts), global waivers (High Alert), interaction with "can't
//! attack" (CR 101.2), and blocking without a waiver.

use vellum_card::phrases::{attack_despite_defender, creature_you_control};
use vellum_card::prelude::power_at_least;
use vellum_card::{
    Amount, Comparison, Condition, CounterKind, Duration as CardDuration, Effect, Governed,
    RuleChange, When, mana,
};

use super::cast::Game;
use super::events::with_game;
use crate::facade::card::{
    Ability, CardDef, Colors, Cost, Face, Keywords, Objects, Players, Types,
};
use crate::facade::combat::{attack_refusal, can_block};
use crate::facade::continuous::{self, combat_rules, layers};
use crate::facade::decision::Refusal;
use crate::facade::filter::Filter;
use crate::facade::ids::Slot;
use crate::facade::reference::verify_all_paths;
use crate::facade::replacement::event::Sink;
use crate::facade::state::{Duration, TurnStep, Zone};
use crate::facade::zone::Place;
use crate::facade::{CardTable, Decklist, Opt, Profile, observe};

macro_rules! creature {
    ($name:expr, $power:expr, $toughness:expr, $keywords:expr, $abilities:expr $(,)?) => {
        vellum_card::definition::card(
            $name,
            &[Face {
                types: Types::CREATURE,
                colors: Colors::GREEN,
                power: Some($power),
                toughness: Some($toughness),
                keywords: $keywords,
                abilities: $abilities,
                has_mana_cost: true,
                ..Face::EMPTY
            }],
        )
    };
}

static POWER_FOUR_CREATURE: Condition = Condition::Compare(
    Amount::Count(&Objects::All {
        zone: Zone::Battlefield,
        filter: Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            power_at_least(4),
        ]),
    }),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

static WAIVE_SELF: RuleChange = attack_despite_defender(Objects::This);
static WAIVE_YOURS: RuleChange = attack_despite_defender(Objects::All {
    zone: Zone::Battlefield,
    filter: creature_you_control(),
});
static CANT_ATTACK_SELF: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::Attack {
        attackers: Objects::This,
        unless_defender_controls: None,
    },
    when: When::Never,
};

/// Drowsing Tyrannodon's conditional static waiver on a 3/3 defender.
static TYRANNODON: CardDef = creature!(
    "Test Tyrannodon",
    3,
    3,
    Keywords::DEFENDER,
    &[Ability::rule_change(&WAIVE_SELF).only_if(&POWER_FOUR_CREATURE)],
);

/// Wall of One Thousand Cuts' activated one-shot waiver on a 3/5 defender with flying.
static CUTS_WALL: CardDef = creature!(
    "Test Cuts Wall",
    3,
    5,
    Keywords::DEFENDER.union(Keywords::FLYING),
    &[
        Ability::activated(Cost::mana(mana("{W}"))).effect(&Effect::ChangeRule {
            rule: &WAIVE_SELF,
            duration: CardDuration::EndOfTurn,
        }),
    ],
);

/// A plain 0/4 defender with no waiver.
static PLAIN_WALL: CardDef = creature!("Test Plain Wall", 0, 4, Keywords::DEFENDER, &[]);

/// A 4/4 vanilla creature that turns on `TYRANNODON`'s condition.
static BEAST: CardDef = creature!("Test Beast", 4, 4, Keywords::NONE, &[]);

/// A 2/2 vanilla attacker/blocker.
static BEAR: CardDef = creature!("Test Bear", 2, 2, Keywords::NONE, &[]);

/// High Alert's global defender waiver for creatures you control.
static GLOBAL_WAIVER: CardDef = vellum_card::definition::card(
    "Test High Alert",
    &[Face {
        types: Types::ENCHANTMENT,
        colors: Colors::WHITE.union(Colors::BLUE),
        abilities: &[Ability::rule_change(&WAIVE_YOURS)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A defender that also has "This creature can't attack." (CR 101.2).
static FORBIDDEN_TYRANNODON: CardDef = creature!(
    "Test Forbidden Tyrannodon",
    3,
    3,
    Keywords::DEFENDER,
    &[
        Ability::rule_change(&WAIVE_SELF).only_if(&POWER_FOUR_CREATURE),
        Ability::rule_change(&CANT_ATTACK_SELF),
    ],
);

static CARDS: CardTable = CardTable::new(&[
    &TYRANNODON,
    &CUTS_WALL,
    &PLAIN_WALL,
    &BEAST,
    &BEAR,
    &GLOBAL_WAIVER,
    &FORBIDDEN_TYRANNODON,
]);

const DECK: &Decklist = &[
    (2, "Test Tyrannodon"),
    (2, "Test Cuts Wall"),
    (2, "Test Plain Wall"),
    (2, "Test Beast"),
    (2, "Test Bear"),
    (1, "Test High Alert"),
    (1, "Test Forbidden Tyrannodon"),
];

fn refresh(g: &mut Game) {
    layers::refresh(&mut g.s, &g.t, &mut Sink::off()).unwrap();
}

fn board(mine: &[&str], theirs: &[&str]) -> (Game, Vec<Slot>, Vec<Slot>) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let them = g.them;
    let my_slots = mine
        .iter()
        .map(|&name| g.give(me, name, Zone::Battlefield))
        .collect();
    let their_slots = theirs
        .iter()
        .map(|&name| g.give(them, name, Zone::Battlefield))
        .collect();
    refresh(&mut g);
    (g, my_slots, their_slots)
}

fn enter_declare_attackers(g: &mut Game) {
    g.at(g.me, TurnStep::BeginningOfCombat);
    let _ = g.decide();
}

#[test]
fn tyrannodon_alone_cannot_attack() {
    let (mut g, mine, _) = board(&[TYRANNODON.name, BEAR.name], &[]);
    let tyrannodon = mine[0];
    assert!(combat_rules::defender_stops(&g.s, &g.t, tyrannodon));
    let obs = observe(&g.s, &g.t, &mut g.x, g.me);
    assert_eq!(
        attack_refusal(obs, &g.t, tyrannodon),
        Some(Refusal::CantAttack)
    );
    enter_declare_attackers(&mut g);
    assert_eq!(g.s.turn().step(), TurnStep::DeclareAttackers);
    verify_all_paths(&g.s, &g.t);
}

#[test]
fn tyrannodon_with_power_four_creature_attacks_and_stays_attacking_if_it_dies() {
    let (mut g, mine, _) = board(&[TYRANNODON.name, BEAST.name], &[]);
    let (tyrannodon, beast) = (mine[0], mine[1]);

    assert!(!combat_rules::defender_stops(&g.s, &g.t, tyrannodon));
    let obs = observe(&g.s, &g.t, &mut g.x, g.me);
    assert_eq!(attack_refusal(obs, &g.t, tyrannodon), None);

    enter_declare_attackers(&mut g);
    verify_all_paths(&g.s, &g.t);

    // Declare Tyrannodon as an attacker, then finish declaring attackers.
    g.pick(Opt::Attack {
        slot: tyrannodon,
        band: None,
    });
    g.pick(Opt::Done);
    assert!(g.s.object(tyrannodon).is_attacking());

    // The 4-power creature dies after attackers are declared: Tyrannodon stays attacking.
    g.s.move_object(&mut Sink::off(), beast, Zone::Graveyard, Place::Top)
        .unwrap();
    refresh(&mut g);
    assert!(combat_rules::defender_stops(&g.s, &g.t, tyrannodon));
    assert!(g.s.object(tyrannodon).is_attacking());
}

#[test]
fn tyrannodon_pumped_to_power_four_enables_itself() {
    let (mut g, mine, _) = board(&[TYRANNODON.name], &[]);
    let tyrannodon = mine[0];
    assert!(combat_rules::defender_stops(&g.s, &g.t, tyrannodon));

    let current = g.s.current(g.s.object_ref(tyrannodon)).unwrap();
    g.s.add_counters(current, CounterKind::PlusOne, 1, true)
        .unwrap();
    refresh(&mut g);

    assert_eq!(g.s.power(&g.t, tyrannodon), 4);
    assert!(!combat_rules::defender_stops(&g.s, &g.t, tyrannodon));
    enter_declare_attackers(&mut g);
    assert_eq!(g.s.turn().step(), TurnStep::DeclareAttackers);
    verify_all_paths(&g.s, &g.t);
}

#[test]
fn cant_attack_still_wins_over_defender_waiver() {
    let (mut g, mine, _) = board(&[FORBIDDEN_TYRANNODON.name, BEAST.name], &[]);
    let forbidden = mine[0];
    // Defender itself is waived, but CR 101.2's "can't attack" restriction still stops it.
    assert!(!combat_rules::defender_stops(&g.s, &g.t, forbidden));
    let obs = observe(&g.s, &g.t, &mut g.x, g.me);
    assert_eq!(
        attack_refusal(obs, &g.t, forbidden),
        Some(Refusal::CantAttack)
    );
    enter_declare_attackers(&mut g);
    verify_all_paths(&g.s, &g.t);
}

#[test]
fn one_shot_waiver_lasts_only_until_end_of_turn() {
    let (mut g, mine, _) = board(&[CUTS_WALL.name], &[]);
    let wall = mine[0];
    assert!(combat_rules::defender_stops(&g.s, &g.t, wall));

    let permanent = g.s.permanent_at(wall).unwrap();
    let (t, s, x) = (&g.t, &mut g.s, &mut g.x);
    with_game(t, s, x, wall, |game, resolution| {
        continuous::change_rule_about(
            game,
            resolution,
            &WAIVE_SELF,
            permanent,
            Duration::EndOfTurn,
        )
        .unwrap();
    });
    refresh(&mut g);
    assert!(!combat_rules::defender_stops(&g.s, &g.t, wall));
    enter_declare_attackers(&mut g);
    assert_eq!(g.s.turn().step(), TurnStep::DeclareAttackers);
    verify_all_paths(&g.s, &g.t);

    // End the turn: the waiver expires in cleanup.
    g.s.expire(Duration::EndOfTurn);
    refresh(&mut g);
    assert!(combat_rules::defender_stops(&g.s, &g.t, wall));
}

#[test]
fn global_waiver_applies_to_creatures_you_control_only() {
    let (mut g, mine, theirs) = board(&[PLAIN_WALL.name, GLOBAL_WAIVER.name], &[PLAIN_WALL.name]);
    let my_wall = mine[0];
    let their_wall = theirs[0];
    assert!(!combat_rules::defender_stops(&g.s, &g.t, my_wall));
    assert!(combat_rules::defender_stops(&g.s, &g.t, their_wall));
    enter_declare_attackers(&mut g);
    assert_eq!(g.s.turn().step(), TurnStep::DeclareAttackers);
    verify_all_paths(&g.s, &g.t);
}

#[test]
fn defender_without_waiver_still_blocks_normally() {
    let (mut g, mine, theirs) = board(&[BEAR.name], &[PLAIN_WALL.name]);
    let bear = mine[0];
    let wall = theirs[0];
    assert!(combat_rules::defender_stops(&g.s, &g.t, wall));
    enter_declare_attackers(&mut g);
    g.pick(Opt::Attack {
        slot: bear,
        band: None,
    });
    assert!(can_block(&g.s, &g.t, wall, bear));
}

#[test]
fn render_defender_waiver_forms() {
    let tyrannodon = vellum_card::render::render_face(&TYRANNODON, vellum_card::FaceIx::FRONT);
    assert!(
        tyrannodon.contains(
            "As long as you control a creature with power 4 or greater, \
             this creature can attack as though it didn't have defender."
        ),
        "got:\n{tyrannodon}"
    );
    let cuts = vellum_card::render::render_face(&CUTS_WALL, vellum_card::FaceIx::FRONT);
    assert!(
        cuts.contains("{W}: This creature can attack this turn as though it didn't have defender."),
        "got:\n{cuts}"
    );
    let alert = vellum_card::render::render_face(&GLOBAL_WAIVER, vellum_card::FaceIx::FRONT);
    assert!(
        alert.contains("Each creature you control can attack as though it didn't have defender."),
        "got:\n{alert}"
    );
}
