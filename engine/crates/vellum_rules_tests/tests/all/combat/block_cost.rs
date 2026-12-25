//! Costs to block, as "As long as this creature is attacking, creatures can't block unless their
//! controller pays {1} for each of those creatures." makes one, with test-only cards: which
//! blockers are offered, the payment once they are chosen, and the independent enumerating
//! reference (`crate::facade::reference::verify_all_paths`) on seeded boards.

use super::Game;
use crate::facade::card::{
    Ability, CardDef, Condition, Face, Keywords, ManaCost, ManaSet, Objects, Players, RuleChange,
    Types,
};
use crate::facade::filter::Filter;
use crate::facade::ids::{Seat, Slot};
use crate::facade::profile::{Breakpoint, Payment};
use crate::facade::reference::{check_references, verify_all_paths};
use crate::facade::state::Pending;
use crate::facade::{
    CardTable, Choice, Decision, DecisionKind, Decklist, GameTable, Opt, PlayerSet, Profile,
    Replay, Step, TurnStep, apply, next,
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

static BLOCK_COST: RuleChange = RuleChange {
    players: Players::EachPlayer,
    ..rule(Governed::BlockCost(ManaCost::generic(1)))
};
static LURES: RuleChange = rule(Governed::MustBlock(Objects::This));
static ALONE: RuleChange = rule(Governed::Alone {
    attack: false,
    block: true,
    creatures: Objects::This,
});

/// Blue mana, which the land and the mana creature make.
const BLUE: ManaSet = ManaSet {
    colors: 1 << 1,
    amount: 1,
};

/// Red mana, which the second kind of land makes.
const RED: ManaSet = ManaSet {
    colors: 1 << 3,
    amount: 1,
};

const fn creature(keywords: Keywords, abilities: &'static [Ability]) -> Face {
    Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(1, 4)
        .keywords(keywords)
        .abilities(abilities)
}

static USHER: CardDef = vellum_card::card(
    "Usher",
    &[creature(
        Keywords::NONE,
        &[Ability::rule_change(&BLOCK_COST)
            .only_if(&Condition::Is(Objects::This, Filter::Attacking))],
    )],
);
static PLAIN: CardDef = vellum_card::card("Plain", &[creature(Keywords::NONE, &[])]);
static MENACER: CardDef = vellum_card::card("Menacer", &[creature(Keywords::MENACE, &[])]);
static BAIT: CardDef = vellum_card::card(
    "Bait",
    &[creature(Keywords::NONE, &[Ability::rule_change(&LURES)])],
);
static DORK: CardDef = vellum_card::card(
    "Dork",
    &[creature(Keywords::NONE, &[Ability::tap_for_mana(BLUE)])],
);
static SHY: CardDef = vellum_card::card(
    "Shy",
    &[creature(Keywords::NONE, &[Ability::rule_change(&ALONE)])],
);
static ISLE: CardDef = vellum_card::card(
    "Isle",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[Ability::tap_for_mana(BLUE)])],
);

static PEAK: CardDef = vellum_card::card(
    "Peak",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[Ability::tap_for_mana(RED)])],
);

static CARDS: CardTable =
    CardTable::new(&[&USHER, &PLAIN, &MENACER, &BAIT, &DORK, &SHY, &ISLE, &PEAK]);
const DECK: &Decklist = &[
    (2, "Usher"),
    (4, "Plain"),
    (3, "Menacer"),
    (2, "Bait"),
    (4, "Dork"),
    (3, "Shy"),
    (6, "Isle"),
    (1, "Peak"),
];

fn game(seed: u64) -> Game {
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [DECK, DECK]).expect("block cost table");
    Game::with_table(t, seed)
}

/// Attacks with every creature, passing priority, until something else is asked than an attack:
/// that decision, or `None` once combat damage is dealt.
fn attack_with_all(g: &mut Game) -> Option<Decision> {
    loop {
        match next(&mut g.s, &g.t, &mut g.x, &mut Replay) {
            Step::Decide(d) if d.kind == DecisionKind::Priority => {
                if g.s.turn().step() > TurnStep::DeclareBlockers {
                    return None;
                }
                apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(0));
            }
            // Blocked unasked, the attack is over, and the game went on to the next turn.
            Step::Decide(_) if g.s.turn().number() > 1 => return None,
            // The last option is a creature while one is left.
            Step::Decide(d) if d.kind == DecisionKind::Attacker => {
                let last = d.len() - 1;
                apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(last as u16));
            }
            Step::Decide(d) => return Some(d),
            Step::Over(o) => panic!("the game ended: {o:?}"),
        }
    }
}

fn options(d: &Decision) -> Vec<Opt> {
    (0..d.len() as u16)
        .filter_map(|i| d.candidates.option(Choice(i)))
        .collect()
}

fn choose(g: &mut Game, d: &Decision, opt: Opt) {
    let i = options(d)
        .iter()
        .position(|&o| o == opt)
        .unwrap_or_else(|| panic!("{opt:?} not offered: {d:?}"));
    apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(i as u16));
}

fn tapped(g: &Game, player: Seat) -> usize {
    (g.s.battlefield().iter())
        .filter(|&&slot| g.s.controller(slot) == player && g.s.object(slot).is_tapped())
        .count()
}

fn blocking(g: &Game) -> usize {
    (g.s.battlefield().iter())
        .filter(|&&slot| g.s.object(slot).is_blocking())
        .count()
}

/// The cost lasts "as long as this creature is attacking", so one that stays home waives no
/// requirement: a creature able to block the Bait does so.
#[test]
fn a_creature_must_still_block_while_the_one_with_the_cost_stays_home() {
    let mut g = game(6);
    let (active, defender) = (g.attacker, g.defender());
    g.put(active, "Bait");
    g.put(defender, "Usher");
    let blocker = g.put(defender, "Plain");
    if let Some(d) = attack_with_all(&mut g) {
        assert_eq!(d.kind, DecisionKind::Blocker);
        assert!(!options(&d).contains(&Opt::Done), "{d:?}");
        assert!(options(&d).contains(&Opt::Block(blocker)));
        verify_all_paths(&g.s, &g.t);
    } else {
        assert_eq!(blocking(&g), 2, "both creatures block unasked");
    }
}

/// Under manual payment the cost to block is paid one source at a time, by the defending player,
/// once their blockers are chosen.
#[test]
fn under_manual_payment_the_cost_to_block_is_paid_one_source_at_a_time() {
    let mut g = game(5);
    let (active, defender) = (g.attacker, g.defender());
    g.put(active, "Usher");
    g.put(active, "Plain");
    let blockers: [Slot; 2] = [g.put(defender, "Plain"), g.put(defender, "Plain")];
    let isle = g.put(defender, "Isle");
    let peak = g.put(defender, "Peak");
    g.s.set_profile(Profile {
        payment: Payment::Manual,
        breakpoint: Some(Breakpoint {
            turn: 1,
            step: TurnStep::PostcombatMain,
        }),
        ..Profile::EXACT
    });
    let mut d = attack_with_all(&mut g).expect("a block to declare");
    for blocker in blockers {
        assert_eq!((d.kind, d.player), (DecisionKind::Blocker, defender));
        choose(&mut g, &d, Opt::Block(blocker));
        let Step::Decide(target) = next(&mut g.s, &g.t, &mut g.x, &mut Replay) else {
            panic!("the attacker to block");
        };
        assert_eq!(target.kind, DecisionKind::BlockTarget);
        apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(0));
        d = match next(&mut g.s, &g.t, &mut g.x, &mut Replay) {
            Step::Decide(d) => d,
            Step::Over(o) => panic!("the game ended: {o:?}"),
        };
    }
    // Every creature blocks, so the declaration ends unasked, and {2} is owed.
    let owes = |g: &Game, n| {
        *g.s.pending()
            == Pending::PayingToBlock {
                remaining: ManaCost::generic(n),
                done: PlayerSet::NOBODY,
            }
    };
    assert!(owes(&g, 2), "{:?}", g.s.pending());
    assert_eq!((d.kind, d.player), (DecisionKind::ManaPayment, defender));
    let from_isle = (options(&d).into_iter())
        .find(|o| matches!(o, Opt::Mana { slot, .. } if *slot == isle))
        .expect("the Isle is offered");
    choose(&mut g, &d, from_isle);
    assert!(owes(&g, 1), "{:?}", g.s.pending());
    // The other land is the one source left, so it pays unasked.
    assert!(attack_with_all(&mut g).is_none());
    assert!(g.s.object(peak).is_tapped());
}

fn next_rng(rng: &mut u64) -> u64 {
    *rng ^= *rng << 13;
    *rng ^= *rng >> 7;
    *rng ^= *rng << 17;
    *rng
}

/// On seeded boards of attackers that make blocking cost mana, must be blocked or have menace,
/// and defenders that make mana or can't block alone: the blockers offered are exactly those of
/// the legal declarations the enumerating reference finds, no player is asked who can't pay for
/// one, and any declaration played to its end is paid for, {1} an Usher for each creature.
#[test]
fn no_blocker_is_offered_whose_cost_cannot_be_paid_on_200_seeded_boards() {
    const ATTACKERS: [&str; 3] = ["Plain", "Menacer", "Bait"];
    const BLOCKERS: [&str; 3] = ["Plain", "Dork", "Shy"];
    let mut declared = 0;
    for seed in 0..200u64 {
        let mut rng = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(1);
        let mut g = game(seed);
        let (active, defender) = (g.attacker, g.defender());
        let ushers = (next_rng(&mut rng) % 3) as usize;
        for _ in 0..ushers {
            g.put(active, "Usher");
        }
        for _ in 0..=next_rng(&mut rng) % 2 {
            g.put(active, ATTACKERS[(next_rng(&mut rng) % 3) as usize]);
        }
        for _ in 0..=next_rng(&mut rng) % 3 {
            g.put(defender, BLOCKERS[(next_rng(&mut rng) % 3) as usize]);
        }
        for _ in 0..next_rng(&mut rng) % 5 {
            g.put(defender, "Isle");
        }
        let Some(first) = attack_with_all(&mut g) else {
            // With no Usher, a creature that must block may do so unasked, and the game goes on to
            // the next turn, where the defender's creatures attack.
            if ushers > 0 && g.s.turn().number() == 1 {
                assert_eq!((blocking(&g), tapped(&g, defender)), (0, 0), "seed {seed}");
            }
            continue;
        };
        assert_eq!(first.kind, DecisionKind::Blocker, "seed {seed}");
        declared += 1;
        verify_all_paths(&g.s, &g.t);
        // Stops the game once the blockers are declared, while they are blocking.
        g.s.set_profile(Profile {
            breakpoint: Some(Breakpoint {
                turn: g.s.turn().number(),
                step: TurnStep::DeclareBlockers,
            }),
            ..Profile::EXACT
        });
        while let Step::Decide(d) = next(&mut g.s, &g.t, &mut g.x, &mut Replay) {
            let pick = match d.kind {
                DecisionKind::Blocker | DecisionKind::BlockTarget => {
                    check_references(&g.s, &g.t).unwrap_or_else(|v| panic!("seed {seed}: {v:?}"));
                    next_rng(&mut rng) % u64::from(d.len() as u16)
                }
                DecisionKind::PaymentPlan => 0,
                _ => break,
            };
            apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(pick as u16));
        }
        assert_eq!(g.s.turn().step(), TurnStep::DeclareBlockers, "seed {seed}");
        assert_eq!(
            tapped(&g, defender),
            ushers * blocking(&g),
            "seed {seed}: the mana tapped is the cost"
        );
    }
    assert!(
        declared >= 100,
        "only {declared} boards asked for a declaration"
    );
}
