//! Creatures with enlist and exert that attack as one stack, and tokens of a stack that are enlisted:
//! each attacker is asked about, and an answer taps or exerts one token.

use super::*;

static ENLISTER: CardDef = vellum_card::card(
    "Stacked Enlister",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        abilities: &[Ability::enlist()],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static MONK: CardDef = vellum_card::card(
    "Stacked Monk",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static EXERTER: CardDef = vellum_card::card(
    "Stacked Exerter",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        abilities: &[Ability::exert(None)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &ENLISTER, &MONK, &EXERTER]);
const DECK: &Decklist = &[
    (57, LAND.name),
    (1, ENLISTER.name),
    (1, MONK.name),
    (1, EXERTER.name),
];

/// `attackers` copies of `card` attack as one stack beside a stack of `monks` Monks.
fn attack(card: &'static CardDef, attackers: u64, monks: u64) -> LargeGame {
    let mut g = LargeGame::with(&CARDS, DECK, 5);
    let me = g.attacker;
    let stack = g.put_token_stack(me, card, attackers);
    if monks > 0 {
        g.put_token_stack(me, &MONK, monks);
    }
    g.pass_to_attackers();
    let all = if attackers > 1 {
        Opt::AttackAll(stack)
    } else {
        Opt::attack(stack)
    };
    g.pick(DecisionKind::Attacker, all);
    g.finish_attackers();
    g
}

/// Answers each question about enlist with the first creature it offers, and returns how many
/// questions offered one.
fn enlist_each(g: &mut LargeGame) -> usize {
    let mut asked = 0;
    loop {
        // The attack may end the game once nothing is left to ask.
        let Step::Decide(d) = g.step() else {
            return asked;
        };
        if d.prompt.purpose != vellum_card::Purpose::Enlist {
            return asked;
        }
        asked += 1;
        apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(0));
    }
}

fn tapped(g: &LargeGame, card: &CardDef) -> u64 {
    let slots = (g.s.in_zone(Zone::Battlefield)).filter(|slot| {
        g.s.definition_name(&g.t, slot) == card.name && g.s.object(slot).is_tapped()
    });
    g.s.each_token(slots).count()
}

/// How much life the defending player has lost once combat is over, which nobody is asked anything in.
fn damage(g: &mut LargeGame) -> i64 {
    g.pass_until_end_of_combat_or_over();
    20 - g.s.player(g.defender()).life()
}

#[test]
fn one_monk_of_a_stack_is_enlisted() {
    let mut g = attack(&ENLISTER, 1, 3);
    assert_eq!(enlist_each(&mut g), 1);
    assert_eq!(tapped(&g, &MONK), 1);
    assert_eq!(damage(&mut g), 3);
}

/// Each attacker taps a Monk of its own (see CR 702.154a), and none is left for the third.
#[test]
fn each_attacker_of_a_stack_enlists_its_own_monk() {
    for (monks, dealt) in [(3, 9), (2, 8)] {
        let mut g = attack(&ENLISTER, 3, monks);
        assert_eq!(enlist_each(&mut g) as u64, monks);
        assert_eq!(tapped(&g, &MONK), monks);
        assert_eq!(damage(&mut g), dealt);
    }
}

/// Three attackers are asked about one at a time, and only the one answered "yes" is exerted.
#[test]
fn one_attacker_of_a_stack_is_exerted() {
    let mut g = attack(&EXERTER, 3, 0);
    for answer in [Opt::No, Opt::Yes, Opt::No] {
        g.pick(DecisionKind::YesNo, answer);
    }
    let exerted = g.s.marked(vellum_kernel::state::ObjectMarks::EXERTED);
    assert_eq!(g.s.each_token(exerted).count(), 1);
}

/// A stack too large to be taken apart at once is asked about again after each attacker that pays, and
/// none pays twice.
#[test]
fn each_attacker_of_a_large_stack_enlists_once() {
    let mut g = attack(&ENLISTER, 20, 30);
    assert_eq!(enlist_each(&mut g), 20);
    assert_eq!(tapped(&g, &MONK), 20);
}
