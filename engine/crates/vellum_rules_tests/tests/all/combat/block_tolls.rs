//! Costs to block some attackers alone, as "This creature can't block creatures with power 3 or
//! greater unless you pay {1}." makes one, in mana or in life, and a cost to attack that leaves
//! blocking free, with test-only cards. The declarations are compared with the independent enumerating
//! reference (`crate::facade::reference::verify_all_paths`) beside requirements, creatures that block
//! several attackers and costs of other kinds.

use super::{Game, options, stop_at};
use crate::facade::card::{
    Ability, CardDef, Face, Keywords, ManaCost, ManaSet, Objects, Players, RuleChange, Types,
};
use crate::facade::filter::Filter;
use crate::facade::ids::{Seat, Slot};
use crate::facade::profile::Breakpoint;
use crate::facade::reference::{check_references, verify_all_paths};
use crate::facade::state::Pending;
use crate::facade::{
    CardTable, Choice, DecisionKind, Decklist, GameTable, Opt, PlayerSet, Profile, Replay, Step,
    TurnStep, apply, combat, next,
};
use vellum_card::filter::stat::power_at_least;
use vellum_card::{Amount, CostPart, Governed, When, Zone};
use vellum_kernel::format::Format;

const fn rule(what: Governed) -> RuleChange {
    RuleChange {
        players: Players::You,
        what,
        when: When::AsUsual,
    }
}

static TIMID: RuleChange = rule(Governed::BlockCostAgainst {
    blockers: Objects::This,
    attackers: &power_at_least(3),
    cost: &CostPart::GenericFor(&Amount::Fixed(1)),
});
static HEAT: RuleChange = rule(Governed::BlockCostAgainst {
    blockers: Objects::All {
        zone: Zone::Battlefield,
        filter: Filter::Types(Types::CREATURE),
    },
    attackers: &Filter::Whose(&Players::You),
    cost: &CostPart::Life(1),
});
static HOST_PAYS: RuleChange = rule(Governed::CombatCostOn(Objects::This, ManaCost::generic(1)));
static ATTACK_PAYS: RuleChange = rule(Governed::AttackCostOn(Objects::This, ManaCost::generic(2)));
static LURES: RuleChange = rule(Governed::MustBlock(Objects::This));
static MUST_BE_BLOCKED: RuleChange = rule(Governed::MustBeBlocked(Objects::This));
static BLOCKS: RuleChange = rule(Governed::BlocksAnyIfAble(Objects::This));
static BLOCKS_TWO: RuleChange = rule(Governed::BlockAdditional(Objects::This, 1));
static MUST_ATTACK: RuleChange = rule(Governed::MustAttack(Objects::This));
static NOT_ALONE: RuleChange = rule(Governed::Alone {
    attack: false,
    block: true,
    creatures: Objects::This,
});

/// One blue mana, which the land makes.
const BLUE: ManaSet = ManaSet {
    colors: 1 << 1,
    amount: 1,
};

macro_rules! creature {
    ($name:ident, $text:literal, $power:literal, $keywords:expr, $abilities:expr) => {
        static $name: CardDef = vellum_card::card(
            $text,
            &[Face::EMPTY
                .types(Types::CREATURE)
                .power_toughness($power, 4)
                .keywords($keywords)
                .abilities($abilities)],
        );
    };
}

creature!(PLAIN, "Plain", 1, Keywords::NONE, &[]);
creature!(BRUTE, "Brute", 3, Keywords::NONE, &[]);
creature!(MENACER, "Menacer", 3, Keywords::MENACE, &[]);
creature!(
    BAIT,
    "Bait",
    3,
    Keywords::NONE,
    &[Ability::rule_change(&LURES)]
);
creature!(
    PREY,
    "Prey",
    1,
    Keywords::NONE,
    &[Ability::rule_change(&MUST_BE_BLOCKED)]
);
creature!(
    FAINT,
    "Faint",
    1,
    Keywords::NONE,
    &[Ability::rule_change(&TIMID)]
);
creature!(
    WIDE,
    "Wide",
    1,
    Keywords::NONE,
    &[
        Ability::rule_change(&TIMID),
        Ability::rule_change(&BLOCKS_TWO)
    ]
);
creature!(
    EAGER,
    "Eager",
    1,
    Keywords::NONE,
    &[Ability::rule_change(&TIMID), Ability::rule_change(&BLOCKS)]
);
creature!(
    TAXED,
    "Taxed",
    1,
    Keywords::NONE,
    &[
        Ability::rule_change(&TIMID),
        Ability::rule_change(&HOST_PAYS)
    ]
);
creature!(
    SHY,
    "Shy",
    1,
    Keywords::NONE,
    &[Ability::rule_change(&NOT_ALONE)]
);
creature!(
    WASHED,
    "Washed",
    1,
    Keywords::NONE,
    &[
        Ability::rule_change(&ATTACK_PAYS),
        Ability::rule_change(&MUST_ATTACK),
        Ability::rule_change(&BLOCKS)
    ]
);
/// "Creatures can't block creatures you control unless their controller pays 1 life for each."
static WAVE: CardDef = vellum_card::card(
    "Wave",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&HEAT)])],
);
static ISLE: CardDef = vellum_card::card(
    "Isle",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[Ability::tap_for_mana(BLUE)])],
);

static CARDS: CardTable = CardTable::new(&[
    &PLAIN, &BRUTE, &MENACER, &BAIT, &PREY, &FAINT, &WIDE, &EAGER, &TAXED, &SHY, &WASHED, &WAVE,
    &ISLE,
]);
const DECK: &Decklist = &[
    (4, "Plain"),
    (4, "Brute"),
    (4, "Menacer"),
    (4, "Bait"),
    (4, "Prey"),
    (4, "Faint"),
    (4, "Wide"),
    (4, "Eager"),
    (4, "Taxed"),
    (4, "Shy"),
    (4, "Washed"),
    (4, "Wave"),
    (12, "Isle"),
];

fn game(seed: u64) -> Game {
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [DECK, DECK]).expect("costs to block");
    Game::with_table(t, seed)
}

/// Attacks with `attackers` and asks for blockers, even where only one answer is legal.
fn attacked(g: &mut Game, attackers: &[Slot]) -> Vec<Opt> {
    g.pass_to_combat();
    for &attacker in attackers {
        g.pick(DecisionKind::Attacker, Opt::attack(attacker));
    }
    stop_at(g, TurnStep::DeclareAttackers);
    g.s.ask(Pending::DeclareBlockers {
        blocker: None,
        done: PlayerSet::default(),
        most: u8::MAX,
    });
    verify_all_paths(&g.s, &g.t);
    options(&combat::block_decision(&g.s, &g.t, None).unwrap())
}

fn life(g: &Game, player: Seat) -> i64 {
    i64::from(g.s.player(player).life())
}

/// See CR 509.1d: the cost is owed for a block of an attacker it names, and for no other.
#[test]
fn a_cost_to_block_strong_creatures_leaves_the_others_free() {
    for (attacker, isles, offered) in [
        ("Plain", 0, true),
        ("Brute", 0, false),
        ("Brute", 1, true),
        ("Bait", 1, true),
    ] {
        let mut g = game(1);
        let (me, them) = (g.attacker, g.defender());
        let attacking = g.put(me, attacker);
        let faint = g.put(them, "Faint");
        for _ in 0..isles {
            g.put(them, "Isle");
        }
        let asked = attacked(&mut g, &[attacking]);
        let what = format!("{attacker}, {isles}: {asked:?}");
        assert_eq!(asked.contains(&Opt::Block(faint)), offered, "{what}");
        // "That player is not required to pay that cost" (see CR 509.1c).
        assert!(asked.contains(&Opt::Done), "{what}");
    }
}

/// Each creature that blocks costs its controller 1 life, paid once they are all declared, and a player
/// with 1 life can block with one creature (see CR 119.4).
#[test]
fn life_to_block_is_paid_for_each_blocker_and_limits_them() {
    for (total, most) in [(1, 1), (2, 2), (20, 3)] {
        let mut g = game(2);
        let (me, them) = (g.attacker, g.defender());
        g.put(me, "Wave");
        let brute = g.put(me, "Brute");
        let blockers = [
            g.put(them, "Plain"),
            g.put(them, "Prey"),
            g.put(them, "Shy"),
        ];
        g.s.board().set_life(them, total);
        let mut asked = attacked(&mut g, &[brute]);
        let mut declared = 0;
        for &blocker in &blockers {
            if asked.contains(&Opt::Block(blocker)) {
                let (blocking, attacking) = (g.s.permanent_at(blocker), g.s.permanent_at(brute));
                g.s.declare_blocker(blocking.unwrap());
                g.s.block(blocking.unwrap(), attacking.unwrap()).unwrap();
                declared += 1;
                let d = combat::block_decision(&g.s, &g.t, None).unwrap();
                asked = options(&d);
            }
            assert_eq!(life(&g, them), i64::from(total), "nothing is paid yet");
        }
        assert_eq!(declared, most, "at {total} life");
        combat::finish_blocks(&mut g.s, &g.t, &mut g.x.events).unwrap();
        assert_eq!(life(&g, them), i64::from(total) - most);
    }
}

/// A creature that blocks two attackers the cost names pays it once.
#[test]
fn a_creature_that_blocks_two_attackers_pays_once() {
    let mut g = game(3);
    let (me, them) = (g.attacker, g.defender());
    let attackers = [g.put(me, "Brute"), g.put(me, "Bait")];
    let wide = g.put(them, "Wide");
    let isles = [g.put(them, "Isle"), g.put(them, "Isle")];
    attacked(&mut g, &attackers);
    let blocker = g.s.permanent_at(wide).unwrap();
    g.s.declare_blocker(blocker);
    for attacker in attackers {
        let attacker = g.s.permanent_at(attacker).unwrap();
        g.s.block(blocker, attacker).unwrap();
    }
    combat::finish_blocks(&mut g.s, &g.t, &mut g.x.events).unwrap();
    let tapped = isles.iter().filter(|&&isle| g.s.object(isle).is_tapped());
    assert_eq!(tapped.count(), 1);
}

/// "Can't attack unless its controller pays {2}" asks nothing of a block, so a requirement to block
/// stands, while one to attack doesn't make the player pay (see CR 508.1d).
#[test]
fn a_cost_to_attack_alone_leaves_blocking_free() {
    let mut g = game(4);
    let (me, them) = (g.attacker, g.defender());
    let plain = g.put(me, "Plain");
    let washed = g.put(them, "Washed");
    let asked = attacked(&mut g, &[plain]);
    assert_eq!(asked, [Opt::Block(washed)]);
    for isles in [1, 2] {
        let mut g = game(5);
        let me = g.attacker;
        let washed = g.put(me, "Washed");
        g.put(me, "Plain");
        for _ in 0..isles {
            g.put(me, "Isle");
        }
        g.pass_to_combat();
        let asked = options(&combat::attack_decision(&g.s, &g.t, None).unwrap());
        assert!(asked.contains(&Opt::Done), "{asked:?}");
        assert_eq!(
            asked.contains(&Opt::attack(washed)),
            isles == 2,
            "{asked:?}"
        );
    }
}

fn next_rng(rng: &mut u64) -> u64 {
    *rng ^= *rng << 13;
    *rng ^= *rng >> 7;
    *rng ^= *rng << 17;
    *rng
}

/// Plays random answers through the declarations of attackers and blockers, comparing each question
/// with the reference. Returns how many times a blocker or what it blocks was asked for.
fn play_declarations(g: &mut Game, rng: &mut u64, board: &str) -> u32 {
    let mut asked = 0;
    g.s.set_profile(Profile {
        breakpoint: Some(Breakpoint {
            turn: 1,
            step: TurnStep::DeclareBlockers,
        }),
        ..Profile::EXACT
    });
    while let Step::Decide(d) = next(&mut g.s, &g.t, &mut g.x, &mut Replay) {
        if g.s.turn().number() > 1 || g.s.turn().step() > TurnStep::DeclareBlockers {
            break;
        }
        assert_ne!(d.len(), 0, "no legal answer: {board}");
        let pick = match d.kind {
            // Attack with everything that can.
            DecisionKind::Attacker => (d.len() - 1) as u64,
            DecisionKind::Blocker | DecisionKind::BlockTarget => {
                asked += 1;
                check_references(&g.s, &g.t).unwrap_or_else(|v| panic!("{v:?}\n{board}"));
                next_rng(rng) % u64::from(d.len() as u16)
            }
            _ => 0,
        };
        apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(pick as u16));
    }
    asked
}

/// On seeded boards, every blocker, attacker blocked and end of a declaration offered is exactly what
/// the enumerating reference finds, and what is declared can be paid for.
#[test]
fn blocks_match_the_reference_on_1500_seeded_boards() {
    const ATTACKERS: &[&str] = &["Plain", "Brute", "Menacer", "Bait", "Prey"];
    const BLOCKERS: &[&str] = &["Plain", "Faint", "Wide", "Eager", "Taxed", "Shy", "Washed"];
    let mut asked = 0;
    for seed in 0..1500 {
        let mut rng = (seed + 1_u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let mut g = game(seed);
        let (me, them) = (g.attacker, g.defender());
        let mut board = vec![format!("seed {seed}")];
        for (player, names, most) in [(me, ATTACKERS, 3), (them, BLOCKERS, 3)] {
            for _ in 0..=next_rng(&mut rng) % most {
                let name = names[(next_rng(&mut rng) % names.len() as u64) as usize];
                g.put(player, name);
                board.push(format!("{player:?} {name}"));
            }
        }
        for _ in 0..next_rng(&mut rng) % 3 {
            g.put(me, "Wave");
            board.push("Wave".to_owned());
        }
        let isles = next_rng(&mut rng) % 4;
        for _ in 0..isles {
            g.put(them, "Isle");
        }
        let life = 1 + (next_rng(&mut rng) % 5) as i16;
        g.s.board().set_life(them, life);
        board.push(format!("{isles} Isles, {life} life"));
        g.pass_to_combat();
        asked += play_declarations(&mut g, &mut rng, &board.join(", "));
    }
    assert!(asked >= 1500, "only {asked} questions");
}
