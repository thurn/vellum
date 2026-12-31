//! Costs to attack, as "Creatures can't attack you unless their controller pays {2} for each
//! creature they control that's attacking you." makes one, with test-only cards: which
//! attackers are offered, the payment after the attackers tap, and the independent enumerating
//! reference (`crate::facade::reference::verify_all_paths`) on seeded boards.

use super::Game;
use crate::facade::card::{Keywords, ManaCost, Types};
use crate::facade::profile::{Breakpoint, Payment};
use crate::facade::reference::verify_all_paths;
use crate::facade::state::{AttackTarget, Pending};
use crate::facade::{
    Candidates, Choice, Decision, DecisionKind, Decklist, GameTable, Opt, Profile, Replay, Step,
    TurnStep, apply, next,
};
use vellum_kernel::format::Format;

mod cards;
mod group_parts;
mod life;
mod own;
mod parts;
mod phyrexian;
mod tapping_cost;

use cards::CARDS;

const DECK: &Decklist = &[
    (2, "Toll"),
    (6, "Isle"),
    (2, "Peak"),
    (3, "Plain"),
    (3, "Dork"),
    (3, "Watcher"),
    (3, "Reckless"),
    (3, "Shy"),
    (1, "Walker"),
];

fn game(seed: u64) -> Game {
    game_of(DECK, seed)
}

fn game_of(deck: &Decklist, seed: u64) -> Game {
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [deck, deck]).expect("attack cost table");
    Game::with_table(t, seed)
}

/// Passes priority until the attacking player is asked to declare attackers.
fn to_attackers(g: &mut Game) -> Decision {
    loop {
        match next(&mut g.s, &g.t, &mut g.x, &mut Replay) {
            Step::Decide(d) if d.kind == DecisionKind::Priority => {
                apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(0));
            }
            Step::Decide(d) => {
                assert_eq!(d.kind, DecisionKind::Attacker, "{d:?}");
                return d;
            }
            Step::Over(o) => panic!("the game ended: {o:?}"),
        }
    }
}

fn options(d: &Decision) -> Vec<Opt> {
    (0..d.len() as u16)
        .map(|i| d.candidates.option(Choice(i)).expect("an option"))
        .collect()
}

fn choose(g: &mut Game, d: &Decision, opt: Opt) {
    let i = options(d)
        .iter()
        .position(|&o| o == opt)
        .unwrap_or_else(|| panic!("{opt:?} not offered: {d:?}"));
    apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(i as u16));
}

/// Passes priority until combat is over, where the declaration has one legal answer, so that nothing
/// is asked.
fn past_combat(g: &mut Game) {
    loop {
        let d = g.decide();
        assert_eq!(d.kind, DecisionKind::Priority, "{d:?}");
        if g.s.turn().step() > TurnStep::DeclareAttackers {
            break;
        }
        apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(0));
    }
}

fn tapped(g: &Game, slot: crate::facade::ids::Slot) -> bool {
    g.s.object(slot).is_tapped()
}

/// An attacker with vigilance isn't tapped by attacking, so it can tap for mana to pay its own
/// cost to attack (see CR 508.1f, CR 702.20b).
#[test]
fn an_attacker_with_vigilance_that_taps_for_mana_pays_for_its_own_attack() {
    let mut g = game(1);
    let watcher = g.put(g.attacker, "Watcher");
    let isle = g.put(g.attacker, "Isle");
    g.put(g.defender(), "Toll");
    let d = to_attackers(&mut g);
    assert_eq!(options(&d), [Opt::Done, Opt::attack(watcher)]);
    choose(&mut g, &d, Opt::attack(watcher));
    g.finish_combat();
    assert!(tapped(&g, watcher) && tapped(&g, isle));
    assert_eq!(g.life(g.defender()), 19);
}

/// A creature that must attack isn't required to while attacking costs mana (see CR 508.1d):
/// Done is offered, and so is attacking with it and paying.
#[test]
fn a_creature_that_must_attack_is_not_forced_to_pay_and_may() {
    for attacks in [false, true] {
        let mut g = game(2);
        let reckless = g.put(g.attacker, "Reckless");
        let isles = [g.put(g.attacker, "Isle"), g.put(g.attacker, "Isle")];
        g.put(g.defender(), "Toll");
        let d = to_attackers(&mut g);
        assert_eq!(options(&d), [Opt::Done, Opt::attack(reckless)]);
        choose(
            &mut g,
            &d,
            if attacks {
                Opt::attack(reckless)
            } else {
                Opt::Done
            },
        );
        g.finish_combat();
        assert_eq!(isles.map(|isle| tapped(&g, isle)), [attacks; 2]);
        assert_eq!(g.life(g.defender()), if attacks { 18 } else { 20 });
    }
}

/// The payment of a cost to attack offers no outlet, so an outlet's mana does not make a
/// second attacker payable. With a Watcher (vigilance, taps for {U}) and an Isle, one creature
/// can attack for {2}, but two cost {4}: that is payable only by sacrificing the Bauble and then
/// the Forge itself to the Forge, which the payment would not offer, so it must not be offered.
#[test]
fn an_outlet_does_not_pay_a_cost_to_attack() {
    const OUTLET_DECK: &Decklist = &[
        (2, "Toll"),
        (6, "Isle"),
        (3, "Plain"),
        (3, "Watcher"),
        (2, "Forge"),
        (2, "Bauble"),
    ];
    let mut g = game_of(OUTLET_DECK, 4);
    let watcher = g.put(g.attacker, "Watcher");
    let plain = g.put(g.attacker, "Plain");
    g.put(g.attacker, "Isle");
    g.put(g.attacker, "Forge");
    g.put(g.attacker, "Bauble");
    g.put(g.defender(), "Toll");
    let d = to_attackers(&mut g);
    assert_eq!(
        options(&d),
        [Opt::Done, Opt::attack(watcher), Opt::attack(plain)]
    );
    choose(&mut g, &d, Opt::attack(watcher));
    if let Step::Decide(d) = next(&mut g.s, &g.t, &mut g.x, &mut Replay)
        && d.kind == DecisionKind::Attacker
    {
        assert!(!options(&d).contains(&Opt::attack(plain)), "{d:?}");
        choose(&mut g, &d, Opt::Done);
        assert!(!matches!(*g.s.pending(), Pending::PayingToAttack { .. }));
    }
    assert!(g.s.object(watcher).attack_target().is_some());
    assert!(g.s.object(plain).attack_target().is_none());
}

/// Under manual payment the cost to attack is paid one source at a time, after the attackers
/// have tapped, and the attack is declared once it is all paid.
#[test]
fn under_manual_payment_the_cost_to_attack_is_paid_one_source_at_a_time() {
    let mut g = game(3);
    let plain = g.put(g.attacker, "Plain");
    let isle = g.put(g.attacker, "Isle");
    let peak = g.put(g.attacker, "Peak");
    g.put(g.defender(), "Toll");
    g.s.set_profile(Profile {
        payment: Payment::Manual,
        breakpoint: Some(Breakpoint {
            turn: 1,
            step: TurnStep::PostcombatMain,
        }),
        ..Profile::EXACT
    });
    let d = to_attackers(&mut g);
    // The one creature is chosen, and Done follows without asking.
    choose(&mut g, &d, Opt::attack(plain));
    let d = match next(&mut g.s, &g.t, &mut g.x, &mut Replay) {
        Step::Decide(d) => d,
        Step::Over(o) => panic!("the game ended: {o:?}"),
    };
    assert_eq!(d.kind, DecisionKind::ManaPayment, "{d:?}");
    assert!(tapped(&g, plain), "the attacker taps before the payment");
    assert!(!tapped(&g, isle) && !tapped(&g, peak));
    let isle_mana = options(&d)
        .into_iter()
        .find(|o| matches!(o, Opt::Mana { slot, .. } if *slot == isle))
        .expect("the Isle is offered");
    choose(&mut g, &d, isle_mana);
    assert!(tapped(&g, isle) && !tapped(&g, peak));
    assert_eq!(
        *g.s.pending(),
        Pending::PayingToAttack {
            done: vellum_kernel::PlayerSet::NOBODY,
            remaining: ManaCost::generic(1),
        }
    );
    g.finish_combat();
    assert!(tapped(&g, peak));
    assert_eq!(g.life(g.defender()), 18);
}

#[test]
fn a_creature_can_join_a_band_attacking_the_player_only_if_both_attacks_are_payable() {
    for lands in [2, 4] {
        let mut g = game_of(&[(2, "Bander"), (8, "Isle"), (1, "Toll"), (1, "Walker")], 8);
        let first = g.put(g.attacker, "Bander");
        let second = g.put(g.attacker, "Bander");
        let isles: Vec<_> = (0..lands).map(|_| g.put(g.attacker, "Isle")).collect();
        g.put(g.defender(), "Toll");
        g.put(g.defender(), "Walker");

        let d = to_attackers(&mut g);
        choose(
            &mut g,
            &d,
            Opt::Attack {
                slot: first,
                band: Some(first),
            },
        );
        g.pick(DecisionKind::AttackTarget, Opt::Defender(None));
        let d = g.expect(DecisionKind::Attacker);
        let join = Opt::Attack {
            slot: second,
            band: Some(first),
        };
        assert_eq!(options(&d).contains(&join), lands == 4);
        if lands == 4 {
            choose(&mut g, &d, join);
        } else {
            // The other creature can still attack the planeswalker on its own.
            choose(&mut g, &d, Opt::attack(second));
        }
        g.finish_combat();
        assert!(isles.iter().all(|&slot| tapped(&g, slot)));
        assert_eq!(g.life(g.defender()), 20 - lands / 2);
    }
}

/// With {3} to attack the player and {1} to attack their planeswalker, three lands pay for a
/// creature that can't attack alone and another only if both attack the planeswalker, so the
/// first one isn't offered the player: Done and the other creature would then both be illegal.
#[test]
fn a_creature_that_needs_company_keeps_a_target_that_leaves_mana_for_it() {
    let deck: &Decklist = &[
        (1, "Shy"),
        (1, "Plain"),
        (8, "Isle"),
        (1, "Toll"),
        (1, "Gate"),
        (1, "Walker"),
    ];
    let mut g = game_of(deck, 4);
    let shy = g.put(g.attacker, "Shy");
    let plain = g.put(g.attacker, "Plain");
    for _ in 0..3 {
        g.put(g.attacker, "Isle");
    }
    for name in ["Toll", "Gate", "Walker"] {
        g.put(g.defender(), name);
    }
    let d = to_attackers(&mut g);
    choose(&mut g, &d, Opt::attack(shy));
    // The planeswalker is the one target, applied without asking, and then the declaration
    // needs the other creature.
    g.finish_combat();
    assert!(tapped(&g, shy) && tapped(&g, plain));
    assert_eq!(g.life(g.defender()), 20);
}

fn pick_large(
    s: &mut crate::facade::State<crate::facade::Large>,
    t: &GameTable,
    x: &mut crate::facade::Scratch<crate::facade::Large>,
    kind: DecisionKind,
    opt: Opt<crate::facade::Large>,
) {
    let d = loop {
        match next(s, t, x, &mut Replay) {
            Step::Decide(d) if d.kind == DecisionKind::Priority => {
                apply(s, t, x, &mut Replay, Choice(0));
            }
            Step::Decide(d) => {
                assert_eq!(d.kind, kind);
                break d;
            }
            Step::Over(o) => panic!("game ended before {kind:?}: {o:?}"),
        }
    };
    let Candidates::Options(opts) = &d.candidates else {
        panic!("expected options for {kind:?}");
    };
    let index = opts
        .iter()
        .position(|&candidate| candidate == opt)
        .unwrap_or_else(|| panic!("expected {opt:?} in {:?}", opts.as_slice()));
    apply(s, t, x, &mut Replay, Choice(index.try_into().unwrap()));
}

#[test]
fn stacked_tokens_starting_and_joining_a_band_preserve_the_attack_target() {
    use crate::facade::replacement::event::Sink;
    use crate::facade::state::Zone;
    use crate::facade::zone::Place;
    use crate::facade::{Large, Scratch, State};
    use vellum_card::CounterKind;
    use vellum_kernel::ids::{LargeCardIx, LargeSlot, SlotId as _};
    use vellum_kernel::query::Copiable;

    let deck: &Decklist = &[(2, "Bander"), (2, "Walker"), (16, "Isle")];
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [deck, deck]).expect("band table");
    let profile = Profile {
        breakpoint: Some(Breakpoint {
            turn: 1,
            step: TurnStep::PrecombatMain,
        }),
        ..Profile::EXACT
    };
    let mut s = State::<Large>::deal(&t, 12, profile).unwrap();
    let mut x = Scratch::<Large>::new();
    while !matches!(next(&mut s, &t, &mut x, &mut Replay), Step::Decide(d) if d.kind == DecisionKind::Priority)
    {
        apply(&mut s, &t, &mut x, &mut Replay, Choice(0));
    }
    let attacker = s.turn().active();
    let defender = s.defending_players().sole().unwrap();

    let make_stack = |s: &mut State<Large>, owner, name, count| {
        let slot = LargeSlot::pool()
            .find(|&slot| s.object(slot).zone() == Zone::Nowhere)
            .unwrap();
        let card: LargeCardIx = t.index_named(name).unwrap();
        s.make_token_stack(&t, slot, owner, Copiable::of_card(card), count)
            .unwrap();
        s.move_object(&mut Sink::off(), slot, Zone::Battlefield, Place::Top)
            .unwrap();
        s.board().set_sick(slot, false);
        if let Some(loyalty) = s.copiable(slot).face(&t).loyalty {
            s.board()
                .set_counters(slot, CounterKind::Loyalty, u64::from(loyalty))
                .unwrap();
        }
        slot
    };
    let walker = make_stack(&mut s, defender, "Walker", 1);
    let stack = make_stack(&mut s, attacker, "Bander", 3);

    // Starting a band from a token stack peels one token; that peeled slot becomes the band's
    // leader and chooses its attack target.
    pick_large(
        &mut s,
        &t,
        &mut x,
        DecisionKind::Attacker,
        Opt::Attack {
            slot: stack,
            band: Some(stack),
        },
    );
    let Pending::DeclareAttackers {
        most: _,
        done: _,
        attacker: Some(first),
    } = *s.pending()
    else {
        panic!("expected target choice for peeled band leader");
    };
    assert_ne!(first, stack);
    assert_eq!(s.multiplicity(stack), 2);
    assert_eq!(s.combat_band(first), Some(first));

    pick_large(
        &mut s,
        &t,
        &mut x,
        DecisionKind::AttackTarget,
        Opt::Defender(Some(walker)),
    );
    assert_eq!(
        s.object(first).attack_target(),
        Some(AttackTarget::Planeswalker(walker))
    );

    // Joining the band from the remaining stack peels a second token that inherits the
    // planeswalker target.
    pick_large(
        &mut s,
        &t,
        &mut x,
        DecisionKind::Attacker,
        Opt::Attack {
            slot: stack,
            band: Some(first),
        },
    );
    assert_eq!(s.multiplicity(stack), 1);
    let members: Vec<_> = s
        .band_members()
        .filter(|&(_, band)| band == first)
        .map(|(member, _)| member)
        .collect();
    assert_eq!(members.len(), 2);
    for member in members {
        assert_eq!(
            s.object(member).attack_target(),
            Some(AttackTarget::Planeswalker(walker))
        );
    }
    assert_eq!(s.object(stack).attack_target(), None);
    pick_large(&mut s, &t, &mut x, DecisionKind::Attacker, Opt::Done);
}

#[test]
fn thirteen_mana_creatures_can_declare_and_pay_for_an_attack() {
    let mut g = game_of(
        &[
            (12, "Dork"),
            (1, "Driven"),
            (1, "Toll"),
            (1, "Walker"),
            (1, "Plain"),
            (12, "Isle"),
        ],
        9,
    );
    let plain = g.put(g.attacker, "Plain");
    let driven = g.put(g.attacker, "Driven");
    let dorks: Vec<_> = (0..12).map(|_| g.put(g.attacker, "Dork")).collect();
    g.put(g.defender(), "Toll");
    let walker = g.put(g.defender(), "Walker");

    let d = to_attackers(&mut g);
    choose(&mut g, &d, Opt::attack(plain));
    g.pick(DecisionKind::AttackTarget, Opt::Defender(None));
    let d = g.expect(DecisionKind::Attacker);
    // The required attacker can still attack Jace while two sources stay back to pay.
    assert!(!options(&d).contains(&Opt::Done));
    choose(&mut g, &d, Opt::attack(dorks[0]));
    g.pick(DecisionKind::AttackTarget, Opt::Defender(Some(walker)));
    g.pick(DecisionKind::Attacker, Opt::attack(driven));
    g.pick(DecisionKind::AttackTarget, Opt::Defender(Some(walker)));
    g.pick(DecisionKind::Attacker, Opt::Done);
    g.finish_combat();

    assert_eq!(g.life(g.defender()), 18);
    assert!(tapped(&g, plain) && tapped(&g, driven) && tapped(&g, dorks[0]));
    assert_eq!(dorks.iter().filter(|&&slot| tapped(&g, slot)).count(), 3);
}

fn next_rng(rng: &mut u64) -> u64 {
    *rng ^= *rng << 13;
    *rng ^= *rng >> 7;
    *rng ^= *rng << 17;
    *rng
}

/// The reference that enumerates declarations reads a cost to attack beside a rule about other
/// players, such as a Curse's, which it can't ask who it is for.
#[test]
fn the_reference_reads_a_cost_to_attack_beside_a_rule_about_the_enchanted_player() {
    let mut deck = DECK.to_vec();
    deck.push((1, "Hex"));
    let mut g = game_of(&deck, 1);
    g.put(g.attacker, "Watcher");
    g.put(g.attacker, "Isle");
    g.put(g.defender(), "Toll");
    g.put(g.defender(), "Hex");
    to_attackers(&mut g);
    crate::facade::reference::check_references(&g.s, &g.t).expect("the references agree");
}

/// On seeded boards of creatures that make mana, with and without vigilance, creatures that
/// must attack or can't attack alone, lands, one or two costs to attack and sometimes a
/// planeswalker to attack instead: the attackers offered are exactly those of the legal
/// declarations the enumerating reference finds, and any declaration played to its end is
/// paid for.
#[test]
fn no_attacker_is_offered_whose_cost_cannot_be_paid_on_200_seeded_boards() {
    check_seeded_boards(&[]);
}

/// The same with one or two planeswalkers that no more than one creature each can attack, so that
/// only so many creatures attack for free.
#[test]
fn a_planeswalker_with_room_for_one_attacker_matches_the_reference_on_200_seeded_boards() {
    check_seeded_boards(&["Recluse", "Recluse"]);
}

/// The same with one or two costs of 2 life for each attacker, beside the costs in mana, where the
/// attacking player has between 1 and 12 life.
#[test]
fn a_cost_in_life_matches_the_reference_on_200_seeded_boards() {
    check_seeded_boards(&["Thorn", "Thorn"]);
}

/// Gives the attacking player one to four creatures, no more than three of a kind.
fn put_creatures(g: &mut Game, rng: &mut u64) {
    const CREATURES: [&str; 5] = ["Plain", "Dork", "Watcher", "Reckless", "Shy"];
    let mut counts = [0usize; CREATURES.len()];
    for _ in 0..=next_rng(rng) % 4 {
        let mut i = (next_rng(rng) as usize) % CREATURES.len();
        while counts[i] >= 3 {
            i = (i + 1) % CREATURES.len();
        }
        counts[i] += 1;
        g.put(g.attacker, CREATURES[i]);
    }
}

/// Checks 200 boards, with up to each of `more` among the defending player's permanents.
fn check_seeded_boards(more: &[&'static str]) {
    let mut declared = 0;
    for seed in 0..200u64 {
        let mut rng = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(1);
        // Half the boards may also have a cost that names planeswalkers.
        let gates = seed % 2 == 1;
        let mut deck = DECK.to_vec();
        if gates {
            deck.push((2, "Gate"));
        }
        if let Some(&name) = more.first() {
            deck.push((2, name));
        }
        let mut g = game_of(&deck, seed);
        let (active, defender) = (g.attacker, g.defender());
        put_creatures(&mut g, &mut rng);
        for _ in 0..next_rng(&mut rng) % 6 {
            g.put(active, "Isle");
        }
        for _ in 0..=next_rng(&mut rng) % 2 {
            g.put(defender, "Toll");
        }
        if next_rng(&mut rng).is_multiple_of(3) {
            g.put(defender, "Walker");
        }
        if gates {
            for _ in 0..next_rng(&mut rng) % 3 {
                g.put(defender, "Gate");
            }
        }
        for (i, &name) in more.iter().enumerate() {
            // The first is always there, so that every board asks about its room.
            if i == 0 || next_rng(&mut rng).is_multiple_of(2) {
                g.put(defender, name);
            }
        }
        if more.contains(&"Thorn") {
            let life = 1 + (next_rng(&mut rng) % 12) as i16;
            g.s.board().set_life(active, life);
        }
        // A board with one pick asks nothing: Done for a lone creature that can't attack alone
        // or has no mana for the cost, or the one creature that must attack a planeswalker.
        let asked = loop {
            match next(&mut g.s, &g.t, &mut g.x, &mut Replay) {
                Step::Decide(d) if d.kind == DecisionKind::Priority => {
                    if g.s.turn().step() > TurnStep::DeclareAttackers {
                        break false;
                    }
                    apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(0));
                }
                Step::Decide(d) => break d.kind == DecisionKind::Attacker,
                Step::Over(_) => break false,
            }
        };
        if !asked {
            continue;
        }
        declared += 1;
        verify_all_paths(&g.s, &g.t);
        // Stops the game again once the attackers are declared, while they are attacking.
        g.s.set_profile(Profile {
            breakpoint: Some(Breakpoint {
                turn: g.s.turn().number(),
                step: TurnStep::DeclareAttackers,
            }),
            ..Profile::EXACT
        });

        // Plays one declaration to its end, with random picks.
        loop {
            match next(&mut g.s, &g.t, &mut g.x, &mut Replay) {
                Step::Decide(d)
                    if matches!(d.kind, DecisionKind::Attacker | DecisionKind::AttackTarget) =>
                {
                    crate::facade::reference::check_references(&g.s, &g.t)
                        .unwrap_or_else(|v| panic!("seed {seed}: {v:?}"));
                    let Candidates::Options(ref opts) = d.candidates else {
                        panic!("expected options");
                    };
                    let pick = (next_rng(&mut rng) as usize) % opts.as_slice().len();
                    apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(pick as u16));
                }
                Step::Decide(d) if d.kind == DecisionKind::PaymentPlan => {
                    apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(0));
                }
                Step::Decide(_) | Step::Over(_) => break,
            }
        }
        assert!(
            !matches!(
                *g.s.pending(),
                Pending::DeclareAttackers { .. } | Pending::PayingToAttack { .. }
            ) && g.s.turn().step() == TurnStep::DeclareAttackers,
            "seed {seed}: the declaration finished"
        );
        assert_room(&g, seed);
        assert_paid_for(&g, active, seed);
    }
    assert!(
        declared >= 100,
        "only {declared} boards asked for a declaration"
    );
}

/// No Recluse is attacked by more than one creature.
fn assert_room(g: &Game, seed: u64) {
    for &walker in g.s.battlefield() {
        let attackers = (g.s.battlefield().iter())
            .filter(|&&slot| {
                g.s.object(slot).attack_target() == Some(AttackTarget::Planeswalker(walker))
            })
            .count();
        assert!(
            attackers < 2 || g.s.definition_name(&g.t, walker) != "Recluse",
            "seed {seed}: {attackers} creatures attack one that only one can"
        );
    }
}

/// Every creature attacking at a cost was paid for: {2} a Toll for each that attacks the player,
/// and {1} a Gate for each that attacks the player or a planeswalker, from mana that no attacker
/// without vigilance made.
fn assert_paid_for(g: &Game, active: crate::facade::ids::Seat, seed: u64) {
    let named = |name| {
        (g.s.battlefield().iter())
            .filter(|&&slot| g.s.definition_name(&g.t, slot) == name)
            .count()
    };
    let target = |&&slot: &&crate::facade::ids::Slot| g.s.object(slot).attack_target();
    let attacked = (g.s.battlefield().iter()).filter_map(|slot| target(&slot));
    let owed: usize = attacked
        .map(|target| match target {
            AttackTarget::Player(_) => 2 * named("Toll") + named("Gate"),
            AttackTarget::Planeswalker(_) => named("Gate"),
            AttackTarget::Battle(_)
            | AttackTarget::Removed
            | AttackTarget::RemovedPlaneswalker(_) => 0,
        })
        .sum();
    let spent = g.s.battlefield().iter().filter(|&&slot| {
        let d = g.s.derived(slot);
        d.controller == active
            && g.s.object(slot).is_tapped()
            && (d.types.contains(Types::LAND)
                || !g.s.object(slot).is_attacking()
                || d.keywords.contains(Keywords::VIGILANCE))
    });
    assert_eq!(
        spent.count(),
        owed,
        "seed {seed}: the mana tapped is the cost"
    );
}

/// With no mana for the cost to attack the player, one creature attacks the planeswalker that only
/// one can, for free. A creature that must attack takes that place before one that need not, and
/// two creatures that can't attack alone can't attack at all.
#[test]
fn the_one_free_place_to_attack_goes_to_the_creature_that_must_attack() {
    let deck: &Decklist = &[
        (1, "Reckless"),
        (1, "Plain"),
        (2, "Shy"),
        (1, "Toll"),
        (1, "Recluse"),
        (8, "Isle"),
    ];
    let board = |creatures: &[&'static str]| {
        let mut g = game_of(deck, 5);
        let slots: Vec<_> = creatures
            .iter()
            .map(|name| g.put(g.attacker, name))
            .collect();
        for name in ["Toll", "Recluse"] {
            g.put(g.defender(), name);
        }
        (g, slots)
    };

    let (mut g, slots) = board(&["Plain", "Reckless"]);
    past_combat(&mut g);
    assert!(!tapped(&g, slots[0]) && tapped(&g, slots[1]));
    assert_eq!(g.life(g.defender()), 20);

    let (mut g, slots) = board(&["Shy", "Shy"]);
    past_combat(&mut g);
    assert!(slots.iter().all(|&slot| !tapped(&g, slot)));

    // Either of two creatures that need not attack may.
    let (mut g, slots) = board(&["Plain", "Shy"]);
    let d = to_attackers(&mut g);
    assert_eq!(options(&d), [Opt::Done, Opt::attack(slots[0])]);
    verify_all_paths(&g.s, &g.t);
}

/// The cards of a cost to attack in blue mana, and of a rule that lets life pay for it.
const PACT_DECK: &Decklist = &[(2, "Moat Toll"), (2, "Pact"), (6, "Isle"), (6, "Plain")];

/// A rule that lets life pay for {U} pays for a cost to attack: two attackers with one Isle owe
/// {U}{U}, of which life pays for one symbol or both. With no Isle nothing is asked.
#[test]
fn life_pays_for_the_symbols_of_a_cost_to_attack() {
    for (isles, answer, lost) in [(1, Some(1), 2), (1, Some(2), 4), (0, None, 4)] {
        let mut g = game_of(PACT_DECK, 6);
        let plains = [g.put(g.attacker, "Plain"), g.put(g.attacker, "Plain")];
        for _ in 0..isles {
            g.put(g.attacker, "Isle");
        }
        g.put(g.attacker, "Pact");
        g.put(g.defender(), "Moat Toll");
        let before = g.life(g.attacker);
        for plain in plains {
            let d = to_attackers(&mut g);
            choose(&mut g, &d, Opt::attack(plain));
        }
        if let Some(answer) = answer {
            let Step::Decide(d) = next(&mut g.s, &g.t, &mut g.x, &mut Replay) else {
                panic!("a question of how many symbols are paid with life");
            };
            assert!(matches!(*g.s.pending(), Pending::ColorForLife(_)), "{d:?}");
            assert_eq!(options(&d), [Opt::Number(1), Opt::Number(2)]);
            choose(&mut g, &d, Opt::Number(answer));
        }
        g.finish_combat();
        assert_eq!(g.life(g.attacker), before - lost);
        assert_eq!(g.life(g.defender()), 16);
    }
}

/// The rule is its controller's alone, and life pays only from a total at least as large (see
/// CR 119.4): with neither, no creature may attack through a cost no land pays.
#[test]
fn a_cost_to_attack_is_not_paid_with_life_the_attacker_may_not_pay() {
    for (rule_is_theirs, life) in [(false, 20), (true, 1)] {
        let mut g = game_of(PACT_DECK, 7);
        g.put(g.attacker, "Plain");
        let holder = if rule_is_theirs {
            g.attacker
        } else {
            g.defender()
        };
        g.put(holder, "Pact");
        g.put(g.defender(), "Moat Toll");
        g.s.board().set_life(g.attacker, life);
        // No declaration of attackers is asked for, so the first decision after the main phase
        // comes in a later step.
        while !matches!(*g.s.pending(), Pending::DeclareAttackers { .. })
            && g.s.turn().step() <= TurnStep::DeclareAttackers
        {
            let Step::Decide(d) = next(&mut g.s, &g.t, &mut g.x, &mut Replay) else {
                panic!("the game goes on");
            };
            assert_eq!(d.kind, DecisionKind::Priority, "{d:?}");
            apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(0));
        }
        assert_eq!((g.life(g.attacker), g.life(g.defender())), (life, 20));
        assert!(!matches!(*g.s.pending(), Pending::DeclareAttackers { .. }));
    }
}
