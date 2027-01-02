//! An ability that taps its own source, on one of several identical tokens in a `Large` game,
//! paid with the mana of the other tokens in its slot.

use crate::million_tokens::{choose, first_main, large_game, options, put_card, put_token_stack};
use vellum_cards::names;
use vellum_engine::card::ObjectAbility;
use vellum_engine::ids::{LargeSlot, Seat};
use vellum_engine::{
    Choice, Decision, DecisionKind, GameTable, Large, Opt, PlayerSet, Profile, Replay, Scratch,
    State, Step, Zone, apply, next,
};

fn decide(t: &GameTable, s: &mut State<Large>) -> Decision<Large> {
    match next(s, t, &mut Scratch::new(), &mut Replay) {
        Step::Decide(d) => d,
        Step::Over(o) => panic!("unexpected game over: {o:?}"),
    }
}

/// `count` tokens of `card` in one slot, beside `lands` untapped copies of `land`.
fn stack_of(
    card: &'static str,
    count: u64,
    lands: u8,
    land: &'static str,
) -> (GameTable, State<Large>, LargeSlot) {
    let (t, _) = large_game(&[(2, card), (30, land)], &[(20, names::PLAINS)]);
    let mut s = first_main(&t);
    for _ in 0..lands {
        let slot = s
            .library(Seat::P0)
            .iter()
            .copied()
            .chain(s.hand_by_definition(Seat::P0).iter().copied())
            .find(|&slot| s.definition_name(&t, slot) == land)
            .expect("a land to put down");
        s.board().place(slot, Zone::Battlefield).unwrap();
    }
    // A card for a cost that discards one.
    put_card(&t, &mut s, Seat::P0, land, Zone::Hand);
    let stack = put_token_stack(&t, &mut s, Seat::P0, card, count);
    // A mana ability with a price, as Mana Prism has, is offered to a player who taps for mana
    // ahead of payments.
    s.set_profile(Profile {
        taps_mana: PlayerSet::of([Seat::P0]),
        ..Profile::EXACT
    });
    (t, s, stack)
}

/// Whether `opt` activates the second ability of the token in `stack`, the one with a mana cost on
/// each card here. The first taps for mana.
fn activates(opt: Opt<Large>, stack: LargeSlot) -> bool {
    matches!(opt, Opt::Activate { slot, ability } if slot == stack && ability == ObjectAbility::own(1))
}

fn offered(d: &Decision<Large>, stack: LargeSlot) -> bool {
    options(d).any(|opt| activates(opt, stack))
}

/// Activates the ability of one token of `stack`, pays for it and resolves it, then counts the
/// tokens of `card` left on the battlefield and how many of them are tapped.
fn activated(t: &GameTable, s: &mut State<Large>, stack: LargeSlot, card: &str) -> (u64, u64) {
    let d = decide(t, s);
    assert!(
        offered(&d, stack),
        "{card}'s ability is offered: {:?}",
        options(&d).collect::<Vec<_>>()
    );
    choose(t, s, &d, |opt| activates(opt, stack));
    for _ in 0..50 {
        let d = decide(t, s);
        if d.kind == DecisionKind::Priority && s.stack().is_empty() {
            let tokens = || {
                (s.battlefield().iter().copied()).filter(|&slot| s.definition_name(t, slot) == card)
            };
            let all = tokens().map(|slot| s.multiplicity(slot)).sum();
            let tapped = tokens()
                .filter(|&slot| s.object(slot).is_tapped())
                .map(|slot| s.multiplicity(slot))
                .sum();
            return (all, tapped);
        }
        apply(s, t, &mut Scratch::new(), &mut Replay, Choice(0));
    }
    panic!("{card}'s ability did not finish");
}

/// The card, the lands beside three tokens, the lands beside a single token that would pay with
/// its own mana if that counted, the land, and the tokens left and tapped afterwards.
type Case = (&'static str, u8, u8, &'static str, (u64, u64));

const CASES: &[Case] = &[
    (names::IZZET_CLUESTONE, 0, 1, names::ISLAND, (2, 2)),
    (names::MANA_PRISM, 0, 0, names::PLAINS, (3, 2)),
    (names::VULSHOK_FACTORY, 1, 2, names::MOUNTAIN, (2, 2)),
    (names::BRAMBLE_FAMILIAR, 0, 1, names::FOREST, (2, 2)),
    (names::WOSE_PATHFINDER, 5, 6, names::FOREST, (3, 3)),
    (names::MIND_STONE, 0, 0, names::PLAINS, (2, 1)),
];

#[test]
fn the_twins_of_a_token_pay_for_its_ability() {
    for &(card, lands, _, land, left) in CASES {
        let (t, mut s, stack) = stack_of(card, 3, lands, land);
        assert_eq!(activated(&t, &mut s, stack, card), left, "{card}");
    }
}

#[test]
fn a_single_token_does_not_pay_for_itself() {
    for &(card, _, lands, land, _) in CASES {
        let (t, mut s, stack) = stack_of(card, 1, lands, land);
        let d = decide(&t, &mut s);
        assert!(!offered(&d, stack), "{card}");
    }
}

/// A spell that the tokens of one slot pay for together: a Prism makes a color for another's
/// price, and each Factory puts its counter as it makes its mana, so neither is a plain source.
#[test]
fn a_stack_of_sources_pays_for_a_spell() {
    for (card, land) in [
        (names::MANA_PRISM, names::PLAINS),
        (names::VULSHOK_FACTORY, names::MOUNTAIN),
    ] {
        let (t, mut s, _) = stack_of(card, 3, 0, land);
        let spell = put_card(&t, &mut s, Seat::P0, card, Zone::Hand);
        let d = decide(&t, &mut s);
        choose(
            &t,
            &mut s,
            &d,
            |opt| matches!(opt, Opt::Cast { slot, .. } if slot == spell),
        );
    }
}

/// A token that makes no mana has twins that pay as well: here Krark-Clan Ironworks takes them.
#[test]
fn twins_sacrificed_for_mana_pay_for_a_tokens_ability() {
    let (t, _) = large_game(
        &[
            (1, names::THRABEN_INSPECTOR),
            (1, names::KRARK_CLAN_IRONWORKS),
            (30, names::PLAINS),
        ],
        &[(20, names::PLAINS)],
    );
    let mut s = first_main(&t);
    put_card(
        &t,
        &mut s,
        Seat::P0,
        names::KRARK_CLAN_IRONWORKS,
        Zone::Battlefield,
    );
    let stack = put_token_stack(&t, &mut s, Seat::P0, "Clue Token", 3);
    let d = decide(&t, &mut s);
    assert!(
        options(&d).any(|opt| matches!(opt, Opt::Activate { slot, .. } if slot == stack)),
        "{:?}",
        options(&d).collect::<Vec<_>>()
    );
}

/// Only Phyrexian Altar makes Chatterfang's {B} here, so one Squirrel of the stack pays it and X is
/// at most the other tokens and Chatterfang, a Squirrel itself.
#[test]
fn squirrels_sacrificed_for_x_are_kept_back_from_the_altar() {
    let (t, _) = large_game(
        &[
            (1, names::CHATTERFANG_SQUIRREL_GENERAL),
            (1, names::PHYREXIAN_ALTAR),
            (30, names::FOREST),
        ],
        &[(20, names::PLAINS)],
    );
    let mut s = first_main(&t);
    let general = put_card(
        &t,
        &mut s,
        Seat::P0,
        names::CHATTERFANG_SQUIRREL_GENERAL,
        Zone::Battlefield,
    );
    put_card(
        &t,
        &mut s,
        Seat::P0,
        names::PHYREXIAN_ALTAR,
        Zone::Battlefield,
    );
    put_token_stack(&t, &mut s, Seat::P0, "Squirrel Token", 100);
    for _ in 0..200 {
        let d = decide(&t, &mut s);
        eprintln!("{:?} {:?}", d.kind, options(&d).collect::<Vec<_>>());
        if d.kind == DecisionKind::X {
            break;
        }
        if d.kind == DecisionKind::Priority {
            choose(
                &t,
                &mut s,
                &d,
                |opt| matches!(opt, Opt::Activate { slot, .. } if slot == general),
            );
        } else {
            apply(&mut s, &t, &mut Scratch::new(), &mut Replay, Choice(0));
        }
    }
    let mut x = decide(&t, &mut s);
    let last = options(&x).last().unwrap();
    assert_eq!(last, Opt::Number(100));
    choose(&t, &mut s, &x, |opt| opt == last);
    for _ in 0..600 {
        x = decide(&t, &mut s);
        eprintln!("{:?} {:?}", x.kind, options(&x).take(6).collect::<Vec<_>>());
        if x.kind == DecisionKind::Priority && s.stack().is_empty() {
            return;
        }
        apply(&mut s, &t, &mut Scratch::new(), &mut Replay, Choice(0));
    }
    panic!("the ability did not finish");
}

/// Only Krark-Clan Ironworks makes the {2} here, so one Clue of the stack pays it, and X counts the
/// other two and the Ironworks.
#[test]
fn clues_tapped_for_x_are_kept_back_from_the_ironworks() {
    let (t, _) = large_game(
        &[
            (1, names::SECLUDED_STARFORGE),
            (1, names::KRARK_CLAN_IRONWORKS),
            (1, names::THRABEN_INSPECTOR),
            (30, names::PLAINS),
        ],
        &[(20, names::PLAINS)],
    );
    let mut s = first_main(&t);
    let forge = put_card(
        &t,
        &mut s,
        Seat::P0,
        names::SECLUDED_STARFORGE,
        Zone::Battlefield,
    );
    for card in [names::KRARK_CLAN_IRONWORKS, names::THRABEN_INSPECTOR] {
        put_card(&t, &mut s, Seat::P0, card, Zone::Battlefield);
    }
    put_token_stack(&t, &mut s, Seat::P0, "Clue Token", 3);
    let d = decide(&t, &mut s);
    choose(
        &t,
        &mut s,
        &d,
        |opt| matches!(opt, Opt::Activate { slot, ability } if slot == forge && ability == ObjectAbility::own(1)),
    );
    let x = decide(&t, &mut s);
    assert_eq!(x.kind, DecisionKind::X);
    let last = options(&x).last().unwrap();
    assert_eq!(last, Opt::Number(3));
    choose(&t, &mut s, &x, |opt| opt == last);
    for _ in 0..50 {
        let d = decide(&t, &mut s);
        if d.kind == DecisionKind::Priority && s.stack().is_empty() {
            return;
        }
        apply(&mut s, &t, &mut Scratch::new(), &mut Replay, Choice(0));
    }
    panic!("the ability did not finish");
}

/// Stacked tokens with charge counters each contribute their own counters to a mana payment, and
/// each peeled token is drained before the next is taken off the stack.
#[test]
fn a_stack_with_charge_counters_pays_from_every_token() {
    use vellum_card::CounterKind;

    let setup = |card: &'static str,
                 count: u64,
                 counters: u64,
                 spell: &'static str,
                 lands: u8,
                 land: &'static str| {
        let (t, _) = large_game(&[(2, card), (2, spell), (30, land)], &[(20, names::PLAINS)]);
        let mut s = first_main(&t);
        for _ in 0..lands {
            put_card(&t, &mut s, Seat::P0, land, Zone::Battlefield);
        }
        let stack = put_token_stack(&t, &mut s, Seat::P0, card, count);
        s.board()
            .set_counters(stack, CounterKind::Charge, counters)
            .unwrap();
        let hand_spell = put_card(&t, &mut s, Seat::P0, spell, Zone::Hand);
        s.set_profile(Profile {
            taps_mana: PlayerSet::of([Seat::P0]),
            ..Profile::EXACT
        });
        (t, s, hand_spell)
    };

    // 3 Gemstone Array tokens with 1 charge counter each can cast Wetland Sambar ({1}{U}).
    let (t, mut s, sambar) = setup(
        names::GEMSTONE_ARRAY,
        3,
        1,
        names::WETLAND_SAMBAR,
        0,
        names::ISLAND,
    );
    let d = decide(&t, &mut s);
    choose(
        &t,
        &mut s,
        &d,
        |opt| matches!(opt, Opt::Cast { slot, .. } if slot == sambar),
    );

    // 2 Gemstone Array tokens with 2 charge counters each can cast Gemstone Array ({4}), which
    // requires draining the peeled token's counters before peeling the next token.
    let (t, mut s, spell) = setup(
        names::GEMSTONE_ARRAY,
        2,
        2,
        names::GEMSTONE_ARRAY,
        0,
        names::ISLAND,
    );
    let d = decide(&t, &mut s);
    choose(
        &t,
        &mut s,
        &d,
        |opt| matches!(opt, Opt::Cast { slot, .. } if slot == spell),
    );
    let charge_left: u64 = s
        .battlefield()
        .iter()
        .copied()
        .filter(|&slot| s.definition_name(&t, slot) == names::GEMSTONE_ARRAY)
        .map(|slot| s.counters_of(slot, CounterKind::Charge) * s.multiplicity(slot))
        .sum();
    assert_eq!(charge_left, 0);

    // 3 Druids' Repository tokens with 1 charge counter each cast Wetland Sambar beside a Plains
    // without tapping the Plains.
    let (t, mut s, sambar) = setup(
        names::DRUIDS_REPOSITORY,
        3,
        1,
        names::WETLAND_SAMBAR,
        1,
        names::PLAINS,
    );
    let d = decide(&t, &mut s);
    choose(
        &t,
        &mut s,
        &d,
        |opt| matches!(opt, Opt::Cast { slot, .. } if slot == sambar),
    );
    let plains_tapped = s
        .battlefield()
        .iter()
        .copied()
        .any(|slot| s.definition_name(&t, slot) == names::PLAINS && s.object(slot).is_tapped());
    assert!(!plains_tapped, "Plains should remain untapped");
}

fn choose_object(
    t: &GameTable,
    s: &mut State<Large>,
    d: &Decision<Large>,
    pred: impl FnMut(LargeSlot) -> bool,
) {
    let idx = d.object_candidates().position(pred).unwrap_or_else(|| {
        let slots: Vec<_> = d.object_candidates().collect();
        panic!(
            "matching object in {:?} for {:?}: {slots:?}",
            d.kind, d.player
        );
    });
    apply(s, t, &mut Scratch::new(), &mut Replay, Choice(idx as u16));
}

/// Removing counters "from among creatures you control" with a single stack of identical tokens
/// still asks which token gives each counter when the stack holds more counters than remain to
/// pay, so the player can take one from two different tokens instead of both from one.
#[test]
fn tayam_asks_which_token_gives_each_counter_from_a_stack() {
    use vellum_engine::state::CounterKind;

    let (t, _) = large_game(
        &[
            (1, names::TAYAM_LUMINOUS_ENIGMA),
            (1, names::GRIZZLY_BEARS),
            (30, names::FOREST),
        ],
        &[(20, names::FOREST)],
    );
    let mut s = first_main(&t);
    let tayam = put_card(
        &t,
        &mut s,
        Seat::P0,
        names::TAYAM_LUMINOUS_ENIGMA,
        Zone::Battlefield,
    );
    s.board()
        .set_counters(tayam, CounterKind::Vigilance, 1)
        .expect("vigilance counter on Tayam");
    for _ in 0..3 {
        put_card(&t, &mut s, Seat::P0, names::FOREST, Zone::Battlefield);
    }
    let bears = put_token_stack(&t, &mut s, Seat::P0, names::GRIZZLY_BEARS, 3);
    s.board()
        .set_counters(bears, CounterKind::PlusOne, 2)
        .expect("+1/+1 counters on bears stack");

    let d = decide(&t, &mut s);
    choose(
        &t,
        &mut s,
        &d,
        |opt| matches!(opt, Opt::Activate { slot, ability } if slot == tayam && ability == ObjectAbility::own(1)),
    );
    let first = decide(&t, &mut s);
    assert_eq!(first.kind, DecisionKind::ChooseObject);
    choose_object(&t, &mut s, &first, |slot| slot == tayam);

    // After Tayam's counter is gone, all three Grizzly Bears tokens are identical, so the second
    // counter is automatically taken from one of them. That token now has one counter while the
    // remaining two-token stack has two each, so the third counter must ask which one gives it.
    let third = decide(&t, &mut s);
    assert_eq!(
        third.kind,
        DecisionKind::ChooseObject,
        "must ask whether the third counter comes from the 1-counter token or the 2-counter stack"
    );
    let stack_left = third
        .object_candidates()
        .find(|&slot| slot != tayam && s.multiplicity(slot) == 2)
        .expect("the remaining two-token stack of Grizzly Bears is offered");
    choose_object(&t, &mut s, &third, |slot| slot == stack_left);

    let mut counts: Vec<u64> = s
        .battlefield()
        .iter()
        .filter(|&&slot| s.card_behind(slot).is_none())
        .flat_map(|&slot| {
            std::iter::repeat_n(
                s.counters_of(slot, CounterKind::PlusOne),
                usize::try_from(s.multiplicity(slot)).expect("small multiplicity"),
            )
        })
        .collect();
    counts.sort_unstable();
    assert_eq!(counts, vec![1, 1, 2]);
}
