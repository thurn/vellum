//! A defending team blocks as one, where teams share their turns ([CR 805.10d]): "The defending team
//! has one combined block, and that set of blocking creatures must be legal as a whole." The team of P0
//! attacks in every game.
//!
//! [CR 805.10d]: https://yawgatog.com/resources/magic-rules/#R80510d

use vellum_card::effect::build::{gain_life, you};
use vellum_card::prelude::blocked_by;
use vellum_card::{
    Ability, Amount, BlockedBy, CardDef, Condition, Cost, CostPart, Face, Filter, Governed,
    Keywords, ManaCost, ManaSet, Objects, Players, RuleChange, Trigger, Types, When,
};
use vellum_kernel::Number as _;
use vellum_kernel::format::{Format, FormatRules, SeatRange, TeamRules, Teams};
use vellum_module_testing::teams::TWO_HEADED_GIANT;

use super::{Slot, Table};
use crate::LAND;
use crate::facade::ids::Seat;
use crate::facade::reference::verify_all_paths;
use crate::facade::state::{TurnStep, Zone};
use crate::facade::{CardTable, Decision, DecisionKind, Decklist, Large, Opt};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const P2: Seat = Seat::P2;
const P3: Seat = Seat::P3;
const P4: Seat = Seat::P4;
const P5: Seat = Seat::P5;

const TWO_TEAMS: [u8; Seat::MAX] = [0, 0, 1, 1, 0, 0];

/// Teams that share their turns and nothing else, so that a player can lose without their team.
const fn sharing_turns(seats: u8, of_seat: [u8; Seat::MAX]) -> Format {
    let rules = TWO_HEADED_GIANT.rules();
    let Teams::Of(teams) = rules.teams else {
        panic!("a format of teams");
    };
    Format::new(FormatRules {
        seats: SeatRange {
            min: seats,
            max: seats,
        },
        teams: Teams::Of(TeamRules {
            of_seat,
            shared_totals: false,
            ..teams
        }),
        ..rules
    })
}

const TWO_AGAINST_TWO: Format = sharing_turns(4, TWO_TEAMS);
const THREE_TEAMS: Format = sharing_turns(6, [0, 0, 1, 1, 2, 2]);

const fn rule(what: Governed) -> RuleChange {
    RuleChange {
        players: Players::You,
        what,
        when: When::AsUsual,
    }
}

static AT_MOST_ONE: RuleChange = blocked_by(Objects::This, BlockedBy::AtMost(1));
static LURES: RuleChange = rule(Governed::MustBlock(Objects::This));
static MUST_BE_BLOCKED: RuleChange = rule(Governed::MustBeBlocked(Objects::This));
static BLOCKS: RuleChange = rule(Governed::BlocksAnyIfAble(Objects::This));
static NOT_ALONE: RuleChange = rule(Governed::Alone {
    attack: false,
    block: true,
    creatures: Objects::This,
});
static BLOCKS_TWO: RuleChange = rule(Governed::BlockAdditional(Objects::This, 1));
static TWO_BLOCKERS: RuleChange = RuleChange {
    players: Players::EachPlayer,
    ..rule(Governed::CombatLimit {
        attackers: None,
        blockers: Some(2),
    })
};
/// "Creatures can't block unless their controller pays {1} for each of those creatures."
static TAX: RuleChange = RuleChange {
    players: Players::EachPlayer,
    ..rule(Governed::BlockCost(ManaCost::generic(1)))
};
/// "This creature can't block creatures with power 1 or greater unless you pay {1}."
static STRONG_COST: RuleChange = rule(Governed::BlockCostAgainst {
    blockers: Objects::This,
    attackers: &const { vellum_card::filter::stat::power_at_least(1) },
    cost: &CostPart::GenericFor(&Amount::Fixed(1)),
});
/// "The attacking player chooses how each creature blocks each combat."
static THEY_CHOOSE: RuleChange = RuleChange {
    players: Players::EachPlayer,
    ..rule(Governed::AttackerChoosesBlocks)
};
/// "This creature can't block unless you tap an untapped creature you control not declared as a blocking
/// creature this combat."
static TAPS: RuleChange = rule(Governed::AttackOrBlockCostPart(&CostPart::tap_n(
    Filter::Types(Types::CREATURE),
    1,
)));

macro_rules! creature {
    ($name:ident, $text:literal, $power:literal, $keywords:expr, $abilities:expr) => {
        static $name: CardDef = vellum_card::card(
            $text,
            &[Face::EMPTY
                .types(Types::CREATURE)
                .power_toughness($power, 9)
                .keywords($keywords)
                .abilities($abilities)],
        );
    };
}

creature!(PLAIN, "Plain", 0, Keywords::NONE, &[]);
creature!(BRUTE, "Brute", 1, Keywords::NONE, &[]);
creature!(FLIER, "Flier", 0, Keywords::FLYING, &[]);
creature!(MENACER, "Menacer", 0, Keywords::MENACE, &[]);
creature!(
    CAPPED,
    "Capped",
    0,
    Keywords::NONE,
    &[Ability::rule_change(&AT_MOST_ONE)]
);
creature!(
    BAIT,
    "Bait",
    0,
    Keywords::NONE,
    &[Ability::rule_change(&LURES)]
);
creature!(
    DARE,
    "Dare",
    0,
    Keywords::MENACE,
    &[Ability::rule_change(&LURES)]
);
creature!(
    PREY,
    "Prey",
    0,
    Keywords::NONE,
    &[Ability::rule_change(&MUST_BE_BLOCKED)]
);
creature!(
    HUNTED,
    "Hunted",
    0,
    Keywords::MENACE,
    &[Ability::rule_change(&MUST_BE_BLOCKED)]
);
creature!(
    EAGER,
    "Eager",
    0,
    Keywords::NONE,
    &[Ability::rule_change(&BLOCKS)]
);
creature!(
    SHY,
    "Shy",
    0,
    Keywords::NONE,
    &[Ability::rule_change(&NOT_ALONE)]
);
creature!(
    TWIN,
    "Twin",
    0,
    Keywords::NONE,
    &[Ability::rule_change(&BLOCKS_TWO)]
);
creature!(
    FAINT,
    "Faint",
    0,
    Keywords::NONE,
    &[Ability::rule_change(&STRONG_COST)]
);
creature!(
    ESCORTED,
    "Escorted",
    0,
    Keywords::NONE,
    &[Ability::rule_change(&TAPS)]
);
// "As long as this creature is attacking, creatures can't block unless their controller pays {1}
// for each of those creatures."
creature!(
    USHER,
    "Usher",
    0,
    Keywords::NONE,
    &[Ability::rule_change(&TAX).only_if(&Condition::Is(Objects::This, Filter::Attacking))]
);
creature!(
    HERALD,
    "Herald",
    0,
    Keywords::NONE,
    &[Ability::triggered(&Trigger::BLOCKS_OR_BECOMES_BLOCKED).effect(&gain_life(you(), 1))]
);

const fn enchantment(name: &'static str, face: &'static [Face; 1]) -> CardDef {
    vellum_card::card(name, face)
}
static GATE: CardDef = enchantment(
    "Gate",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&TWO_BLOCKERS)])],
);
static TITHE: CardDef = enchantment(
    "Tithe",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&TAX)])],
);
static CHIEF: CardDef = enchantment(
    "Chief",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&THEY_CHOOSE)])],
);
static FONT: CardDef = enchantment(
    "Font",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::activated(Cost::NONE).effect(&gain_life(you(), 1))])],
);
static ISLE: CardDef = enchantment(
    "Isle",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[Ability::tap_for_mana(ManaSet {
            colors: 1 << 1,
            amount: 1,
        })])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &PLAIN, &BRUTE, &FLIER, &MENACER, &CAPPED, &BAIT, &DARE, &PREY, &HUNTED, &EAGER, &SHY,
    &TWIN, &FAINT, &ESCORTED, &USHER, &HERALD, &GATE, &TITHE, &CHIEF, &ISLE, &FONT,
]);
const DECK: &Decklist = &[
    (20, "Test Land"),
    (4, "Plain"),
    (4, "Brute"),
    (4, "Flier"),
    (4, "Menacer"),
    (4, "Capped"),
    (4, "Bait"),
    (4, "Dare"),
    (4, "Prey"),
    (4, "Hunted"),
    (4, "Eager"),
    (4, "Shy"),
    (4, "Twin"),
    (4, "Faint"),
    (4, "Usher"),
    (4, "Escorted"),
    (4, "Herald"),
    (1, "Gate"),
    (1, "Tithe"),
    (1, "Chief"),
    (4, "Isle"),
    (1, "Font"),
];

/// A game in the first main phase of P0's team.
fn game(format: Format, seats: usize) -> Table {
    let mut g = super::deal(format, seats, &CARDS, DECK, (3, P0));
    // Whoever can do nothing with priority isn't asked.
    g.field(P0, "Font");
    g
}

fn two_teams() -> Table {
    game(TWO_HEADED_GIANT, 4)
}

fn done_offered(d: &Decision<Large>) -> bool {
    d.candidates.options().any(|opt| opt == Opt::Done)
}

/// The creatures that `d` offers as blockers.
fn offered(d: &Decision<Large>) -> Vec<Slot> {
    (d.candidates.options())
        .filter_map(|opt| match opt {
            Opt::Block(slot) => Some(slot),
            _ => None,
        })
        .collect()
}

impl Table {
    fn field(&mut self, player: Seat, name: &str) -> Slot {
        self.put(player, name, Zone::Battlefield)
    }

    /// Declares each of `attacks`, a creature and the player it attacks, and returns the first question
    /// once blockers are declared, or the first priority after it if nobody can block.
    fn attack_with(&mut self, attacks: &[(Slot, Seat)]) -> Decision<Large> {
        self.play_until(|s, d| {
            d.kind == DecisionKind::Attacker || s.turn().step() == TurnStep::DeclareAttackers
        });
        for &(creature, player) in attacks {
            let d = self.decide();
            assert_eq!(d.kind, DecisionKind::Attacker);
            self.pick(&d, |opt| opt == Opt::attack(creature));
            let aim = self.decide();
            self.pick(&aim, |opt| opt == Opt::AttackPlayer(player));
        }
        let d = self.decide();
        if d.kind == DecisionKind::Attacker {
            self.pick(&d, |opt| opt == Opt::Done);
        }
        self.play_until(|s, d| {
            d.kind == DecisionKind::Blocker || s.turn().step() > TurnStep::DeclareAttackers
        })
    }

    /// Has `player`, who is asked for a blocker, block `attacker` with `blocker`. Nobody is asked what
    /// it blocks if there is one attacker it can.
    fn block(&mut self, player: Seat, blocker: Slot, attacker: Slot) {
        let d = self.asked(player);
        self.pick(&d, |opt| opt == Opt::Block(blocker));
        let aim = self.decide();
        if aim.kind != DecisionKind::BlockTarget {
            assert!(self.blocks(blocker, attacker));
            return;
        }
        let at = (0..aim.len())
            .map(crate::facade::Choice::at)
            .find(|&at| aim.candidates.object(at) == Some(attacker))
            .expect("an attacker it can block");
        crate::facade::apply(
            &mut self.s,
            &self.t,
            &mut self.x,
            &mut crate::facade::Replay,
            at,
        );
    }

    /// The question for `player`'s next blocker.
    #[track_caller]
    fn asked(&mut self, player: Seat) -> Decision<Large> {
        let d = self.decide();
        assert_eq!((d.kind, d.player), (DecisionKind::Blocker, player));
        d
    }

    /// Ends `player`'s part if they are asked for more: with nothing left to choose, they aren't.
    fn finish(&mut self, player: Seat) {
        let d = self.decide();
        if (d.kind, d.player) == (DecisionKind::Blocker, player) {
            self.pick(&d, |opt| opt == Opt::Done);
        }
    }

    /// The first priority once all blockers are declared, which P0 has.
    fn declared(&mut self) {
        let d = self.play_until(|_, d| d.kind == DecisionKind::Priority);
        assert_eq!(
            (d.player, self.s.turn().step()),
            (P0, TurnStep::DeclareBlockers)
        );
    }

    fn blocks(&self, blocker: Slot, attacker: Slot) -> bool {
        self.s.object(blocker).blocks(attacker)
    }
}

/// See CR 805.10d: a creature of either teammate can block an attacker that attacks the other one.
#[test]
fn a_teammate_blocks_a_creature_that_attacks_the_other() {
    let mut g = two_teams();
    let attacker = g.field(P0, "Plain");
    let blocker = g.field(P3, "Plain");
    let d = g.attack_with(&[(attacker, P2)]);
    assert_eq!(d.player, P3, "P2 has no creature");
    verify_all_paths(&g.s, &g.t);
    g.block(P3, blocker, attacker);
    g.declared();
    assert!(g.blocks(blocker, attacker));
}

/// Two teammates block a creature with menace with one creature each. The first can leave one blocker
/// on it, because their teammate can and then must add the second.
#[test]
fn teammates_block_a_creature_with_menace_together() {
    let mut g = two_teams();
    let attacker = g.field(P0, "Menacer");
    let first = g.field(P2, "Plain");
    let (second, other) = (g.field(P3, "Plain"), g.field(P3, "Flier"));
    let d = g.attack_with(&[(attacker, P2)]);
    assert_eq!((d.player, offered(&d)), (P2, vec![first]));
    assert!(done_offered(&d));
    verify_all_paths(&g.s, &g.t);
    g.block(P2, first, attacker);
    let d = g.asked(P3);
    let theirs = offered(&d);
    assert!(theirs.len() == 2 && theirs.contains(&second) && theirs.contains(&other));
    assert!(!done_offered(&d), "one blocker is not enough");
    g.block(P3, second, attacker);
    g.finish(P3);
    g.declared();
    assert!(g.blocks(first, attacker) && g.blocks(second, attacker));
}

/// With no creature of a teammate to join it, one creature can't block an attacker with menace, and may
/// block another one.
#[test]
fn one_blocker_cannot_be_left_on_menace_when_no_teammate_can_join() {
    let mut g = two_teams();
    let attackers = [g.field(P0, "Menacer"), g.field(P0, "Plain")];
    let blocker = g.field(P2, "Plain");
    let tapped = g.field(P3, "Plain");
    g.tap(tapped);
    let d = g.attack_with(&attackers.map(|attacker| (attacker, P2)));
    assert_eq!((d.player, offered(&d)), (P2, vec![blocker]));
    verify_all_paths(&g.s, &g.t);
    g.pick(&d, |opt| opt == Opt::Block(blocker));
    g.declared();
    // Only one attacker was left to choose, so nobody was asked for it.
    assert_eq!(
        attackers.map(|attacker| g.blocks(blocker, attacker)),
        [false, true]
    );
}

/// "This creature can't be blocked by more than one creature" and "all creatures able to block this
/// creature do so" count the blockers of the whole team.
#[test]
fn restrictions_and_requirements_count_the_whole_team() {
    let mut g = two_teams();
    let attacker = g.field(P0, "Capped");
    let blockers = [g.field(P2, "Plain"), g.field(P3, "Plain")];
    g.attack_with(&[(attacker, P3)]);
    verify_all_paths(&g.s, &g.t);
    g.block(P2, blockers[0], attacker);
    // The attacker has its one blocker, so P3 has nothing to choose.
    assert_eq!(g.decide().kind, DecisionKind::Priority);
    assert_eq!(
        blockers.map(|blocker| g.blocks(blocker, attacker)),
        [true, false]
    );

    let mut g = two_teams();
    let attacker = g.field(P0, "Bait");
    let blockers = [g.field(P2, "Plain"), g.field(P3, "Plain")];
    // Both creatures have to block it, so nobody has a choice.
    let d = g.attack_with(&[(attacker, P3)]);
    assert_eq!(d.kind, DecisionKind::Priority);
    assert_eq!(
        blockers.map(|blocker| g.blocks(blocker, attacker)),
        [true, true]
    );
}

/// Abilities that trigger on blocks trigger once, and only after the last teammate has declared.
#[test]
fn blocks_trigger_once_the_whole_team_has_declared() {
    let mut g = two_teams();
    let attacker = g.field(P0, "Herald");
    let blockers = [(P2, g.field(P2, "Herald")), (P3, g.field(P3, "Herald"))];
    g.field(P3, "Plain");
    g.attack_with(&[(attacker, P2)]);
    for (player, blocker) in blockers {
        g.asked(player);
        assert_eq!(g.s.stack().len(), 0);
        g.block(player, blocker, attacker);
        g.finish(player);
    }
    let lives = |g: &Table| [P0, P2].map(|player| g.s.player(player).life().to_i64());
    let before = lives(&g);
    g.play_until(|s, _| s.turn().step() > TurnStep::DeclareBlockers);
    let gained = lives(&g);
    assert_eq!(gained, [before[0] + 1, before[1] + 2]);
}

/// Without shared turns each defending player still blocks only what attacks them, with their own
/// creatures alone (CR 802.4a, 802.4b).
#[test]
fn defending_players_of_a_free_for_all_declare_alone() {
    let mut g = game(Format::CONSTRUCTED, 4);
    let menace = g.field(P0, "Menacer");
    let plain = g.field(P0, "Plain");
    let (first, second) = (g.field(P2, "Plain"), g.field(P3, "Plain"));
    let d = g.attack_with(&[(menace, P2), (plain, P3)]);
    // P2's one creature can't block the attacker with menace, and P3's can't join it.
    assert_eq!((d.player, offered(&d)), (P3, vec![second]));
    g.block(P3, second, plain);
    g.declared();
    assert!(g.blocks(second, plain) && !g.s.object(first).is_blocking());
}

/// Each team that is attacked blocks as one, in turn order.
#[test]
fn two_attacked_teams_block_one_after_the_other() {
    let mut g = game(THREE_TEAMS, 6);
    let attackers = [g.field(P0, "Menacer"), g.field(P0, "Menacer")];
    let blockers = [P2, P3, P4, P5].map(|player| (player, g.field(player, "Plain")));
    // With a second creature to choose, the last of each team is asked too.
    for player in [P3, P5] {
        g.field(player, "Flier");
    }
    g.attack_with(&[(attackers[0], P3), (attackers[1], P4)]);
    let mut asked = Vec::new();
    for (at, (player, blocker)) in blockers.into_iter().enumerate() {
        let attacker = attackers[at / 2];
        if at % 2 == 0 {
            verify_all_paths(&g.s, &g.t);
        }
        asked.push(g.decide().player);
        g.block(player, blocker, attacker);
        g.finish(player);
    }
    assert_eq!(asked, [P2, P3, P4, P5]);
    g.declared();
    for (at, (_, blocker)) in blockers.into_iter().enumerate() {
        assert!(g.blocks(blocker, attackers[at / 2]));
    }
}

/// Costs to block are paid once the last teammate has declared, by each player for their own
/// creatures (see CR 509.1d).
#[test]
fn each_teammate_pays_for_their_own_blockers_after_the_last_declares() {
    let mut g = two_teams();
    let attacker = g.field(P0, "Usher");
    let defenders = [P2, P3].map(|p| (p, g.field(p, "Plain"), g.field(p, "Isle")));
    g.field(P3, "Plain");
    g.attack_with(&[(attacker, P2)]);
    verify_all_paths(&g.s, &g.t);
    for (player, blocker, _) in defenders {
        assert_eq!(g.decide().player, player);
        assert!(defenders.iter().all(|&(_, _, isle)| !g.is_tapped(isle)));
        g.block(player, blocker, attacker);
        g.finish(player);
    }
    g.declared();
    for (_, blocker, isle) in defenders {
        assert!(g.blocks(blocker, attacker) && g.is_tapped(isle));
    }
}

/// Where another player chooses the blocks, a teammate who refuses to pay for theirs takes back the
/// whole declaration, before anyone has paid (see CR 509.1).
#[test]
fn a_refusal_to_pay_takes_back_the_whole_teams_blocks() {
    let mut g = two_teams();
    g.field(P0, "Chief");
    let attacker = g.field(P0, "Usher");
    let defenders = [P2, P3].map(|p| (g.field(p, "Plain"), g.field(p, "Isle")));
    let d = g.attack_with(&[(attacker, P2)]);
    assert_eq!((d.player, d.decider), (P2, P0));
    for (player, (blocker, _)) in [P2, P3].into_iter().zip(defenders) {
        g.block(player, blocker, attacker);
        g.finish(player);
    }
    for (player, answer) in [(P2, Opt::Yes), (P3, Opt::No)] {
        let d = g.decide();
        assert_eq!((d.kind, d.player), (DecisionKind::YesNo, player));
        g.pick(&d, |opt| opt == answer);
    }
    g.declared();
    for (blocker, isle) in defenders {
        assert!(!g.s.object(blocker).is_blocking() && !g.is_tapped(isle));
    }
}

/// A teammate who leaves before adding the second blocker leaves the first one's block illegal, so
/// the team declares again.
#[test]
fn a_teammate_who_leaves_can_make_the_team_declare_again() {
    let mut g = game(TWO_AGAINST_TWO, 4);
    let attacker = g.field(P0, "Menacer");
    let first = g.field(P2, "Plain");
    g.field(P3, "Plain");
    g.field(P3, "Flier");
    g.attack_with(&[(attacker, P2)]);
    g.block(P2, first, attacker);
    g.asked(P3);
    g.concede(P3);
    g.declared();
    assert!(!g.s.object(first).is_blocking());
}

fn next_rng(rng: &mut u64) -> u64 {
    *rng ^= *rng << 13;
    *rng ^= *rng >> 7;
    *rng ^= *rng << 17;
    *rng
}

/// Holds the block of 150 random boards to the reference. One to three of `attackers` attack a team
/// with one to four of `blockers` between them, and each of `extras` joins about one board in three, on
/// the side of the seat it names.
fn check_boards(seed: u64, attackers: &[&str], blockers: &[&str], extras: &[(Seat, &str)]) {
    let mut rng = seed;
    let mut asked = 0;
    for _ in 0..150 {
        let mut g = two_teams();
        let mut below = |n: usize| (next_rng(&mut rng) % n as u64) as usize;
        let attacks: Vec<(Slot, Seat)> = (0..=below(3))
            .map(|_| {
                let attacker = g.field(P0, attackers[below(attackers.len())]);
                (attacker, [P2, P3][below(2)])
            })
            .collect();
        for _ in 0..=below(4) {
            g.field([P2, P3][below(2)], blockers[below(blockers.len())]);
        }
        for &(player, name) in extras {
            if below(3) == 0 {
                g.field(player, name);
            }
        }
        if g.attack_with(&attacks).kind == DecisionKind::Blocker {
            verify_all_paths(&g.s, &g.t);
            asked += 1;
        }
    }
    assert!(asked > 60, "only {asked} boards asked for blockers");
}

#[test]
fn a_teams_blocks_match_the_enumerating_reference() {
    check_boards(
        0x9E37_79B9_7F4A_7C15,
        &[
            "Plain", "Flier", "Menacer", "Capped", "Bait", "Dare", "Prey", "Hunted",
        ],
        &["Plain", "Flier", "Eager", "Shy", "Twin"],
        &[(P1, "Gate")],
    );
}

/// Each player pays from their own lands and with their own creatures: for each creature that blocks,
/// for one creature, and for a block of some attackers alone.
#[test]
fn a_teams_blocks_that_cost_mana_match_the_enumerating_reference() {
    check_boards(
        0xD1B5_4A32_D192_ED03,
        &[
            "Brute", "Usher", "Menacer", "Bait", "Dare", "Prey", "Hunted",
        ],
        &["Plain", "Eager", "Shy", "Faint", "Twin", "Escorted"],
        &[
            (P2, "Tithe"),
            (P2, "Isle"),
            (P2, "Isle"),
            (P3, "Isle"),
            (P3, "Isle"),
        ],
    );
}
