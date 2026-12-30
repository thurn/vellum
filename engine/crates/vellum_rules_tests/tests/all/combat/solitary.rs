//! "This creature can only attack alone." with test-only cards: the attackers offered beside
//! creatures that must attack, that can't attack alone and that owe a cost, compared with the
//! independent enumerating reference (`crate::facade::reference::verify_all_paths`), and "attacks a
//! player and isn't blocked".

use vellum_card::effect::build::{lose_life, that_player};
use vellum_card::{Governed, When};
use vellum_kernel::format::Format;

use super::{Game, WALKER, options};
use crate::facade::card::{
    Ability, CardDef, Face, Keywords, ManaCost, ManaSet, Objects, Players, RuleChange, Trigger,
    Types,
};
use crate::facade::ids::Slot;
use crate::facade::reference::{check_references, verify_all_paths};
use crate::facade::{
    CardTable, Choice, DecisionKind, Decklist, GameTable, Opt, Replay, Step, TurnStep, apply, next,
};

const fn rule(what: Governed) -> RuleChange {
    RuleChange {
        players: Players::You,
        what,
        when: When::AsUsual,
    }
}

static ONLY_ALONE: RuleChange = rule(Governed::OnlyAttacksAlone(Objects::This));
static NOT_ALONE: RuleChange = rule(Governed::Alone {
    attack: true,
    block: false,
    creatures: Objects::This,
});
static NEEDS_TWO: RuleChange = rule(Governed::UnlessOthers {
    attack: true,
    block: false,
    creatures: Objects::This,
    others: 2,
});
static FOLLOWS: RuleChange = rule(Governed::AttacksIfOthersAttack(Objects::This));
static MUST_ATTACK: RuleChange = rule(Governed::MustAttack(Objects::This));
static ATTACK_COST: RuleChange = rule(Governed::AttackCost(ManaCost::generic(1)));
static WALKER_COST: RuleChange = rule(Governed::AttackCostWithPlaneswalkers(ManaCost::generic(1)));

/// One blue mana, which the land makes.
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
creature!(BANDER, "Bander", Keywords::BANDING, &[]);
creature!(
    SHY,
    "Shy",
    Keywords::NONE,
    &[Ability::rule_change(&NOT_ALONE)]
);
creature!(
    RECKLESS,
    "Reckless",
    Keywords::NONE,
    &[Ability::rule_change(&MUST_ATTACK)]
);
creature!(
    SQUAD,
    "Squad",
    Keywords::NONE,
    &[Ability::rule_change(&NEEDS_TWO)]
);
// "If a creature you control attacks, this creature also attacks if able."
creature!(
    FOLLOWER,
    "Follower",
    Keywords::NONE,
    &[Ability::rule_change(&FOLLOWS)]
);
creature!(
    LONER,
    "Loner",
    Keywords::NONE,
    &[Ability::rule_change(&ONLY_ALONE)]
);
creature!(
    LONE_BANDER,
    "LoneBander",
    Keywords::BANDING,
    &[Ability::rule_change(&ONLY_ALONE)]
);
creature!(
    RECKLESS_LONER,
    "RecklessLoner",
    Keywords::NONE,
    &[
        Ability::rule_change(&ONLY_ALONE),
        Ability::rule_change(&MUST_ATTACK),
    ]
);
// It must attack twice over, so its attack obeys more than one Reckless creature's does.
creature!(
    WILD_LONER,
    "WildLoner",
    Keywords::NONE,
    &[
        Ability::rule_change(&ONLY_ALONE),
        Ability::rule_change(&MUST_ATTACK),
        Ability::rule_change(&MUST_ATTACK),
    ]
);
// Under both rules it can't attack at all.
creature!(
    SHY_LONER,
    "ShyLoner",
    Keywords::NONE,
    &[
        Ability::rule_change(&ONLY_ALONE),
        Ability::rule_change(&NOT_ALONE),
    ]
);
// "Whenever this creature attacks a player and isn't blocked, that player loses 5 life."
creature!(
    SNEAK,
    "Sneak",
    Keywords::NONE,
    &[
        Ability::triggered(&Trigger::ATTACKS_A_PLAYER_AND_ISNT_BLOCKED)
            .effect(&lose_life(that_player(), 5))
    ]
);
/// "Creatures can't attack you unless their controller pays {1} for each of them."
static TOLL: CardDef = vellum_card::card(
    "Toll",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&ATTACK_COST)])],
);
/// The same of attacking planeswalkers too.
static GATE: CardDef = vellum_card::card(
    "Gate",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&WALKER_COST)])],
);
static ISLE: CardDef = vellum_card::card(
    "Isle",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[Ability::tap_for_mana(BLUE)])],
);

static CARDS: CardTable = CardTable::new(&[
    &PLAIN,
    &BANDER,
    &SHY,
    &RECKLESS,
    &SQUAD,
    &FOLLOWER,
    &LONER,
    &LONE_BANDER,
    &RECKLESS_LONER,
    &WILD_LONER,
    &SHY_LONER,
    &SNEAK,
    &TOLL,
    &GATE,
    &ISLE,
    &WALKER,
]);

const CREATURES: [&str; 11] = [
    "Plain",
    "Bander",
    "Shy",
    "Reckless",
    "Loner",
    "LoneBander",
    "RecklessLoner",
    "WildLoner",
    "ShyLoner",
    "Squad",
    "Follower",
];

fn game(seed: u64) -> Game {
    let mut deck: Vec<(u8, &str)> = CREATURES.iter().map(|&name| (3, name)).collect();
    deck.extend([
        (3, "Sneak"),
        (2, "Toll"),
        (2, "Gate"),
        (6, "Isle"),
        (2, "Walker"),
    ]);
    let deck: &Decklist = &deck;
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [deck, deck]).expect("a test table");
    Game::with_table(t, seed)
}

/// The places in `creatures` of the attackers offered to a player with them, and whether the player
/// may declare none.
fn offered(creatures: &[&'static str]) -> (Vec<usize>, bool) {
    let mut g = game(1);
    let slots: Vec<Slot> = creatures
        .iter()
        .map(|name| g.put(g.attacker, name))
        .collect();
    g.pass_to_combat();
    let d = g.expect(DecisionKind::Attacker);
    verify_all_paths(&g.s, &g.t);
    let offered = options(&d);
    let attackers = (0..slots.len())
        .filter(|&at| offered.contains(&Opt::attack(slots[at])))
        .collect();
    (attackers, offered.contains(&Opt::Done))
}

/// See CR 508.1c. A ruling on Master of Cruelties: "If you control another creature with an ability
/// that says it must attack if able, that creature must attack and Master of Cruelties won't be able
/// to."
#[test]
fn a_creature_that_only_attacks_alone_is_offered_until_another_must_attack() {
    assert_eq!(offered(&["Loner", "Plain"]), (vec![0, 1], true));
    assert_eq!(
        offered(&["Loner", "Reckless", "Plain"]),
        (vec![1, 2], false)
    );
    // It is no company for a creature that can't attack alone.
    assert_eq!(offered(&["Loner", "Shy"]), (vec![0], true));
    // Each obeys one requirement by attacking without the other, and two beat one.
    assert_eq!(offered(&["RecklessLoner", "Reckless"]), (vec![0, 1], false));
}

/// See CR 508.1d: attacking alone, it obeys two requirements, and any other attack obeys one. With
/// one legal declaration, nobody is asked.
#[test]
fn the_attack_that_obeys_the_most_requirements_may_be_of_one_creature() {
    let mut g = game(1);
    let wild = g.put(g.attacker, "WildLoner");
    let others = ["Reckless", "RecklessLoner", "Plain"].map(|name| g.put(g.attacker, name));
    g.pass_to_combat();
    g.finish_combat();
    assert!(g.s.object(wild).is_tapped());
    assert!(others.iter().all(|&slot| !g.s.object(slot).is_tapped()));
}

/// Once one creature is declared, a creature that only attacks alone can't be, and nothing can be
/// declared beside one.
#[test]
fn nothing_joins_a_creature_that_only_attacks_alone() {
    let mut g = game(2);
    let loner = g.put(g.attacker, "Loner");
    let plain = g.put(g.attacker, "Plain");
    let other = g.put(g.attacker, "Bander");
    g.pass_to_combat();
    g.pick(DecisionKind::Attacker, Opt::attack(plain));
    let d = g.expect(DecisionKind::Attacker);
    assert!(options(&d).contains(&Opt::attack(other)));
    assert!(!options(&d).contains(&Opt::attack(loner)));

    let mut g = game(2);
    let loner = g.put(g.attacker, "Loner");
    g.put(g.attacker, "Plain");
    g.put(g.attacker, "Bander");
    g.pass_to_combat();
    g.pick(DecisionKind::Attacker, Opt::attack(loner));
    // With one answer left the declaration ends by itself.
    g.finish_combat();
    assert_eq!(g.life(g.defender()), 19);
}

fn next_rng(rng: &mut u64) -> u64 {
    *rng ^= *rng << 13;
    *rng ^= *rng >> 7;
    *rng ^= *rng << 17;
    *rng
}

/// On 600 seeded boards of up to five attackers, half of them with a cost to attack, some lands and
/// a planeswalker to attack instead, every pick on a random way through the declaration is the
/// enumerating reference's.
#[test]
fn creatures_that_only_attack_alone_match_the_enumerating_reference() {
    let mut declared = 0;
    for seed in 0..600u64 {
        let mut rng = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(1);
        let mut g = game(seed);
        let (active, defender) = (g.attacker, g.defender());
        let mut counts = [0usize; CREATURES.len()];
        for _ in 0..=next_rng(&mut rng) % 5 {
            let mut i = (next_rng(&mut rng) as usize) % CREATURES.len();
            while counts[i] >= 3 {
                i = (i + 1) % CREATURES.len();
            }
            counts[i] += 1;
            g.put(active, CREATURES[i]);
        }
        if seed % 2 == 1 {
            for _ in 0..next_rng(&mut rng) % 5 {
                g.put(active, "Isle");
            }
            g.put(defender, "Toll");
            if next_rng(&mut rng).is_multiple_of(2) {
                g.put(defender, "Walker");
            }
            if next_rng(&mut rng).is_multiple_of(3) {
                g.put(defender, "Gate");
            }
        }
        while let Step::Decide(d) = next(&mut g.s, &g.t, &mut g.x, &mut Replay) {
            let pick = match d.kind {
                DecisionKind::Attacker | DecisionKind::AttackTarget => {
                    if d.kind == DecisionKind::Attacker {
                        declared += 1;
                    }
                    check_references(&g.s, &g.t).unwrap_or_else(|v| panic!("seed {seed}: {v:?}"));
                    (next_rng(&mut rng) as usize) % d.len()
                }
                DecisionKind::Priority if g.s.turn().step() <= TurnStep::DeclareAttackers => 0,
                _ => break,
            };
            apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(pick as u16));
        }
    }
    assert!(declared >= 400, "{declared} picks were checked");
}

/// See CR 508.3a and CR 509.3g: attacking the player triggers it, and attacking their planeswalker
/// or being blocked does not.
#[test]
fn attacks_a_player_and_isnt_blocked_leaves_planeswalkers_out() {
    for at_walker in [false, true] {
        let mut g = game(3);
        let sneak = g.put(g.attacker, "Sneak");
        let walker = g.put(g.defender(), "Walker");
        g.pass_to_combat();
        g.pick(DecisionKind::Attacker, Opt::attack(sneak));
        g.pick(
            DecisionKind::AttackTarget,
            Opt::Defender(at_walker.then_some(walker)),
        );
        g.finish_combat();
        // Its 1 power of combat damage is dealt to the player too.
        assert_eq!(g.life(g.defender()), if at_walker { 20 } else { 14 });
    }
    let mut g = game(4);
    let sneak = g.put(g.attacker, "Sneak");
    let blocker = g.put(g.defender(), "Plain");
    g.pass_to_combat();
    g.pick(DecisionKind::Attacker, Opt::attack(sneak));
    g.pick(DecisionKind::Blocker, Opt::Block(blocker));
    g.finish_combat();
    assert_eq!(g.life(g.defender()), 20);
}
