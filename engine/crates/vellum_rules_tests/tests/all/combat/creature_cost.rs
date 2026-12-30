//! A mana cost that an Aura puts on attacking or blocking with the creature it enchants, as
//! "Enchanted creature can't attack or block unless its controller pays {2}." does, with test-only
//! cards. The declarations are compared with the independent enumerating reference
//! (`crate::facade::reference::verify_all_paths`) beside requirements, limits on how a creature
//! attacks or blocks, and costs that every creature owes.

use super::{Game, options, stop_at};
use crate::facade::card::{
    Ability, CardDef, Condition, Face, Keywords, ManaCost, ManaSet, Objects, Players, RuleChange,
    Subtype, Subtypes, TargetSpec, Types,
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
use vellum_card::{Governed, When};
use vellum_kernel::format::Format;

const fn rule(what: Governed) -> RuleChange {
    RuleChange {
        players: Players::You,
        what,
        when: When::AsUsual,
    }
}

static HOST_PAYS: RuleChange = rule(Governed::CombatCostOn(
    Objects::AttachedTo,
    ManaCost::generic(2),
));
static LURES: RuleChange = rule(Governed::MustBlock(Objects::This));
static MUST_BE_BLOCKED: RuleChange = rule(Governed::MustBeBlocked(Objects::This));
static BLOCKS: RuleChange = rule(Governed::BlocksAnyIfAble(Objects::This));
static MUST_ATTACK: RuleChange = rule(Governed::MustAttack(Objects::This));
static NOT_ALONE: RuleChange = rule(Governed::Alone {
    attack: true,
    block: true,
    creatures: Objects::This,
});
static NEEDS_TWO: RuleChange = rule(Governed::UnlessOthers {
    attack: true,
    block: true,
    creatures: Objects::This,
    others: 2,
});
static NEEDS_MENACE: RuleChange = rule(Governed::UnlessAlso {
    attack: true,
    block: true,
    creatures: Objects::This,
    with: Filter::Keywords(Keywords::MENACE),
});
static BLOCK_COST: RuleChange = RuleChange {
    players: Players::EachPlayer,
    ..rule(Governed::BlockCost(ManaCost::generic(1)))
};
static ATTACK_COST: RuleChange = rule(Governed::AttackCost(ManaCost::generic(1)));

static ENCHANT: TargetSpec = TargetSpec::creature();

/// One blue mana, which the land and the mana creature make.
const BLUE: ManaSet = ManaSet {
    colors: 1 << 1,
    amount: 1,
};

macro_rules! creature {
    ($name:ident, $text:literal, $keywords:expr, $abilities:expr) => {
        static $name: CardDef = vellum_card::card(
            $text,
            &[Face::EMPTY
                .types(Types::CREATURE)
                .power_toughness(1, 4)
                .keywords($keywords)
                .abilities($abilities)],
        );
    };
}

creature!(PLAIN, "Plain", Keywords::NONE, &[]);
creature!(MENACER, "Menacer", Keywords::MENACE, &[]);
creature!(
    BAIT,
    "Bait",
    Keywords::NONE,
    &[Ability::rule_change(&LURES)]
);
creature!(
    PREY,
    "Prey",
    Keywords::NONE,
    &[Ability::rule_change(&MUST_BE_BLOCKED)]
);
creature!(
    EAGER,
    "Eager",
    Keywords::NONE,
    &[Ability::rule_change(&BLOCKS)]
);
creature!(
    RECKLESS,
    "Reckless",
    Keywords::NONE,
    &[Ability::rule_change(&MUST_ATTACK)]
);
creature!(
    SHY,
    "Shy",
    Keywords::NONE,
    &[Ability::rule_change(&NOT_ALONE)]
);
creature!(
    SQUAD,
    "Squad",
    Keywords::NONE,
    &[Ability::rule_change(&NEEDS_TWO)]
);
creature!(
    PUMA,
    "Puma",
    Keywords::NONE,
    &[Ability::rule_change(&NEEDS_MENACE)]
);
creature!(
    MENACING_PUMA,
    "MenacingPuma",
    Keywords::MENACE,
    &[Ability::rule_change(&NEEDS_MENACE)]
);
creature!(DORK, "Dork", Keywords::NONE, &[Ability::tap_for_mana(BLUE)]);
// "As long as this creature is attacking, creatures can't block unless their controller pays {1}
// for each of those creatures."
creature!(
    USHER,
    "Usher",
    Keywords::NONE,
    &[Ability::rule_change(&BLOCK_COST).only_if(&Condition::Is(Objects::This, Filter::Attacking))]
);
static LEVY: CardDef = vellum_card::card(
    "Levy",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .subtypes(Subtypes::of(&[Subtype::Aura]))
        .abilities(&[
            Ability::spell().target(&ENCHANT),
            Ability::rule_change(&HOST_PAYS),
        ])],
);
/// "Creatures can't attack you unless their controller pays {1} for each of them."
static TOLL: CardDef = vellum_card::card(
    "Toll",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&ATTACK_COST)])],
);
static ISLE: CardDef = vellum_card::card(
    "Isle",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[Ability::tap_for_mana(BLUE)])],
);

static CARDS: CardTable = CardTable::new(&[
    &PLAIN,
    &MENACER,
    &BAIT,
    &PREY,
    &EAGER,
    &RECKLESS,
    &SHY,
    &SQUAD,
    &DORK,
    &USHER,
    &LEVY,
    &TOLL,
    &ISLE,
    &PUMA,
    &MENACING_PUMA,
]);
const DECK: &Decklist = &[
    (4, "Plain"),
    (4, "Menacer"),
    (3, "Bait"),
    (3, "Prey"),
    (4, "Eager"),
    (4, "Reckless"),
    (4, "Shy"),
    (4, "Squad"),
    (4, "Puma"),
    (4, "MenacingPuma"),
    (4, "Dork"),
    (1, "Usher"),
    (7, "Levy"),
    (1, "Toll"),
    (9, "Isle"),
];

fn game(seed: u64) -> Game {
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [DECK, DECK]).expect("creature costs");
    Game::with_table(t, seed)
}

/// Puts a Levy of `player` onto the battlefield attached to `host`.
fn levy(g: &mut Game, player: Seat, host: Slot) {
    let aura = g.put(player, "Levy");
    g.s.board().attach(aura, host);
    crate::facade::rederive(&mut g.s, &g.t).unwrap();
}

/// The blockers offered once `attackers` attack, asked for even where only one answer is legal.
fn blocks_asked(g: &mut Game, attackers: &[Slot]) -> Vec<Opt> {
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

/// See CR 509.1c: "that player is not required to pay that cost, even if blocking with that
/// creature would increase the number of requirements being obeyed". The player may pay it.
#[test]
fn a_creature_that_must_block_is_not_forced_to_pay_and_may() {
    for isles in [0, 2] {
        let mut g = game(1);
        let (me, them) = (g.attacker, g.defender());
        let bait = g.put(me, "Bait");
        let host = g.put(them, "Plain");
        levy(&mut g, me, host);
        for _ in 0..isles {
            g.put(them, "Isle");
        }
        let asked = blocks_asked(&mut g, &[bait]);
        assert!(asked.contains(&Opt::Done), "{isles}: {asked:?}");
        assert_eq!(asked.contains(&Opt::Block(host)), isles == 2, "{asked:?}");
    }
}

/// A free creature beside one with a cost still has to block what must be blocked.
#[test]
fn a_free_creature_must_still_block_beside_one_with_a_cost() {
    let mut g = game(2);
    let (me, them) = (g.attacker, g.defender());
    let bait = g.put(me, "Bait");
    let host = g.put(them, "Plain");
    let free = g.put(them, "Dork");
    levy(&mut g, me, host);
    g.put(them, "Isle");
    let asked = blocks_asked(&mut g, &[bait]);
    assert!(!asked.contains(&Opt::Done), "{asked:?}");
    assert!(asked.contains(&Opt::Block(free)), "{asked:?}");
}

/// Two creatures with a cost block a creature with menace together, or neither is offered.
#[test]
fn two_creatures_with_a_cost_block_menace_only_if_both_are_paid_for() {
    for isles in [3, 4] {
        let mut g = game(3);
        let (me, them) = (g.attacker, g.defender());
        let menacer = g.put(me, "Menacer");
        let hosts = [g.put(them, "Plain"), g.put(them, "Eager")];
        for host in hosts {
            levy(&mut g, me, host);
        }
        for _ in 0..isles {
            g.put(them, "Isle");
        }
        let asked = blocks_asked(&mut g, &[menacer]);
        assert!(asked.contains(&Opt::Done), "{asked:?}");
        for host in hosts {
            assert_eq!(asked.contains(&Opt::Block(host)), isles == 4, "{asked:?}");
        }
    }
}

fn next_rng(rng: &mut u64) -> u64 {
    *rng ^= *rng << 13;
    *rng ^= *rng >> 7;
    *rng ^= *rng << 17;
    *rng
}

/// Plays random answers from the declaration of attackers through that of blockers, comparing each
/// question with the reference. Returns how many times a creature was asked for in each
/// declaration.
fn play_declarations(g: &mut Game, rng: &mut u64, seed: u64, board: &str) -> [u32; 2] {
    let mut asked = [0; 2];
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
        assert_ne!(d.len(), 0, "seed {seed}: no legal answer");
        let pick = match d.kind {
            DecisionKind::Attacker | DecisionKind::Blocker | DecisionKind::BlockTarget => {
                asked[usize::from(d.kind != DecisionKind::Attacker)] += 1;
                check_references(&g.s, &g.t)
                    .unwrap_or_else(|v| panic!("seed {seed}: {v:?}\n{board}"));
                next_rng(rng) % u64::from(d.len() as u16)
            }
            _ => 0,
        };
        apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(pick as u16));
    }
    asked
}

/// Creatures that need two others beside them, some of which owe a cost: each question is the
/// reference's, and a declaration begun can always be finished.
#[test]
fn creatures_that_need_two_others_match_the_reference_beside_costs() {
    check_seeded_declarations(
        600,
        &["Plain", "Squad", "Squad", "Reckless", "Shy", "Dork"],
        &["Plain", "Squad", "Squad", "Eager", "Dork"],
        300,
    );
}

/// Creatures that need one with menace beside them, some of which owe a cost.
#[test]
fn creatures_that_need_a_partner_match_the_reference_beside_costs() {
    check_seeded_declarations(
        600,
        &[
            "Plain",
            "Puma",
            "MenacingPuma",
            "Menacer",
            "Reckless",
            "Dork",
        ],
        &["Plain", "Puma", "MenacingPuma", "Menacer", "Eager", "Dork"],
        300,
    );
}

/// On seeded boards, every attacker, blocker and end of a declaration offered is exactly what the
/// enumerating reference finds, and what is declared can be paid for.
#[test]
fn declarations_match_the_reference_on_2000_seeded_boards() {
    check_seeded_declarations(
        2000,
        &[
            "Plain", "Menacer", "Bait", "Prey", "Reckless", "Shy", "Dork",
        ],
        &["Plain", "Eager", "Shy", "Dork"],
        1000,
    );
}

/// Plays the declarations of `boards` seeded boards of up to three `attackers` and four `blockers`,
/// of which at least `least` questions of each kind are asked.
fn check_seeded_declarations(boards: u64, attackers: &[&str], blockers: &[&str], least: u32) {
    let mut asked = [0; 2];
    for seed in 0..boards {
        let mut rng = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(1);
        let mut g = game(seed);
        let (me, them) = (g.attacker, g.defender());
        let mut board: Vec<String> = Vec::new();
        for (player, names, most) in [(me, attackers, 3), (them, blockers, 4)] {
            for _ in 0..=next_rng(&mut rng) % most {
                let name = names[(next_rng(&mut rng) % names.len() as u64) as usize];
                let host = g.put(player, name);
                let costs = next_rng(&mut rng).is_multiple_of(2);
                if costs {
                    levy(&mut g, me, host);
                }
                board.push(format!(
                    "{player:?} {name}{}",
                    if costs { " with a Levy" } else { "" }
                ));
            }
            let isles = next_rng(&mut rng) % 7;
            for _ in 0..isles {
                g.put(player, "Isle");
            }
            board.push(format!("{player:?} {isles} Isles"));
        }
        if next_rng(&mut rng).is_multiple_of(4) {
            g.put(me, "Usher");
            board.push("Usher".to_owned());
        }
        if next_rng(&mut rng).is_multiple_of(4) {
            g.put(them, "Toll");
            board.push("Toll".to_owned());
        }
        g.pass_to_combat();
        let of_game = play_declarations(&mut g, &mut rng, seed, &board.join(", "));
        asked[0] += of_game[0];
        asked[1] += of_game[1];
    }
    assert!(
        asked.iter().all(|&n| n >= least),
        "only {asked:?} questions"
    );
}
