//! Blockers put into piles that chance assigns to attackers (`Governed::BlocksByRandomPiles`), a
//! creature that must block every attacker (`Governed::BlocksIfAble` of the attacking creatures), a
//! creature that may be moved to another attacker (`CombatEffect::MayMoveBlocker`), and one that an
//! effect has join an attack (`CombatEffect::BecomeAttacking`). P0 is the active player in every
//! game.

use super::*;
use crate::facade::chance::{Chance, Random};
use crate::facade::reference::verify_all_paths;
use crate::stacks::put_token_stack_on_battlefield;
use vellum_card::effect::build::{gain_life, sequence, target};
use vellum_card::phrases::{ATTACKING_PLAYER, DEFENDING_PLAYERS};
use vellum_card::{CombatEffect, KeywordEffect, Keywords, Modification, Purpose};

const P: [Seat; 3] = [Seat::P0, Seat::P1, Seat::P2];

const fn rule(players: Players, what: Governed) -> RuleChange {
    RuleChange {
        players,
        what,
        when: When::AsUsual,
    }
}

static PILES: RuleChange = rule(Players::EachPlayer, Governed::BlocksByRandomPiles);
static ANY_NUMBER: RuleChange = rule(Players::You, Governed::BlockAnyNumber(target()));
static EACH_ATTACKER: RuleChange = rule(
    Players::You,
    Governed::BlocksIfAble {
        blockers: target(),
        attackers: permanents(Filter::Attacking),
    },
);
static DEFENDERS_CREATURE: TargetSpec = TargetSpec::permanent(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&DEFENDING_PLAYERS),
]));

/// "{0}: This turn, instead of declaring blockers, ... piles ...", "{0}: Target creature defending
/// player controls can block any number of creatures this turn. It blocks each attacking creature
/// this turn if able." and "{0}: Remove target creature defending player controls from combat. ...
/// You may have it block an attacking creature of your choice."
pub(super) static GENERAL: CardDef = vellum_card::card(
    "Test General",
    &[Face::EMPTY.types(Types::ARTIFACT).abilities(&[
        Ability::activated(Cost::NONE).effect(&change_rule(&PILES, Duration::EndOfTurn)),
        Ability::activated(Cost::NONE)
            .target(&DEFENDERS_CREATURE)
            .effect(&sequence(&[
                change_rule(&ANY_NUMBER, Duration::EndOfTurn),
                change_rule(&EACH_ATTACKER, Duration::EndOfTurn),
            ])),
        Ability::activated(Cost::NONE)
            .target(&DEFENDERS_CREATURE)
            .effect(&Effect::Keyword(&KeywordEffect::Combat(
                CombatEffect::MayMoveBlocker { blocker: target() },
            ))),
    ])],
);
/// A creature that can block any number of creatures.
pub(super) static SENTINEL: CardDef = vellum_card::card(
    "Test Sentinel",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(0, 9)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BlockAnyNumber(Objects::This),
            when: When::AsUsual,
        })])],
);
/// "{0}: The attacking player gains control of this creature until end of combat. Choose a player
/// or planeswalker they are attacking. This creature is attacking it.", with an ability that would
/// trigger if it attacked.
pub(super) static MATE: CardDef = vellum_card::card(
    "Test Mate",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(0, 5)
        .abilities(&[
            Ability::activated(Cost::NONE).effect(&sequence(&[
                Effect::Modify {
                    objects: Objects::This,
                    modifications: &[Modification::ControlBy(&ATTACKING_PLAYER)],
                    duration: Duration::EndOfCombat,
                },
                Effect::Keyword(&KeywordEffect::Combat(CombatEffect::BecomeAttacking {
                    objects: Objects::This,
                    with: ATTACKING_PLAYER,
                })),
            ])),
            Ability::triggered(&Trigger::ATTACKS).effect(&Effect::LoseLife {
                player: Players::EachPlayer,
                amount: Amount::Fixed(1),
            }),
        ])],
);

/// "Whenever this creature blocks, you gain 1 life."
pub(super) static GUARD: CardDef = vellum_card::card(
    "Test Guard",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(0, 5)
        .abilities(&[Ability::triggered(&Trigger::BLOCKS).effect(&gain_life(you(), 1))])],
);

/// A creature with flying and one that only two or more creatures can block.
pub(super) static BAT: CardDef = vellum_card::card(
    "Test Bat",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .keywords(Keywords::FLYING)],
);
pub(super) static BRUTE: CardDef = vellum_card::card(
    "Test Brute",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(3, 3)
        .keywords(Keywords::MENACE)],
);

const DECK: &Decklist = &[
    (30, "Test Land"),
    (4, "Test Bear"),
    (1, "Test Walker"),
    (1, "Test Battle"),
    (2, "Test General"),
    (1, "Test Sentinel"),
    (1, "Test Mate"),
    (1, "Test Bat"),
    (1, "Test Brute"),
    (1, "Test Guard"),
];

/// A game of `seats` in which chance assigns `player`'s next piles to the numbers of `picks`, each
/// counted from 1 among as many attackers as it says.
fn game(seats: usize, picks: &[(Seat, u32, u32)]) -> Pod {
    let mut g = pod_with(DECK, seats, Seat::P0);
    let mut chance = Chance::default();
    chance.replay(picks.iter().map(|&(player, max, result)| Random::Number {
        player,
        min: 1,
        max,
        result,
    }));
    g.x.events.set_chance(Some(chance));
    g
}

impl Pod {
    /// The next question that is not priority.
    fn asked(&mut self) -> Decision<Large> {
        loop {
            let d = self.decide();
            if d.kind != DecisionKind::Priority {
                return d;
            }
            self.pick(&d, Opt::Pass);
        }
    }

    /// `player` is asked for a pile, puts `pile` into it and ends it if `ends`: with no creature
    /// left to add it ends by itself.
    fn pile(&mut self, player: Seat, pile: &[Slot], ends: bool) {
        for &slot in pile {
            let d = self.asked();
            assert_eq!((d.player, d.prompt.purpose), (player, Purpose::BlockerPile));
            self.pick(&d, Opt::Object(slot));
        }
        if ends {
            let d = self.asked();
            assert_eq!((d.player, d.prompt.purpose), (player, Purpose::BlockerPile));
            self.pick(&d, Opt::Done);
        }
    }

    /// The step is over with no more to divide, and chance chose as the record says.
    fn piles_done(&mut self) {
        let d = self.decide();
        assert_eq!(d.kind, DecisionKind::Priority, "{d:?}");
        assert_eq!(self.s.turn().step(), TurnStep::DeclareBlockers);
        let chance = self.x.events.chance.as_deref_mut().unwrap();
        assert!(chance.take_mismatch().is_none());
        assert_eq!(chance.next_recorded(), None);
    }

    fn blocks(&self, blocker: Slot) -> Vec<Slot> {
        self.s.object(blocker).blocked_attackers().iter().collect()
    }
}

/// Each defending player makes piles for the creatures attacking them alone, in turn order. With
/// one attacker there is one pile and nothing to draw. A player may leave every pile empty.
#[test]
fn each_defending_player_makes_a_pile_for_each_of_their_attackers() {
    let mut g = game(3, &[]);
    let general = g.put(P[0], "Test General");
    let [at_one, at_two] = [(); 2].map(|()| g.put(P[0], "Test Bear"));
    let [one, other] = [(); 2].map(|()| g.put(P[1], "Test Bear"));
    let theirs = g.put(P[2], "Test Bear");
    g.attack(&[(at_one, P[1]), (at_two, P[2])]);
    g.activate(general, 0, None);
    g.pile(P[1], &[one, other], false);
    g.pile(P[2], &[], true);
    g.piles_done();
    assert_eq!(
        (g.blocks(one), g.blocks(other)),
        (vec![at_one], vec![at_one])
    );
    assert!(g.s.object(at_one).is_blocked());
    assert!(g.blocks(theirs).is_empty());
    assert!(!g.s.object(at_two).is_blocked());
}

/// The question for a pile says how many creatures are left, each token of a stack among them.
#[test]
fn a_pile_may_take_every_token_of_a_stack() {
    let mut g = game(2, &[]);
    let general = g.put(P[0], "Test General");
    let attacker = g.put(P[0], "Test Bear");
    let stack = put_token_stack_on_battlefield(&g.t, &mut g.s, P[1], &BEAR, 3);
    g.attack_the_one(&[attacker]);
    g.activate(general, 0, None);
    for left in [3, 2, 1] {
        let d = g.asked();
        assert_eq!(d.prompt.purpose, Purpose::BlockerPile);
        assert_eq!((d.prompt.count, d.prompt.most), (left, left));
        g.pick(&d, Opt::Object(stack));
    }
    g.piles_done();
    let blockers = (g.s.battlefield().iter().copied())
        .filter(|&slot| g.s.object(slot).blocks(attacker))
        .collect();
    assert_eq!(g.s.each_token(blockers).count(), 3);
}

/// A creature blocks nothing when chance gives its pile an attacker it can't block, and menace,
/// which is about a declaration, does not stop a lone blocker.
#[test]
fn a_pile_blocks_only_what_its_creatures_can_block() {
    for (picked, blocked) in [(1, false), (2, true)] {
        let mut g = game(2, &[(P[1], 2, picked)]);
        let general = g.put(P[0], "Test General");
        let bat = g.put(P[0], "Test Bat");
        let brute = g.put(P[0], "Test Brute");
        let bear = g.put(P[1], "Test Bear");
        g.attack_the_one(&[bat, brute]);
        g.activate(general, 0, None);
        g.pile(P[1], &[bear], false);
        g.piles_done();
        assert!(!g.s.object(bat).is_blocked());
        assert_eq!(g.s.object(brute).is_blocked(), blocked);
        assert_eq!(!g.blocks(bear).is_empty(), blocked);
    }
}

impl Pod {
    /// [`Pod::attack`] in a game of two, where the one player is not asked for.
    fn attack_the_one(&mut self, attackers: &[Slot]) {
        let mut d = self.pass_until(DecisionKind::Attacker);
        for &creature in attackers {
            self.pick(&d, Opt::attack(creature));
            d = self.decide();
        }
        if d.kind == DecisionKind::Attacker {
            self.pick(&d, Opt::Done);
        }
    }
}

/// A creature that can block any number is offered for every pile, another for one, and the two
/// piles go to different attackers.
#[test]
fn a_creature_that_can_block_several_may_be_in_several_piles() {
    for first in [1, 2] {
        let mut g = game(2, &[(P[1], 2, first)]);
        let general = g.put(P[0], "Test General");
        let attackers = [(); 2].map(|()| g.put(P[0], "Test Bear"));
        let sentinel = g.put(P[1], "Test Sentinel");
        let bear = g.put(P[1], "Test Bear");
        g.attack_the_one(&attackers);
        g.activate(general, 0, None);
        g.pile(P[1], &[sentinel, bear], false);
        let d = g.asked();
        let offered: Vec<_> = d.candidates.options().collect();
        assert_eq!(offered, [Opt::Done, Opt::Object(sentinel)]);
        g.pile(P[1], &[sentinel], false);
        g.piles_done();
        assert_eq!(g.blocks(sentinel).len(), 2);
        assert_eq!(g.blocks(bear), [attackers[first as usize - 1]]);
    }
}

/// CR 509.1c: one requirement for each creature attacking the target's controller as blockers are
/// declared, although it was said before any attacked. A creature that attacks another player is
/// none of them.
#[test]
fn a_creature_must_block_each_attacker_it_can() {
    let mut g = game(3, &[]);
    let general = g.put(P[0], "Test General");
    let at_one: [Slot; 2] = [(); 2].map(|()| g.put(P[0], "Test Bear"));
    let bat = g.put(P[0], "Test Bat");
    let elsewhere = g.put(P[0], "Test Brute");
    let target = g.put(P[1], "Test Bear");
    g.put(P[1], "Test Mate");
    g.activate(general, 1, Some(target));
    g.attack(&[
        (at_one[0], P[1]),
        (at_one[1], P[1]),
        (bat, P[1]),
        (elsewhere, P[2]),
    ]);
    let d = g.asked();
    assert_eq!((d.kind, d.player), (DecisionKind::Blocker, P[1]));
    let offered: Vec<_> = d.candidates.options().collect();
    assert!(offered.contains(&Opt::Block(target)), "{offered:?}");
    assert!(!offered.contains(&Opt::Done), "{offered:?}");
    verify_all_paths(&g.s, &g.t);
    let mut d = d;
    while d.kind != DecisionKind::Priority && g.blocks(target).len() < 2 {
        if d.kind == DecisionKind::Blocker {
            g.pick(&d, Opt::Block(target));
        } else {
            apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(0));
        }
        d = g.decide();
    }
    let mut blocked = g.blocks(target);
    blocked.sort_unstable();
    let mut both = at_one.to_vec();
    both.sort_unstable();
    assert_eq!(blocked, both);
}

/// The attacker that only the removed creature blocked is unblocked. The controller of the effect,
/// not the creature's, may have it block any attacker it could, the same one too, or none.
#[test]
fn a_removed_blocker_may_block_an_attacker_it_can() {
    for again in [false, true] {
        let mut g = game(3, &[]);
        let general = g.put(P[0], "Test General");
        let at_one: [Slot; 2] = [(); 2].map(|()| g.put(P[0], "Test Bear"));
        let bat = g.put(P[0], "Test Bat");
        let elsewhere = g.put(P[0], "Test Brute");
        let blocker = g.put(P[1], "Test Bear");
        g.attack(&[
            (at_one[0], P[1]),
            (at_one[1], P[1]),
            (bat, P[1]),
            (elsewhere, P[2]),
        ]);
        let d = g.asked();
        g.pick(&d, Opt::Block(blocker));
        g.decide();
        // The two Bears are alike and nothing else can be blocked, so nothing more is asked.
        let first = g.blocks(blocker)[0];
        assert!(at_one.contains(&first) && g.s.object(first).is_blocked());
        g.activate(general, 2, Some(blocker));
        let d = g.decide();
        assert_eq!((d.kind, d.player), (DecisionKind::ChooseUpTo, P[0]));
        let offered: Vec<_> = d.candidates.options().collect();
        assert!(offered.contains(&Opt::Done));
        for barred in [bat, elsewhere] {
            assert!(!offered.contains(&Opt::Object(barred)), "{offered:?}");
        }
        // Unblocked, the Bears are alike again, and one stands for both.
        let bear = (at_one.into_iter()).find(|&slot| offered.contains(&Opt::Object(slot)));
        assert!(bear.is_some());
        let picked = bear.filter(|_| again);
        g.pick(&d, picked.map_or(Opt::Done, Opt::Object));
        g.decide();
        assert_eq!(g.blocks(blocker), picked.into_iter().collect::<Vec<_>>());
        assert_eq!(
            at_one.map(|slot| g.s.object(slot).is_blocked()),
            at_one.map(|slot| Some(slot) == picked)
        );
    }
}

/// A creature that an effect has block "blocks" (CR 509.3a), and it can't be the lone blocker of a
/// creature with menace, which it can block once another creature does.
#[test]
fn a_creature_an_effect_has_block_blocks_and_obeys_menace() {
    for helped in [false, true] {
        let mut g = game(3, &[]);
        let general = g.put(P[0], "Test General");
        let bear = g.put(P[0], "Test Bear");
        let brute = g.put(P[0], "Test Brute");
        let guard = g.put(P[1], "Test Guard");
        let sentinels: Vec<Slot> = (0..if helped { 2 } else { 0 })
            .map(|_| g.put(P[1], "Test Bear"))
            .collect();
        g.attack(&[(bear, P[1]), (brute, P[1])]);
        let mut d = g.asked();
        for &sentinel in &sentinels {
            g.pick(&d, Opt::Block(sentinel));
            let aim = g.decide();
            if aim.kind == DecisionKind::BlockTarget {
                let i = (0..aim.len() as u16)
                    .find(|&i| aim.candidates.object(Choice(i)) == Some(brute))
                    .unwrap();
                apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(i));
            }
            d = g.decide();
        }
        if d.kind == DecisionKind::Blocker {
            g.pick(&d, Opt::Done);
        }
        g.decide();
        assert!(g.blocks(guard).is_empty());
        let life = |g: &Pod| g.s.player(P[1]).life().to_i64();
        let before = life(&g);
        g.activate(general, 2, Some(guard));
        let d = g.decide();
        let offered: Vec<_> = d.candidates.options().collect();
        assert!(offered.contains(&Opt::Object(bear)));
        assert_eq!(offered.contains(&Opt::Object(brute)), helped);
        g.pick(&d, Opt::Object(bear));
        while g.decide().kind == DecisionKind::Priority && !g.s.stack().is_empty() {
            let d = g.decide();
            g.pick(&d, Opt::Pass);
        }
        assert_eq!(life(&g), before + 1, "it blocked");
    }
}

/// CR 508.4: the creature is attacking what its new controller already attacks, a planeswalker
/// without its controller here and never a battle, and it did not attack, so nothing triggers and
/// it stays untapped. It leaves combat as it goes back.
#[test]
fn a_creature_joins_an_attack_without_attacking() {
    let mut g = game(3, &[]);
    let attackers = [(); 3].map(|()| g.put(P[0], "Test Bear"));
    let mate = g.put(P[1], "Test Mate");
    let walker = g.enter(P[2], "Test Walker");
    let battle = g.enter(P[2], "Test Battle");
    let mut d = g.pass_until(DecisionKind::Attacker);
    for (creature, at) in [
        (attackers[0], Opt::AttackPlayer(P[1])),
        (attackers[1], Opt::Defender(Some(walker))),
        (attackers[2], Opt::Defender(Some(battle))),
    ] {
        g.pick(&d, Opt::attack(creature));
        let aim = g.decide();
        g.pick(&aim, at);
        d = g.decide();
    }
    while d.kind != DecisionKind::Priority || d.player != P[1] {
        let opt = if d.kind == DecisionKind::Priority {
            Opt::Pass
        } else {
            Opt::Done
        };
        g.pick(&d, opt);
        d = g.decide();
    }
    g.activate(mate, 0, None);
    let aim = g.decide();
    assert_eq!((aim.kind, aim.player), (DecisionKind::AttackTarget, P[1]));
    let offered: Vec<_> = aim.candidates.options().collect();
    assert_eq!(
        offered,
        [Opt::AttackPlayer(P[1]), Opt::Defender(Some(walker))]
    );
    g.pick(&aim, Opt::Defender(Some(walker)));
    g.decide();
    assert_eq!(g.s.controller(mate), P[0]);
    assert_eq!(
        g.s.object(mate).attack_target(),
        Some(AttackTarget::Planeswalker(walker))
    );
    assert!(!g.s.object(mate).is_tapped());
    assert!(g.s.stack().is_empty(), "nothing triggers");
    while g.s.turn().step() < TurnStep::PostcombatMain {
        let d = g.decide();
        let opt = if d.kind == DecisionKind::Priority {
            Opt::Pass
        } else {
            Opt::Done
        };
        g.pick(&d, opt);
    }
    assert_eq!(g.s.controller(mate), P[1]);
    assert!(!g.s.object(mate).is_attacking());
}
