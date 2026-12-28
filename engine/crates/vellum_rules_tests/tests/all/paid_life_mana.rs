//! "Until end of turn, any time you could activate a mana ability, you may pay 1 life. If you do,
//! add {C}." ([`vellum_card::Governed::PayLifeForMana`]): life pays for mana with no permanent, at
//! priority and inside a payment, for its player alone and for one turn ([CR 119.4]): "If a cost or
//! effect allows a player to pay an amount of life greater than 0, the player may do so only if
//! their life total is greater than or equal to the amount of the payment."
//!
//! [CR 119.4]: https://yawgatog.com/resources/magic-rules/#R1194

use vellum_card::effect::build::{
    change_rule, gain_life, if_then, if_you_do, may_pay, sequence, you,
};
use vellum_card::{
    Ability, CardDef, Cost, CostPart, Duration, Face, Governed, ManaColor, ManaSet, Players,
    Purpose, RuleChange, Types, When, card, mana as cost,
};

use super::LAND;
use super::cast::{Game, cast, index_of};
use crate::facade::bitboard::Bitboard;
use crate::facade::ids::Seat;
use crate::facade::mana::{self, Paying};
use crate::facade::profile::Payment;
use crate::facade::replacement::event::Sink;
use crate::facade::state::{TurnStep, Zone};
use crate::facade::{CardTable, Choice, Decklist, Opt, Profile, reference};

const LIFE_FOR_MANA: Opt = Opt::PayLifeForMana {
    life: 1,
    color: ManaColor::Colorless,
};

const SPELL: Face = Face {
    types: Types::SORCERY,
    has_mana_cost: true,
    ..Face::EMPTY
};
static CHANNELING: CardDef = card(
    "Test Channeling",
    &[SPELL.abilities(&[Ability::spell().effect(&change_rule(
        &RuleChange {
            players: Players::You,
            what: Governed::PayLifeForMana {
                life: 1,
                color: ManaColor::Colorless,
            },
            when: When::AsUsual,
        },
        Duration::EndOfTurn,
    ))])],
);
static GRAND: CardDef = card(
    "Test Grand",
    &[Face {
        cost: cost("{3}"),
        ..SPELL
    }],
);
static COLORLESS: CardDef = card(
    "Test Colorless",
    &[Face {
        cost: cost("{C}{C}"),
        ..SPELL
    }],
);
static GREEN: CardDef = card(
    "Test Green",
    &[Face {
        cost: cost("{1}{G}"),
        ..SPELL
    }],
);
/// {2}, "As an additional cost to cast this spell, pay 3 life."
static BARGAIN: CardDef = card(
    "Test Bargain",
    &[Face {
        cost: cost("{2}"),
        additional_cost: &[CostPart::Life(3)],
        ..SPELL
    }],
);
/// "You may pay {2}. If you do, you gain 5 life."
static OFFER: CardDef = card(
    "Test Offer",
    &[SPELL.abilities(&[Ability::spell().effect(&sequence(&[
        may_pay(you(), cost("{2}")),
        if_then(if_you_do(), &gain_life(you(), 5)),
    ]))])],
);
/// "{1}, {T}: Add {G}."
static FILTER: CardDef = card(
    "Test Filter",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::mana(
            Cost::of(cost("{1}"), &[CostPart::TAP]),
            ManaSet::one(ManaColor::Green),
        )])],
);
/// "Pay 3 life: Add {R}."
static OGRE: CardDef = card(
    "Test Ogre",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[Ability::mana(
            Cost::part(&CostPart::Life(3)),
            ManaSet::one(ManaColor::Red),
        )])],
);

fn game(payment: Payment) -> Game {
    static CARDS: CardTable = CardTable::new(&[
        &LAND,
        &CHANNELING,
        &GRAND,
        &COLORLESS,
        &GREEN,
        &BARGAIN,
        &OFFER,
        &FILTER,
        &OGRE,
    ]);
    const DECK: &Decklist = &[
        (28, "Test Land"),
        (4, "Test Channeling"),
        (4, "Test Grand"),
        (4, "Test Colorless"),
        (4, "Test Green"),
        (4, "Test Bargain"),
        (4, "Test Offer"),
        (4, "Test Filter"),
        (4, "Test Ogre"),
    ];
    let mut profile = Profile {
        payment,
        ..Profile::EXACT
    };
    // Full control stops a player who has nothing to do but make mana.
    for player in [Seat::P0, Seat::P1] {
        profile.taps_mana.insert(player);
        profile.full_control.insert(player);
    }
    Game::with(&CARDS, DECK, profile)
}

fn life(g: &Game, player: Seat) -> i64 {
    vellum_kernel::Number::to_i64(g.s.player(player).life())
}

fn colorless(g: &Game, player: Seat) -> u64 {
    vellum_kernel::UnsignedNumber::to_u64(
        g.s.player(player).mana().amounts()[ManaColor::Colorless.index()],
    )
}

/// `g.me` casts the free spell, and it resolves.
fn channel(g: &mut Game) {
    resolve_free(g, "Test Channeling");
}

fn resolve_free(g: &mut Game, name: &str) {
    let spell = g.give(g.me, name, Zone::Hand);
    g.pick(cast(spell));
    g.pass_both();
}

fn offers(g: &mut Game) -> bool {
    let d = g.current();
    index_of(&d, LIFE_FOR_MANA).is_some()
}

/// Answers the payment that is open, always as `prefer` says where that is offered.
fn finish_payment(g: &mut Game, prefer: Option<Opt>) {
    while g.current().prompt.purpose == Purpose::Mana {
        let d = g.current();
        let c = prefer.and_then(|o| index_of(&d, o)).unwrap_or(Choice(0));
        g.choose(c);
    }
}

#[test]
fn each_payment_at_priority_takes_a_life_and_adds_a_mana_at_once() {
    let mut g = game(Payment::Manual);
    assert!(!offers(&mut g));
    channel(&mut g);
    for paid in 1..=3 {
        g.pick(LIFE_FOR_MANA);
        assert_eq!(
            (life(&g, g.me), colorless(&g, g.me)),
            (20 - paid, paid as u64)
        );
        assert!(g.s.stack().is_empty(), "nothing goes on the stack");
        assert_eq!(g.current().player, g.me, "the payer keeps priority");
    }
    let spell = g.give(g.me, "Test Grand", Zone::Hand);
    g.pick(cast(spell));
    finish_payment(&mut g, None);
    assert_eq!(g.s.object(spell).zone(), Zone::Stack);
    assert_eq!((life(&g, g.me), colorless(&g, g.me)), (17, 0));
}

#[test]
fn life_pays_inside_a_payment_with_no_permanent() {
    for payment in [Payment::Manual, Payment::KeepMostPayable, Payment::Greedy] {
        let mut g = game(payment);
        let spell = g.give(g.me, "Test Colorless", Zone::Hand);
        assert!(!g.offers_cast(spell));
        channel(&mut g);
        g.pick(cast(spell));
        finish_payment(&mut g, None);
        assert_eq!(g.s.object(spell).zone(), Zone::Stack, "{payment:?}");
        assert_eq!(
            (life(&g, g.me), colorless(&g, g.me)),
            (18, 0),
            "{payment:?}"
        );
    }
}

/// Colorless mana pays no {G}, but it does pay the price of an ability that makes one.
#[test]
fn life_pays_the_price_of_another_mana_ability() {
    for payment in [Payment::Manual, Payment::KeepMostPayable, Payment::Greedy] {
        let mut g = game(payment);
        channel(&mut g);
        let spell = g.give(g.me, "Test Green", Zone::Hand);
        assert!(!g.offers_cast(spell));
        g.give(g.me, "Test Filter", Zone::Battlefield);
        g.pick(cast(spell));
        finish_payment(&mut g, None);
        assert_eq!(g.s.object(spell).zone(), Zone::Stack, "{payment:?}");
        assert_eq!(life(&g, g.me), 18, "{payment:?}");
    }
}

/// Lands pay where the player takes the first answer, and the player may pay life in their place.
#[test]
fn life_starts_unused_beside_lands() {
    for payment in [Payment::Manual, Payment::KeepMostPayable] {
        for prefer in [None, Some(LIFE_FOR_MANA)] {
            let mut g = game(payment);
            channel(&mut g);
            for _ in 0..3 {
                g.give(g.me, "Test Land", Zone::Battlefield);
            }
            let spell = g.give(g.me, "Test Grand", Zone::Hand);
            g.pick(cast(spell));
            let d = g.current();
            assert!(index_of(&d, LIFE_FOR_MANA).is_some(), "{payment:?} {d:?}");
            assert_ne!(d.candidates.option(Choice(0)), Some(LIFE_FOR_MANA));
            finish_payment(&mut g, prefer);
            assert_eq!(g.s.object(spell).zone(), Zone::Stack);
            let paid = if prefer.is_some() { 3 } else { 0 };
            assert_eq!(life(&g, g.me), 20 - paid, "{payment:?}");
            assert_eq!(colorless(&g, g.me), 0);
        }
    }
}

/// Where lands pay for only part of a cost, each plan taps them and life pays the rest, so that a
/// player who can afford no more is left alive.
#[test]
fn lands_pay_before_life_where_both_must() {
    for payment in [Payment::KeepMostPayable, Payment::Greedy] {
        let mut g = game(payment);
        channel(&mut g);
        g.give(g.me, "Test Land", Zone::Battlefield);
        g.give(g.me, "Test Land", Zone::Battlefield);
        let spell = g.give(g.me, "Test Grand", Zone::Hand);
        g.s.board().set_life(g.me, 2);
        g.pick(cast(spell));
        finish_payment(&mut g, None);
        assert_eq!(g.s.object(spell).zone(), Zone::Stack, "{payment:?}");
        assert_eq!(life(&g, g.me), 1, "{payment:?}");
    }
}

/// Floating mana that cannot pay {C} does not keep life from paying it.
#[test]
fn life_pays_what_other_floating_mana_cannot() {
    let mut g = game(Payment::Manual);
    channel(&mut g);
    let spell = g.give(g.me, "Test Colorless", Zone::Hand);
    let me = g.me;
    g.s.add_mana(me, None, ManaColor::Green, 4).unwrap();
    g.pick(cast(spell));
    finish_payment(&mut g, None);
    assert_eq!(g.s.object(spell).zone(), Zone::Stack);
    assert_eq!(life(&g, g.me), 18);
}

#[test]
fn a_cost_paid_as_a_spell_resolves_takes_life_too() {
    for payment in [Payment::Manual, Payment::KeepMostPayable, Payment::Greedy] {
        let mut g = game(payment);
        channel(&mut g);
        let spell = g.give(g.me, "Test Offer", Zone::Hand);
        g.pick(cast(spell));
        g.pass_both();
        g.pick(Opt::Yes);
        finish_payment(&mut g, None);
        assert_eq!(life(&g, g.me), 20 - 2 + 5, "{payment:?}");
    }
}

#[test]
fn no_life_is_paid_that_the_player_lacks() {
    let mut g = game(Payment::Manual);
    channel(&mut g);
    let (grand, bargain) = (
        g.give(g.me, "Test Grand", Zone::Hand),
        g.give(g.me, "Test Bargain", Zone::Hand),
    );
    g.s.board().set_life(g.me, 5);
    // 2 life for the mana and 3 for the additional cost.
    assert!(g.offers_cast(grand) && g.offers_cast(bargain));
    g.s.board().set_life(g.me, 4);
    assert!(g.offers_cast(grand) && !g.offers_cast(bargain));
    g.s.board().set_life(g.me, 2);
    assert!(!g.offers_cast(grand) && offers(&mut g));
    g.s.board().set_life(g.me, 0);
    assert!(!offers(&mut g), "no life can be paid from 0");
}

/// A rollout's player is offered no spell that only their last life pays for, and a player who
/// chooses is.
#[test]
fn a_rollout_keeps_its_last_life() {
    for (payment, offered) in [(Payment::Greedy, false), (Payment::KeepMostPayable, true)] {
        let mut g = game(payment);
        channel(&mut g);
        let grand = g.give(g.me, "Test Grand", Zone::Hand);
        g.s.board().set_life(g.me, 3);
        assert_eq!(g.offers_cast(grand), offered, "{payment:?}");
        g.s.board().set_life(g.me, 4);
        assert!(g.offers_cast(grand), "{payment:?}");
        assert!(mana::takes_last_life(&g.s, &g.t, g.me, cost("{4}")));
        assert!(!mana::takes_last_life(&g.s, &g.t, g.me, cost("{3}")));
        assert!(!mana::takes_last_life(&g.s, &g.t, g.them, cost("{4}")));
    }
}

/// Two of the spells let their player do nothing more than one does, and the other player's life
/// is their own.
#[test]
fn it_lasts_for_the_turn_and_for_its_player_alone() {
    let mut g = game(Payment::Manual);
    channel(&mut g);
    channel(&mut g);
    let d = g.current();
    let offered = (0..d.len())
        .filter(|&i| d.candidates.option(Choice(i as u16)) == Some(LIFE_FOR_MANA))
        .count();
    assert_eq!(offered, 1);
    let them = g.them;
    g.s.board().set_priority(them);
    assert!(!offers(&mut g), "the other player pays nothing");
    let me = g.me;
    g.s.board().set_priority(me);
    // To the other player's turn: the effect ends in the cleanup step.
    while g.s.turn().active() == me {
        g.decide();
        g.pass_both();
    }
    while g.s.turn().step() != TurnStep::PrecombatMain {
        g.decide();
        g.pass_both();
    }
    for player in [me, them] {
        g.s.board().set_priority(player);
        assert!(!offers(&mut g));
    }
}

/// Boards of sources that take mana or life beside the life paid for mana: the solver and the
/// reference agree on whether each cost is payable, and each plan can be carried out.
#[test]
fn small_boards_agree_with_the_reference() {
    let costs = [
        "{1}",
        "{2}",
        "{4}",
        "{C}{C}",
        "{G}",
        "{1}{G}",
        "{R}",
        "{2}{R}",
        "{R}{R}",
        "{G}{R}{C}",
    ];
    let mut compared = 0;
    for board in 0..8usize {
        let mut g = game(Payment::KeepMostPayable);
        channel(&mut g);
        for (i, name) in ["Test Land", "Test Filter", "Test Ogre"].iter().enumerate() {
            if board >> i & 1 == 1 {
                g.give(g.me, name, Zone::Battlefield);
            }
        }
        g.current();
        for life in [1, 2, 4, 6] {
            g.s.board().set_life(g.me, life);
            for price in costs.map(cost) {
                let plans = mana::plans(
                    &g.s,
                    &g.t,
                    &mut Sink::off(),
                    g.me,
                    price,
                    Bitboard::EMPTY,
                    false,
                    Paying::NOTHING,
                )
                .unwrap();
                if let Some(expected) = reference::reference_sequences(&g.s, &g.t, g.me, price) {
                    compared += 1;
                    assert_eq!(
                        !plans.is_empty(),
                        expected,
                        "board {board:03b}, {life} life, {price:?}"
                    );
                }
                for i in 0..plans.len() {
                    let mut after = g.s;
                    mana::pay(
                        &mut after,
                        &g.t,
                        &mut Sink::off(),
                        g.me,
                        price,
                        Bitboard::EMPTY,
                        plans.get(i).unwrap(),
                        Paying::NOTHING,
                    )
                    .unwrap();
                    assert!(after.player(g.me).life() >= 0);
                }
            }
        }
    }
    assert!(compared > 200, "compared only {compared}");
}
