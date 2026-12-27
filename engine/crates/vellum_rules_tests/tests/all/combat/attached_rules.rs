//! Combat rules that an Aura makes of the creature it enchants, with test-only cards: "Enchanted
//! creature can't attack alone." and "Enchanted creature blocks each combat if able." Each is
//! read of the creature the Aura is attached to as attackers or blockers are declared, whoever
//! controls either, and the declarations are compared with the independent enumerating
//! reference (`crate::facade::reference::verify_all_paths`).

use super::{Game, options, stop_at};
use crate::facade::card::{
    Ability, CardDef, Condition, Face, Keywords, ManaCost, ManaSet, Objects, Players, RuleChange,
    Subtype, Subtypes, TargetSpec, Types,
};
use crate::facade::filter::Filter;
use crate::facade::ids::{Seat, Slot};
use crate::facade::reference::{check_references, verify_all_paths};
use crate::facade::state::{Pending, Zone};
use crate::facade::zone::Place;
use crate::facade::{
    Candidates, CardTable, Choice, Decision, DecisionKind, Decklist, GameTable, Opt, PlayerSet,
    Replay, Step, TurnStep, apply, combat, next,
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

const fn not_alone(creatures: Objects) -> RuleChange {
    rule(Governed::Alone {
        attack: true,
        block: false,
        creatures,
    })
}

static HOST_NOT_ALONE: RuleChange = not_alone(Objects::AttachedTo);
static HOST_BLOCKS: RuleChange = rule(Governed::BlocksAnyIfAble(Objects::AttachedTo));
static HOST_BLOCKS_NOT_ALONE: RuleChange = rule(Governed::Alone {
    attack: false,
    block: true,
    creatures: Objects::AttachedTo,
});
static NOT_ALONE: RuleChange = not_alone(Objects::This);
static BLOCKS: RuleChange = rule(Governed::BlocksAnyIfAble(Objects::This));
static MUST_ATTACK: RuleChange = rule(Governed::MustAttack(Objects::This));
static MUST_BE_BLOCKED: RuleChange = rule(Governed::MustBeBlocked(Objects::This));
static BLOCK_COST: RuleChange = RuleChange {
    players: Players::EachPlayer,
    ..rule(Governed::BlockCost(ManaCost::generic(1)))
};
static ATTACK_COST: RuleChange = rule(Governed::AttackCost(ManaCost::generic(1)));

static ENCHANT: TargetSpec = TargetSpec::creature();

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
macro_rules! aura {
    ($name:ident, $text:literal, $rule:expr) => {
        static $name: CardDef = vellum_card::card(
            $text,
            &[Face::EMPTY
                .types(Types::ENCHANTMENT)
                .subtypes(Subtypes::of(&[Subtype::Aura]))
                .abilities(&[
                    Ability::spell().target(&ENCHANT),
                    Ability::rule_change($rule),
                ])],
        );
    };
}

creature!(PLAIN, "Plain", Keywords::NONE, &[]);
creature!(FLIER, "Flier", Keywords::FLYING, &[]);
creature!(MENACER, "Menacer", Keywords::MENACE, &[]);
creature!(
    SHY,
    "Shy",
    Keywords::NONE,
    &[Ability::rule_change(&NOT_ALONE)]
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
    PREY,
    "Prey",
    Keywords::NONE,
    &[Ability::rule_change(&MUST_BE_BLOCKED)]
);
// "As long as this creature is attacking, creatures can't block unless their controller pays {1}
// for each of those creatures."
creature!(
    USHER,
    "Usher",
    Keywords::NONE,
    &[Ability::rule_change(&BLOCK_COST).only_if(&Condition::Is(Objects::This, Filter::Attacking))]
);
aura!(LEASH, "Leash", &HOST_NOT_ALONE);
aura!(PROD, "Prod", &HOST_BLOCKS);
aura!(HUDDLE, "Huddle", &HOST_BLOCKS_NOT_ALONE);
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
        .abilities(&[Ability::tap_for_mana(ManaSet {
            colors: 1 << 1,
            amount: 1,
        })])],
);

static CARDS: CardTable = CardTable::new(&[
    &PLAIN, &FLIER, &MENACER, &SHY, &EAGER, &RECKLESS, &PREY, &USHER, &LEASH, &PROD, &HUDDLE,
    &TOLL, &ISLE,
]);
const DECK: &Decklist = &[
    (4, "Plain"),
    (3, "Flier"),
    (2, "Menacer"),
    (2, "Shy"),
    (2, "Eager"),
    (3, "Reckless"),
    (2, "Prey"),
    (1, "Usher"),
    (3, "Leash"),
    (3, "Prod"),
    (2, "Huddle"),
    (1, "Toll"),
    (4, "Isle"),
];

fn game(seed: u64) -> Game {
    let t =
        GameTable::new(Format::CONSTRUCTED, &CARDS, [DECK, DECK]).expect("attached rules table");
    Game::with_table(t, seed)
}

/// Puts `player`'s Aura named `name` onto the battlefield attached to `host`.
fn enchant(g: &mut Game, player: Seat, name: &str, host: Slot) -> Slot {
    let aura = g.put(player, name);
    attach(g, aura, host);
    aura
}

fn attach(g: &mut Game, aura: Slot, host: Slot) {
    g.s.board().attach(aura, host);
    crate::facade::rederive(&mut g.s, &g.t).unwrap();
}

/// Destroys the permanent in `slot`.
fn remove(g: &mut Game, slot: Slot) {
    let mut sink = crate::facade::replacement::event::Sink::off();
    g.s.move_object(&mut sink, slot, Zone::Graveyard, Place::Top)
        .unwrap();
    crate::facade::rederive(&mut g.s, &g.t).unwrap();
}

/// The declaration of attackers as it is asked for, or `None` if the game passes it over because
/// no creature can attack.
fn attack_asked(g: &mut Game) -> Option<Vec<Opt>> {
    g.pass_to_combat();
    let d = g.decide();
    (d.kind == DecisionKind::Attacker && g.s.turn().number() == 1).then(|| {
        verify_all_paths(&g.s, &g.t);
        options(&d)
    })
}

/// The blockers offered once `attackers` attack, asked for even where only one answer is legal.
fn blocks_asked(g: &mut Game, attackers: &[Slot]) -> Vec<Opt> {
    g.pass_to_combat();
    for &attacker in attackers {
        g.pick(DecisionKind::Attacker, Opt::attack(attacker));
    }
    stop_at(g, TurnStep::DeclareAttackers);
    ask_again(g)
}

/// The blockers offered now.
fn ask_again(g: &mut Game) -> Vec<Opt> {
    g.s.ask(Pending::DeclareBlockers {
        blocker: None,
        done: PlayerSet::default(),
        most: u8::MAX,
    });
    verify_all_paths(&g.s, &g.t);
    options(&combat::block_decision(&g.s, &g.t, None).unwrap())
}

/// See CR 508.1c. The Aura is the opponent's, and it is the creature's controller whom it
/// restricts.
#[test]
fn an_enchanted_creature_attacks_only_with_another() {
    let mut g = game(1);
    let (me, them) = (g.attacker, g.defender());
    let host = g.put(me, "Plain");
    enchant(&mut g, them, "Leash", host);
    assert_eq!(attack_asked(&mut g), None);

    let mut g = game(1);
    let host = g.put(me, "Plain");
    let other = g.put(me, "Plain");
    enchant(&mut g, them, "Leash", host);
    let asked = attack_asked(&mut g).expect("two creatures can attack");
    assert!(asked.contains(&Opt::Done), "{asked:?}");
    assert!(asked.contains(&Opt::attack(host)), "{asked:?}");
    assert!(asked.contains(&Opt::attack(other)), "{asked:?}");
    // Once the enchanted creature attacks, the declaration can't end without the other.
    g.pick(DecisionKind::Attacker, Opt::attack(host));
    stop_at(&mut g, TurnStep::DeclareAttackers);
    assert!(g.s.object(other).is_attacking());
}

/// A ruling on Sightless Brawler: two creatures that can't attack alone can attack together.
#[test]
fn two_enchanted_creatures_attack_together() {
    let mut g = game(2);
    let me = g.attacker;
    let hosts = [g.put(me, "Plain"), g.put(me, "Flier")];
    for host in hosts {
        enchant(&mut g, me, "Leash", host);
    }
    let asked = attack_asked(&mut g).expect("two creatures can attack");
    assert!(asked.contains(&Opt::Done), "{asked:?}");
    g.pick(DecisionKind::Attacker, Opt::attack(hosts[0]));
    stop_at(&mut g, TurnStep::DeclareAttackers);
    assert!(hosts.iter().all(|&host| g.s.object(host).is_attacking()));
}

/// The restriction is on the declaration (see CR 508.1c), so a creature whose company leaves
/// combat goes on attacking.
#[test]
fn an_enchanted_creature_goes_on_attacking_once_the_other_has_left() {
    let mut g = game(3);
    let me = g.attacker;
    let host = g.put(me, "Plain");
    let other = g.put(me, "Flier");
    enchant(&mut g, me, "Leash", host);
    g.pass_to_combat();
    g.pick(DecisionKind::Attacker, Opt::attack(host));
    stop_at(&mut g, TurnStep::DeclareAttackers);
    remove(&mut g, other);
    g.finish_combat();
    assert_eq!(g.life(g.defender()), 19);
}

/// See CR 508.1d: a creature is not required to attack where its company would have to pay.
#[test]
fn an_enchanted_creature_with_a_cost_to_attack_needs_mana_for_both() {
    for (lands, can) in [(1, false), (2, true)] {
        let mut g = game(4);
        let (me, them) = (g.attacker, g.defender());
        let host = g.put(me, "Reckless");
        g.put(me, "Shy");
        enchant(&mut g, me, "Leash", host);
        g.put(them, "Toll");
        for _ in 0..lands {
            g.put(me, "Isle");
        }
        let asked = attack_asked(&mut g);
        assert_eq!(asked.is_some(), can, "{lands} lands: {asked:?}");
        assert!(asked.is_none_or(|asked| asked.contains(&Opt::Done)));
    }
}

/// See CR 509.1c. One block obeys the requirement, whichever attacker it is of.
#[test]
fn an_enchanted_creature_must_block_one_of_two_attackers() {
    let mut g = game(5);
    let (me, them) = (g.attacker, g.defender());
    let attackers = [g.put(me, "Plain"), g.put(me, "Shy")];
    let host = g.put(them, "Plain");
    let free = g.put(them, "Flier");
    enchant(&mut g, me, "Prod", host);
    let asked = blocks_asked(&mut g, &attackers);
    assert_eq!(asked.len(), 2, "{asked:?}");
    assert!(asked.contains(&Opt::Block(host)) && asked.contains(&Opt::Block(free)));

    combat::choose_blocker(&mut g.s, &g.t, &mut g.x.events, Opt::Block(host)).unwrap();
    let aim = combat::block_decision(&g.s, &g.t, Some(host)).unwrap();
    let Candidates::Objects(targets) = aim.candidates else {
        panic!("expected block targets");
    };
    assert_eq!(targets.count(), 2, "either attacker will do");
    combat::block_attacker(&mut g.s, &g.t, &mut g.x.events, attackers[1]).unwrap();
    let asked = options(&combat::block_decision(&g.s, &g.t, None).unwrap());
    assert!(asked.contains(&Opt::Done), "one block is enough: {asked:?}");
}

/// A creature that can't block any attacker is not made to, nor is another creature in its place.
#[test]
fn an_enchanted_creature_with_nothing_it_can_block_obeys_nothing() {
    let mut g = game(6);
    let (me, them) = (g.attacker, g.defender());
    let attacker = g.put(me, "Flier");
    let host = g.put(them, "Plain");
    let free = g.put(them, "Flier");
    enchant(&mut g, me, "Prod", host);
    let asked = blocks_asked(&mut g, &[attacker]);
    assert_eq!(asked, [Opt::Done, Opt::Block(free)]);

    // Nor is a tapped one.
    let mut g = game(6);
    let attacker = g.put(me, "Plain");
    let host = g.put(them, "Plain");
    enchant(&mut g, me, "Prod", host);
    g.s.board().set_tapped(host, true);
    assert_eq!(blocks_asked(&mut g, &[attacker]), [Opt::Done]);
}

/// See CR 509.1c: "If a creature can't block unless a player pays a cost, that player is not
/// required to pay that cost".
#[test]
fn an_enchanted_creature_is_not_made_to_pay_to_block() {
    let mut g = game(7);
    let (me, them) = (g.attacker, g.defender());
    let attacker = g.put(me, "Usher");
    let host = g.put(them, "Plain");
    enchant(&mut g, me, "Prod", host);
    g.put(them, "Isle");
    let asked = blocks_asked(&mut g, &[attacker]);
    assert_eq!(asked, [Opt::Done, Opt::Block(host)]);
}

/// The requirement lasts only while the Aura is attached: once it has moved, it is the new
/// host that must block, and once it has left, no creature.
#[test]
fn the_requirement_follows_the_aura_during_combat() {
    let mut g = game(8);
    let (me, them) = (g.attacker, g.defender());
    let attacker = g.put(me, "Plain");
    let hosts = [g.put(them, "Plain"), g.put(them, "Flier")];
    let prod = enchant(&mut g, me, "Prod", hosts[0]);
    assert!(!blocks_asked(&mut g, &[attacker]).contains(&Opt::Done));

    attach(&mut g, prod, hosts[1]);
    assert!(!ask_again(&mut g).contains(&Opt::Done));
    combat::choose_blocker(&mut g.s, &g.t, &mut g.x.events, Opt::Block(hosts[1])).unwrap();
    combat::block_attacker(&mut g.s, &g.t, &mut g.x.events, attacker).unwrap();
    let asked = options(&combat::block_decision(&g.s, &g.t, None).unwrap());
    assert!(asked.contains(&Opt::Done), "the new host blocks: {asked:?}");

    // A block already declared stands when the Aura leaves.
    remove(&mut g, prod);
    assert!(g.s.object(hosts[1]).is_blocking());
}

#[test]
fn an_aura_that_left_after_attackers_were_declared_requires_no_block() {
    let mut g = game(9);
    let (me, them) = (g.attacker, g.defender());
    let attacker = g.put(me, "Plain");
    let host = g.put(them, "Plain");
    let prod = enchant(&mut g, me, "Prod", host);
    assert_eq!(blocks_asked(&mut g, &[attacker]), [Opt::Block(host)]);
    remove(&mut g, prod);
    assert_eq!(ask_again(&mut g), [Opt::Done, Opt::Block(host)]);
}

fn next_rng(rng: &mut u64) -> u64 {
    *rng ^= *rng << 13;
    *rng ^= *rng >> 7;
    *rng ^= *rng << 17;
    *rng
}

/// Answers priority until `kind` is asked in this turn.
fn reach(g: &mut Game, rng: &mut u64, kind: DecisionKind) -> Option<Decision> {
    loop {
        match next(&mut g.s, &g.t, &mut g.x, &mut Replay) {
            Step::Decide(_) if g.s.turn().number() > 1 => return None,
            Step::Decide(d) if d.kind == kind => return Some(d),
            Step::Decide(d) => {
                let pick = match d.kind {
                    DecisionKind::Priority => 0,
                    _ => next_rng(rng) % d.len() as u64,
                };
                apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(pick as u16));
            }
            Step::Over(_) => return None,
        }
    }
}

/// On seeded boards where one to four Auras of either player enchant random creatures, two on one
/// creature among them, each declaration offered is a legal one of the reference and each legal
/// one is offered.
#[test]
fn rules_of_an_enchanted_creature_match_the_enumerating_reference() {
    const CREATURES: [&str; 8] = [
        "Plain", "Flier", "Menacer", "Shy", "Eager", "Reckless", "Prey", "Usher",
    ];
    const AURAS: [&str; 3] = ["Leash", "Prod", "Huddle"];
    let (mut attacks, mut blocks) = (0, 0);
    for seed in 0..300u64 {
        let mut rng = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(1);
        let mut g = game(seed);
        let seats = [g.attacker, g.defender()];
        let mut creatures = Vec::new();
        for seat in seats {
            for _ in 0..=next_rng(&mut rng) % 3 {
                let name = CREATURES[(next_rng(&mut rng) % 8) as usize];
                if !g.cards(seat, name).is_empty() {
                    creatures.push(g.put(seat, name));
                }
            }
            for _ in 0..next_rng(&mut rng) % 3 {
                g.put(seat, "Isle");
            }
        }
        if next_rng(&mut rng).is_multiple_of(6) {
            g.put(seats[1], "Toll");
        }
        for _ in 0..=next_rng(&mut rng) % 4 {
            let seat = seats[(next_rng(&mut rng) % 2) as usize];
            let name = AURAS[(next_rng(&mut rng) % 3) as usize];
            let host = creatures[(next_rng(&mut rng) % creatures.len() as u64) as usize];
            if !g.cards(seat, name).is_empty() {
                enchant(&mut g, seat, name, host);
            }
        }
        if reach(&mut g, &mut rng, DecisionKind::Attacker).is_some() {
            // The walk of every path does not derive characteristics between picks, which an
            // attacking Usher's condition needs, so with one only this question is compared.
            if (creatures.iter()).any(|&slot| g.s.definition_name(&g.t, slot) == "Usher") {
                check_references(&g.s, &g.t).unwrap_or_else(|v| panic!("seed {seed}: {v:?}"));
            } else {
                verify_all_paths(&g.s, &g.t);
            }
            attacks += 1;
        }
        if g.s.turn().number() == 1 && reach(&mut g, &mut rng, DecisionKind::Blocker).is_some() {
            verify_all_paths(&g.s, &g.t);
            blocks += 1;
        }
    }
    assert!(
        attacks >= 150 && blocks >= 80,
        "{attacks} attacks, {blocks} blocks"
    );
}
