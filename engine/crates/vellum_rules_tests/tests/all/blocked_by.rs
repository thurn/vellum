//! "Can't be blocked by [filter]", "except by [filter]", "except by N or more creatures" and
//! "by more than N creatures" with test-only creatures: who may block, how many, with menace
//! and with blocking requirements, said of other creatures by a permanent, and for a turn by a
//! resolved effect (see CR 509.1b, CR 509.1c).

use vellum_card::continuous::{LayerSpec, Modification};
use vellum_card::phrases::{blocked_by, creature_you_control};
use vellum_card::prelude::power_at_most;
use vellum_card::{BlockedBy, Governed, RuleChange, SpecIx, When};

use super::cast::Game;
use super::events::with_game;
use crate::facade::card::{
    Ability, CardDef, Colors, Cost, Face, Keywords, Objects, Players, Subtype, SubtypeWords,
    Subtypes, TargetSpec, Types,
};
use crate::facade::combat::{block_decision, can_block};
use crate::facade::continuous::{self, layers};
use crate::facade::filter::Filter;
use crate::facade::ids::Slot;
use crate::facade::reference::verify_all_paths;
use crate::facade::replacement::event::Sink;
use crate::facade::state::{Duration, Pending, TurnStep, Zone};
use crate::facade::{CardTable, Choice, Decklist, Opt, PlayerSet, Profile, Seat};

mod landwalk;
mod one_landwalk;

/// A creature card of the test pool.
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

static ONLY_ONE: RuleChange = blocked_by(Objects::This, BlockedBy::AtMost(1));
static THREE_OR_MORE: RuleChange = blocked_by(Objects::This, BlockedBy::AtLeast(3));
static NOT_WALLS: RuleChange = blocked_by(
    Objects::This,
    BlockedBy::Matching(&Filter::Subtype(Subtype::Wall)),
);
static NOT_SMALL: RuleChange = blocked_by(Objects::This, BlockedBy::Matching(&power_at_most(2)));
static ONLY_FLIERS: RuleChange = blocked_by(
    Objects::This,
    BlockedBy::OnlyMatching(&Filter::Keywords(Keywords::FLYING)),
);
/// "All creatures able to block this creature do so."
static LURE: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::MustBlock(Objects::This),
    when: When::AsUsual,
};
/// "Creatures you control can't be blocked by Walls."
static YOURS_NOT_WALLS: RuleChange = blocked_by(
    Objects::All {
        zone: Zone::Battlefield,
        filter: creature_you_control(),
    },
    BlockedBy::Matching(&Filter::Subtype(Subtype::Wall)),
);
/// "Creatures with power less than this creature's power can't block creatures you control."
static NOT_WEAKER_THAN_THIS: RuleChange = blocked_by(
    Objects::All {
        zone: Zone::Battlefield,
        filter: creature_you_control(),
    },
    BlockedBy::SourceLesserPower,
);
/// "Target creature can't be blocked by more than one creature this turn."
static ONE_THIS_TURN: RuleChange =
    blocked_by(Objects::Target(SpecIx::new(0)), BlockedBy::AtMost(1));

static NOT_LESSER: RuleChange = blocked_by(Objects::This, BlockedBy::LesserPower);
static NOT_GREATER: RuleChange = blocked_by(Objects::This, BlockedBy::GreaterPower);

static PROTECTOR: CardDef = creature!(
    "Test Protector",
    2,
    1,
    Keywords::NONE,
    &[Ability::rule_change(&NOT_LESSER)]
);
static ASSASSIN: CardDef = creature!(
    "Test Assassin",
    2,
    1,
    Keywords::NONE,
    &[Ability::rule_change(&NOT_GREATER)]
);
static CHAMPION: CardDef = creature!(
    "Test Champion",
    3,
    3,
    Keywords::NONE,
    &[Ability::rule_change(&NOT_WEAKER_THAN_THIS)]
);
static RHINO: CardDef = creature!(
    "Test Rhino",
    4,
    4,
    Keywords::NONE,
    &[Ability::rule_change(&ONLY_ONE)]
);
static LURING_RHINO: CardDef = creature!(
    "Test Luring Rhino",
    4,
    4,
    Keywords::NONE,
    &[Ability::rule_change(&ONLY_ONE), Ability::rule_change(&LURE)],
);
static MENACING_RHINO: CardDef = creature!(
    "Test Menacing Rhino",
    4,
    4,
    Keywords::MENACE,
    &[Ability::rule_change(&ONLY_ONE)]
);
static MENACING_TROLL: CardDef = creature!(
    "Test Menacing Troll",
    6,
    5,
    Keywords::MENACE,
    &[Ability::rule_change(&THREE_OR_MORE)]
);
static JUGGERNAUT: CardDef = creature!(
    "Test Juggernaut",
    5,
    3,
    Keywords::NONE,
    &[Ability::rule_change(&NOT_WALLS)]
);
static BEAST: CardDef = creature!(
    "Test Beast",
    4,
    4,
    Keywords::NONE,
    &[Ability::rule_change(&NOT_SMALL)]
);
static RANGER: CardDef = creature!(
    "Test Ranger",
    2,
    2,
    Keywords::NONE,
    &[Ability::rule_change(&ONLY_FLIERS)]
);
static BEAR: CardDef = creature!("Test Bear", 2, 2, Keywords::NONE, &[]);
static OGRE: CardDef = creature!("Test Ogre", 3, 3, Keywords::NONE, &[]);
static BIRD: CardDef = creature!("Test Bird", 2, 2, Keywords::FLYING, &[]);
static SPIDER: CardDef = creature!("Test Spider", 1, 4, Keywords::REACH, &[]);
/// A 2/2 with changeling: a face that prints every creature type, as the card store builds
/// one whose Oracle text has changeling.
static SHAPESHIFTER: CardDef = vellum_card::definition::card(
    "Test Shapeshifter",
    &[Face {
        types: Types::CREATURE,
        subtypes: SubtypeWords::new(Subtypes::every(Types::CREATURE)),
        power: Some(2),
        toughness: Some(2),
        keywords: Keywords::CHANGELING,
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
static WALL: CardDef = vellum_card::definition::card(
    "Test Wall",
    &[Face {
        types: Types::CREATURE,
        subtypes: SubtypeWords::new(Subtypes::of(&[Subtype::Wall])),
        power: Some(0),
        toughness: Some(4),
        keywords: Keywords::DEFENDER,
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// "Creatures your opponents control get -2/-0."
static WEAKNESS: CardDef = creature!(
    "Test Weakness",
    0,
    4,
    Keywords::NONE,
    &[Ability::static_ability(&LayerSpec {
        affected: Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        },
        condition: None,
        modifications: &[Modification::ModifyPt(-2, 0)],
    })],
);
static ANY_CREATURE: [TargetSpec; 1] = [TargetSpec::permanent(Filter::Types(Types::CREATURE))];
/// "{0}: Target creature can't be blocked by more than one creature this turn."
static HERDER: CardDef = creature!(
    "Test Herder",
    1,
    1,
    Keywords::NONE,
    &[Ability::activated(Cost::NONE)
        .targeting(&ANY_CREATURE)
        .starting(&ONE_THIS_TURN)],
);
static BANNER: CardDef = vellum_card::definition::card(
    "Test Banner",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::rule_change(&YOURS_NOT_WALLS)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &CHAMPION,
    &RHINO,
    &LURING_RHINO,
    &MENACING_RHINO,
    &MENACING_TROLL,
    &JUGGERNAUT,
    &BEAST,
    &RANGER,
    &BEAR,
    &OGRE,
    &BIRD,
    &SPIDER,
    &SHAPESHIFTER,
    &WALL,
    &WEAKNESS,
    &HERDER,
    &BANNER,
    &PROTECTOR,
    &ASSASSIN,
]);

const DECK: &Decklist = &[
    (1, "Test Champion"),
    (2, "Test Rhino"),
    (2, "Test Luring Rhino"),
    (2, "Test Menacing Rhino"),
    (2, "Test Menacing Troll"),
    (2, "Test Juggernaut"),
    (2, "Test Beast"),
    (2, "Test Ranger"),
    (4, "Test Bear"),
    (2, "Test Ogre"),
    (2, "Test Bird"),
    (2, "Test Spider"),
    (2, "Test Shapeshifter"),
    (2, "Test Wall"),
    (1, "Test Weakness"),
    (1, "Test Herder"),
    (1, "Test Banner"),
    (1, "Test Protector"),
    (1, "Test Assassin"),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn put(g: &mut Game, player: Seat, name: &str) -> Slot {
    g.give(player, name, Zone::Battlefield)
}

fn refresh(g: &mut Game) {
    layers::refresh(&mut g.s, &g.t, &mut Sink::off()).unwrap();
}

/// The active player's `attackers` attack the other player, in the declare blockers step.
fn attack(g: &mut Game, attackers: &[Slot]) {
    g.at(g.me, TurnStep::DeclareBlockers);
    for &slot in attackers {
        let permanent = g.s.permanent_at(slot).unwrap();
        g.s.declare_attacker(permanent, g.them);
    }
    refresh(g);
}

/// A board of the active player's `attackers` attacking into the other player's `blockers`.
fn board(attackers: &[&str], blockers: &[&str]) -> (Game, Vec<Slot>, Vec<Slot>) {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let attacking: Vec<Slot> = attackers.iter().map(|name| put(&mut g, me, name)).collect();
    let blocking: Vec<Slot> = blockers
        .iter()
        .map(|name| put(&mut g, them, name))
        .collect();
    attack(&mut g, &attacking);
    (g, attacking, blocking)
}

/// `blocker` blocks `attacker`, as a declaration already made.
fn declare(g: &mut Game, blocker: Slot, attacker: Slot) {
    let (blocker, attacker) = (
        g.s.permanent_at(blocker).unwrap(),
        g.s.permanent_at(attacker).unwrap(),
    );
    g.s.declare_blocker(blocker);
    g.s.block(blocker, attacker).unwrap();
}

/// The blockers offered next, and whether the declaration may end now.
fn offered(g: &Game) -> (Vec<Slot>, bool) {
    let d = block_decision(&g.s, &g.t, None).unwrap();
    let options: Vec<Opt> = (0..u16::try_from(d.len()).unwrap())
        .filter_map(|c| d.candidates.option(Choice(c)))
        .collect();
    let blockers = (options.iter())
        .filter_map(|opt| match *opt {
            Opt::Block(slot) => Some(slot),
            _ => None,
        })
        .collect();
    (blockers, options.contains(&Opt::Done))
}

#[test]
fn a_wall_cant_block_a_creature_walls_cant_block_and_a_changeling_is_a_wall() {
    let (g, attackers, blockers) = board(
        &[JUGGERNAUT.name],
        &[WALL.name, SHAPESHIFTER.name, BEAR.name],
    );
    let can = |b: Slot| can_block(&g.s, &g.t, b, attackers[0]);
    assert!(!can(blockers[0]), "a Wall");
    assert!(!can(blockers[1]), "a changeling has every creature type");
    assert!(can(blockers[2]), "a Bear");
}

/// Each blocker is compared with the permanent that says it, whichever creature attacks and whether
/// or not that permanent does.
#[test]
fn a_blocker_is_compared_with_the_champion_and_not_with_the_attacker() {
    let (mut g, attackers, blockers) = board(&[RHINO.name, BEAR.name], &[BEAR.name, OGRE.name]);
    let (bear, ogre) = (blockers[0], blockers[1]);
    let can = |g: &Game, b: Slot| [0, 1].map(|a| can_block(&g.s, &g.t, b, attackers[a]));
    assert_eq!(can(&g, bear), [true, true]);
    let me = g.me;
    put(&mut g, me, CHAMPION.name);
    refresh(&mut g);
    assert_eq!(can(&g, bear), [false, false], "power 2 against 3");
    assert_eq!(
        can(&g, ogre),
        [true, true],
        "power 3, though the Rhino has 4"
    );
}

/// The restriction is checked as blockers are declared (see CR 509.1b): the blocker's power
/// falling to 2 or less afterwards does not undo the block.
#[test]
fn a_block_stays_when_the_blockers_power_changes_afterwards() {
    let (mut g, attackers, blockers) = board(&[BEAST.name], &[BEAR.name, OGRE.name]);
    let (beast, bear, ogre) = (attackers[0], blockers[0], blockers[1]);
    assert!(!can_block(&g.s, &g.t, bear, beast), "power 2");
    assert!(can_block(&g.s, &g.t, ogre, beast), "power 3");
    declare(&mut g, ogre, beast);
    let me = g.me;
    put(&mut g, me, WEAKNESS.name);
    refresh(&mut g);
    assert_eq!(g.s.power(&g.t, ogre), 1);
    assert!(!can_block(&g.s, &g.t, ogre, beast), "a 1/3 now");
    assert!(g.s.object(ogre).blocks(beast), "the block stands");
}

#[test]
fn only_a_creature_with_flying_blocks_a_ranger_and_reach_is_not_flying() {
    let (g, attackers, blockers) = board(&[RANGER.name], &[BIRD.name, BEAR.name, SPIDER.name]);
    let can = |b: Slot| can_block(&g.s, &g.t, b, attackers[0]);
    assert_eq!(
        blockers.iter().map(|&b| can(b)).collect::<Vec<_>>(),
        [true, false, false]
    );
}

/// Two creatures must block the luring Rhino, but only one may (CR 509.1c): the most
/// requirements obeyed without disobeying a restriction is one, so exactly one blocks.
#[test]
fn of_two_creatures_that_must_block_only_one_may() {
    let (mut g, attackers, blockers) = board(&[LURING_RHINO.name], &[BEAR.name, OGRE.name]);
    let (mut first, done) = offered(&g);
    first.sort();
    let mut both = blockers.clone();
    both.sort();
    assert_eq!((first, done), (both, false), "either, and one must");
    declare(&mut g, blockers[0], attackers[0]);
    assert_eq!(offered(&g), (vec![], true), "the second may not join");
}

/// Menace needs two blockers and the Rhino allows one: no declaration blocks it.
#[test]
fn menace_and_at_most_one_leave_the_creature_unblockable() {
    let (g, _, _) = board(&[MENACING_RHINO.name], &[BEAR.name, BEAR.name, OGRE.name]);
    assert_eq!(offered(&g), (vec![], true));
}

/// Menace's two and "three or more": the larger minimum governs.
#[test]
fn menace_and_at_least_three_need_three_blockers() {
    let (g, _, _) = board(&[MENACING_TROLL.name], &[BEAR.name, OGRE.name]);
    assert_eq!(offered(&g), (vec![], true), "two are too few");
    let (g, _, blockers) = board(&[MENACING_TROLL.name], &[BEAR.name, BIRD.name, OGRE.name]);
    let (mut first, done) = offered(&g);
    first.sort();
    let mut all = blockers.clone();
    all.sort();
    assert_eq!((first, done), (all, true));
}

/// A static ability about the creatures you control applies to one that enters after it
/// (see CR 611.3a).
#[test]
fn a_static_restriction_applies_to_a_creature_that_enters_later() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    put(&mut g, me, BANNER.name);
    refresh(&mut g);
    let bear = put(&mut g, me, BEAR.name);
    let wall = put(&mut g, them, WALL.name);
    let ogre = put(&mut g, them, OGRE.name);
    attack(&mut g, &[bear]);
    assert!(!can_block(&g.s, &g.t, wall, bear));
    assert!(can_block(&g.s, &g.t, ogre, bear));
}

/// "Can't be blocked by more than one creature this turn" from a resolved effect lasts until
/// the cleanup step ends it (see CR 514.2).
#[test]
fn a_restriction_for_a_turn_ends_at_cleanup() {
    let (mut g, attackers, blockers) = board(&[BEAR.name], &[BIRD.name, OGRE.name]);
    let bear = attackers[0];
    let me = g.me;
    let herder = put(&mut g, me, HERDER.name);
    refresh(&mut g);
    let permanent = g.s.permanent_at(bear).unwrap();
    let (t, s, x) = (&g.t, &mut g.s, &mut g.x);
    with_game(t, s, x, herder, |game, resolution| {
        continuous::change_rule_about(
            game,
            resolution,
            &ONE_THIS_TURN,
            permanent,
            Duration::EndOfTurn,
        )
        .unwrap();
    });
    refresh(&mut g);
    declare(&mut g, blockers[0], bear);
    assert_eq!(
        offered(&g),
        (vec![], true),
        "only one may block it this turn"
    );
    g.s.expire(Duration::EndOfTurn);
    refresh(&mut g);
    assert_eq!(
        offered(&g),
        (vec![blockers[1]], true),
        "the next turn, any number"
    );
}

/// The blocker solver agrees with the enumerating reference on boards of every form,
/// together with blocking requirements and menace.
#[test]
fn blocks_match_the_enumerating_reference() {
    let boards: &[(&[&str], &[&str])] = &[
        (&[LURING_RHINO.name], &[BEAR.name, BEAR.name, OGRE.name]),
        (
            &[MENACING_RHINO.name, RHINO.name],
            &[BEAR.name, BEAR.name, BIRD.name],
        ),
        (
            &[MENACING_TROLL.name, LURING_RHINO.name],
            &[BEAR.name, BEAR.name, OGRE.name],
        ),
        (
            &[JUGGERNAUT.name, RANGER.name],
            &[WALL.name, BIRD.name, BEAR.name],
        ),
        (
            &[BEAST.name, RHINO.name],
            &[BEAR.name, OGRE.name, SPIDER.name],
        ),
    ];
    for (attackers, blockers) in boards {
        let (mut g, _, _) = board(attackers, blockers);
        g.s.ask(Pending::DeclareBlockers {
            blocker: None,
            done: PlayerSet::default(),
            most: u8::MAX,
        });
        verify_all_paths(&g.s, &g.t);
    }
}

/// A creature of equal power may block either way. Only the weaker is refused by "creatures
/// with power less than", and only the stronger by "greater power".
#[test]
fn a_power_restriction_allows_equal_power() {
    let (g, attackers, blockers) = board(
        &["Test Protector", "Test Assassin"],
        &["Test Herder", "Test Bear", "Test Ogre"],
    );
    let may = |attacker: usize| -> Vec<bool> {
        blockers
            .iter()
            .map(|&blocker| can_block(&g.s, &g.t, blocker, attackers[attacker]))
            .collect()
    };
    assert_eq!(may(0), [false, true, true], "weaker than the Protector");
    assert_eq!(may(1), [true, true, false], "stronger than the Assassin");
}
