//! Combat damage assigned by toughness, not at all, or as though the creature weren't blocked
//! ([`Governed::AssignsCombatDamage`]), with test-only creatures: Doran's "each creature",
//! Belligerent Brontodon's "each creature you control", Rhox's choice in each damage step, and
//! Ophidian's "this turn" (see CR 510.1a, CR 510.1b, CR 510.1c).

use vellum_card::phrases::{assigns_combat_damage, creature_you_control};
use vellum_card::{Assigns, Colors, LayerSpec, Modification, Protection};

use super::{DecisionKind, Game, Opt, Slot, options};
use crate::facade::GameTable;
use crate::facade::card::{Ability, CardDef, Face, Keywords, Objects, Purpose, RuleChange, Types};
use crate::facade::combat::assigned;
use crate::facade::continuous;
use crate::facade::replacement::event::Sink;
use crate::facade::state::{Duration, Zone};
use crate::facade::{CardTable, Decklist};
use vellum_kernel::format::Format;

/// A green creature card of the test pool.
macro_rules! creature {
    ($name:ident, $text:literal, $power:literal / $toughness:literal, $keywords:expr, $abilities:expr) => {
        static $name: CardDef = CardDef {
            name: $text,
            shape: vellum_card::definition::Shape::Single,
            faces: &[Face {
                types: Types::CREATURE,
                colors: Colors::GREEN,
                power: Some($power),
                toughness: Some($toughness),
                keywords: $keywords,
                abilities: $abilities,
                has_mana_cost: true,
                ..Face::EMPTY
            }],
            tokens: &[],
        };
    };
}

/// "Each creature assigns combat damage equal to its toughness rather than its power."
static EACH_BY_TOUGHNESS: RuleChange = assigns_combat_damage(
    Objects::All {
        zone: Zone::Battlefield,
        filter: crate::facade::filter::Filter::Types(Types::CREATURE),
    },
    Assigns::Toughness,
);
/// "Each creature you control assigns combat damage equal to its toughness rather than its
/// power."
static YOURS_BY_TOUGHNESS: RuleChange = assigns_combat_damage(
    Objects::All {
        zone: Zone::Battlefield,
        filter: creature_you_control(),
    },
    Assigns::Toughness,
);
/// "You may have this creature assign its combat damage as though it weren't blocked."
static AS_THOUGH_UNBLOCKED: RuleChange =
    assigns_combat_damage(Objects::This, Assigns::AsThoughUnblocked);
/// "This creature assigns no combat damage."
static ASSIGNS_NOTHING: RuleChange = assigns_combat_damage(Objects::This, Assigns::Nothing);

creature!(
    DORAN,
    "Test Doran",
    0 / 5,
    Keywords::NONE,
    &[Ability::rule_change(&EACH_BY_TOUGHNESS)]
);
creature!(
    BRONTODON,
    "Test Brontodon",
    4 / 6,
    Keywords::NONE,
    &[Ability::rule_change(&YOURS_BY_TOUGHNESS)]
);
creature!(
    RHOX,
    "Test Rhox",
    5 / 5,
    Keywords::NONE,
    &[Ability::rule_change(&AS_THOUGH_UNBLOCKED)]
);
creature!(
    STRIKING_RHOX,
    "Test Striking Rhox",
    5 / 5,
    Keywords::FIRST_STRIKE,
    &[Ability::rule_change(&AS_THOUGH_UNBLOCKED)]
);
creature!(
    SLUG,
    "Test Slug",
    2 / 4,
    Keywords::NONE,
    &[Ability::rule_change(&ASSIGNS_NOTHING)]
);
/// "If this creature's power is negative, it assigns combat damage as though its power were
/// positive."
static AS_THOUGH_POSITIVE: RuleChange =
    assigns_combat_damage(Objects::This, Assigns::PositivePower);
creature!(
    ANOMALY,
    "Test Anomaly",
    -4 / 5,
    Keywords::NONE,
    &[Ability::rule_change(&AS_THOUGH_POSITIVE)]
);
creature!(
    CALM_ANOMALY,
    "Test Calm Anomaly",
    3 / 5,
    Keywords::NONE,
    &[Ability::rule_change(&AS_THOUGH_POSITIVE)]
);
creature!(WISP, "Test Wisp", -3 / 5, Keywords::NONE, &[]);
creature!(BEAR, "Bear", 2 / 2, Keywords::NONE, &[]);
creature!(WALL, "Test Wall", 1 / 4, Keywords::NONE, &[]);
creature!(ASP, "Test Asp", 0 / 2, Keywords::DEATHTOUCH, &[]);
creature!(GIANT, "Test Giant", 4 / 4, Keywords::NONE, &[]);
creature!(TRAMPLER, "Test Trampler", 1 / 5, Keywords::TRAMPLE, &[]);
creature!(STRIKER, "Test Striker", 1 / 3, Keywords::FIRST_STRIKE, &[]);
creature!(BANDER, "Test Bander", 1 / 1, Keywords::BANDING, &[]);

/// A 2/2 with protection from green, as White Knight has from black.
static WARD: CardDef = CardDef {
    name: "Test Ward",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        colors: Colors::WHITE,
        power: Some(2),
        toughness: Some(2),
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::GREEN,
            ))],
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static CARDS: CardTable = CardTable::new(&[
    &DORAN,
    &BRONTODON,
    &RHOX,
    &STRIKING_RHOX,
    &SLUG,
    &BEAR,
    &WALL,
    &ASP,
    &GIANT,
    &TRAMPLER,
    &STRIKER,
    &BANDER,
    &WARD,
    &ANOMALY,
    &CALM_ANOMALY,
    &WISP,
]);

const DECK: &Decklist = &[
    (2, "Test Doran"),
    (2, "Test Brontodon"),
    (2, "Test Rhox"),
    (2, "Test Striking Rhox"),
    (2, "Test Slug"),
    (4, "Bear"),
    (2, "Test Wall"),
    (2, "Test Asp"),
    (2, "Test Giant"),
    (2, "Test Trampler"),
    (2, "Test Striker"),
    (2, "Test Bander"),
    (2, "Test Ward"),
    (2, "Test Anomaly"),
    (2, "Test Calm Anomaly"),
    (2, "Test Wisp"),
];

fn refresh(g: &mut Game) {
    continuous::layers::refresh(&mut g.s, &g.t, &mut Sink::off()).unwrap();
}

fn game() -> Game {
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [DECK, DECK]).unwrap();
    Game::with_table(t, 1)
}

/// The attacking player's `attacker` attacks alone, blocked by the defending player's
/// `blockers` alone.
fn attack_into(g: &mut Game, attacker: Slot, blockers: &[Slot]) {
    g.pass_to_combat();
    g.pick(DecisionKind::Attacker, Opt::attack(attacker));
    done_if_asked(g, DecisionKind::Attacker);
    for &blocker in blockers {
        g.pick(DecisionKind::Blocker, Opt::Block(blocker));
    }
    done_if_asked(g, DecisionKind::Blocker);
}

/// Ends a declaration that offers more creatures.
fn done_if_asked(g: &mut Game, kind: DecisionKind) {
    if g.decide().kind == kind {
        g.pick(kind, Opt::Done);
    }
}

/// The question whether `rhox` assigns as though unblocked, asked of the attacker.
fn asked_as_though_unblocked(g: &mut Game, rhox: Slot) {
    let attacker = g.attacker;
    asked_of(g, rhox, attacker);
}

fn asked_of(g: &mut Game, rhox: Slot, player: crate::facade::ids::Seat) {
    let d = g.expect(DecisionKind::YesNo);
    assert_eq!(
        (d.prompt.purpose, d.player, d.about.sole()),
        (Purpose::AssignAsUnblocked, player, Some(rhox))
    );
}

/// Doran's ruling: a creature's power doesn't change, and each creature, Doran too, assigns
/// its toughness.
#[test]
fn each_creature_assigns_its_toughness_and_keeps_its_power() {
    let mut g = game();
    let (a, d) = (g.attacker, g.defender());
    let doran = g.put(a, "Test Doran");
    let wall = g.put(d, "Test Wall");
    refresh(&mut g);
    assert_eq!(g.s.power(&g.t, doran), 0);
    assert_eq!(assigned(&g.s, &g.t, doran), 5);
    assert_eq!(assigned(&g.s, &g.t, wall), 4);
    attack_into(&mut g, doran, &[]);
    g.finish_combat();
    assert_eq!(g.life(d), 15);
}

/// "Assigns no combat damage" wins over "equal to its toughness".
#[test]
fn nothing_wins_over_toughness() {
    let mut g = game();
    let a = g.attacker;
    g.put(a, "Test Doran");
    let slug = g.put(a, "Test Slug");
    refresh(&mut g);
    assert_eq!(assigned(&g.s, &g.t, slug), 0);
}

/// "As though its power were positive": -4 assigns 4 and stays -4, 3 assigns 3, and another creature
/// with negative power assigns none (CR 510.1a).
#[test]
fn a_negative_power_assigned_as_though_positive() {
    let mut g = game();
    let (a, d) = (g.attacker, g.defender());
    let anomaly = g.put(a, "Test Anomaly");
    let calm = g.put(a, "Test Calm Anomaly");
    let wisp = g.put(a, "Test Wisp");
    refresh(&mut g);
    assert_eq!(g.s.power(&g.t, anomaly), -4);
    assert_eq!(assigned(&g.s, &g.t, anomaly), 4);
    assert_eq!(assigned(&g.s, &g.t, calm), 3);
    assert_eq!(assigned(&g.s, &g.t, wisp), 0);
    attack_into(&mut g, anomaly, &[]);
    g.finish_combat();
    assert_eq!(g.life(d), 16);
}

/// Loot, the Anomaly's ruling: "use his toughness to determine how much combat damage to assign,
/// even if he also has negative power."
#[test]
fn toughness_wins_over_a_negative_power_as_though_positive() {
    let mut g = game();
    let a = g.attacker;
    let anomaly = g.put(a, "Test Anomaly");
    g.put(a, "Test Doran");
    refresh(&mut g);
    assert_eq!(assigned(&g.s, &g.t, anomaly), 5);
}

/// Belligerent Brontodon's "each creature you control": the opponent's creatures use power.
#[test]
fn only_your_creatures_assign_their_toughness() {
    let mut g = game();
    let (a, d) = (g.attacker, g.defender());
    g.put(a, "Test Brontodon");
    let mine = g.put(a, "Test Wall");
    let theirs = g.put(d, "Test Wall");
    refresh(&mut g);
    assert_eq!(assigned(&g.s, &g.t, mine), 4);
    assert_eq!(assigned(&g.s, &g.t, theirs), 1);
}

/// Rhox's controller says no: its damage is divided among its two blockers as usual.
#[test]
fn a_rhox_that_says_no_divides_its_damage_among_its_blockers() {
    let mut g = game();
    let (a, d) = (g.attacker, g.defender());
    let rhox = g.put(a, "Test Rhox");
    let bears = [g.put(d, "Bear"), g.put(d, "Bear")];
    attack_into(&mut g, rhox, &bears);
    asked_as_though_unblocked(&mut g, rhox);
    g.pick(DecisionKind::YesNo, Opt::No);
    // Five damage kills both: interchangeable, the two are offered as one.
    let division = g.expect(DecisionKind::DamageDivision);
    assert_eq!(division.player, a);
    while g.decide().kind == DecisionKind::DamageDivision {
        let lethal = options(&g.decide())
            .into_iter()
            .find(|opt| matches!(opt, Opt::Lethal(_)))
            .unwrap_or(Opt::Done);
        g.pick(DecisionKind::DamageDivision, lethal);
    }
    g.finish_combat();
    assert_eq!(g.life(d), 20);
    assert!(bears.iter().all(|&bear| !g.on_battlefield(bear)));
}

/// Rhox's controller says yes: all of its damage goes to the player, and the blocker, though
/// it has protection from green, still blocks it and deals it damage (Rhox's ruling).
#[test]
fn a_rhox_that_says_yes_deals_its_damage_to_the_player_past_protection() {
    let mut g = game();
    let (a, d) = (g.attacker, g.defender());
    let rhox = g.put(a, "Test Rhox");
    let ward = g.put(d, "Test Ward");
    attack_into(&mut g, rhox, &[ward]);
    asked_as_though_unblocked(&mut g, rhox);
    g.pick(DecisionKind::YesNo, Opt::Yes);
    g.finish_combat();
    assert_eq!(g.life(d), 15);
    assert!(g.on_battlefield(ward));
    assert_eq!(g.s.object(ward).damage(), 0);
    assert_eq!(g.s.object(rhox).damage(), 2);
}

/// A Rhox with first strike assigns only in the first-strike damage step, and is asked there
/// alone.
#[test]
fn a_first_striking_rhox_is_asked_in_the_first_strike_step_only() {
    let mut g = game();
    let (a, d) = (g.attacker, g.defender());
    let rhox = g.put(a, "Test Striking Rhox");
    let striker = g.put(d, "Test Striker");
    attack_into(&mut g, rhox, &[striker]);
    asked_as_though_unblocked(&mut g, rhox);
    g.pick(DecisionKind::YesNo, Opt::Yes);
    // `finish_combat` expects the postcombat main phase next, not a second question.
    g.finish_combat();
    assert_eq!(g.life(d), 15);
    assert!(g.on_battlefield(striker));
}

/// Damage assigned by toughness with deathtouch kills the creature dealt it, where a 0-power
/// creature would assign none.
#[test]
fn deathtouch_with_toughness_assignment_kills() {
    let mut g = game();
    let (a, d) = (g.attacker, g.defender());
    g.put(a, "Test Doran");
    let asp = g.put(a, "Test Asp");
    let giant = g.put(d, "Test Giant");
    attack_into(&mut g, asp, &[giant]);
    g.finish_combat();
    assert!(!g.on_battlefield(giant));
}

/// Trample with toughness: what is left over the blocker's lethal damage goes to the player.
#[test]
fn trample_with_toughness_assigns_the_excess_to_the_player() {
    let mut g = game();
    let (a, d) = (g.attacker, g.defender());
    g.put(a, "Test Doran");
    let trampler = g.put(a, "Test Trampler");
    let bear = g.put(d, "Bear");
    attack_into(&mut g, trampler, &[bear]);
    g.finish_combat();
    assert!(!g.on_battlefield(bear));
    assert_eq!(g.life(d), 17);
}

/// Ophidian's "this creature assigns no combat damage this turn" ends at cleanup (see
/// CR 514.2).
#[test]
fn no_damage_for_a_turn_ends_at_cleanup() {
    let mut g = game();
    let a = g.attacker;
    let bear = g.put(a, "Bear");
    refresh(&mut g);
    let permanent = g.s.permanent_at(bear).unwrap();
    let (t, s, x) = (&g.t, &mut g.s, &mut g.x);
    crate::events::with_game(t, s, x, bear, |game, resolution| {
        continuous::change_rule_about(
            game,
            resolution,
            &ASSIGNS_NOTHING,
            permanent,
            Duration::EndOfTurn,
        )
        .unwrap();
    });
    refresh(&mut g);
    assert_eq!(assigned(&g.s, &g.t, bear), 0);
    g.s.expire(Duration::EndOfTurn);
    refresh(&mut g);
    assert_eq!(assigned(&g.s, &g.t, bear), 2);
}

/// Rhox's ruling: blocked by a creature with banding, the defending player decides whether
/// its damage is assigned as though it weren't blocked (see CR 702.22j), and chooses no.
#[test]
fn a_banding_blocker_lets_the_defending_player_decide() {
    let mut g = game();
    let (a, d) = (g.attacker, g.defender());
    let rhox = g.put(a, "Test Rhox");
    let bander = g.put(d, "Test Bander");
    attack_into(&mut g, rhox, &[bander]);
    asked_of(&mut g, rhox, d);
    g.pick(DecisionKind::YesNo, Opt::Yes);
    while g.decide().kind == DecisionKind::DamageDivision {
        let first = options(&g.decide())[0];
        g.pick(DecisionKind::DamageDivision, first);
    }
    g.finish_combat();
    assert_eq!(g.life(d), 15);
    assert!(g.on_battlefield(bander));
}
