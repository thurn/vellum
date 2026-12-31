//! What a candidate would lead to ([`add_previews`]): the permanents a payment taps, the
//! attackers a blocker may block and what a count of targets lets the first target be, read
//! from the view a player is sent.

use vellum_cards::{CARDS, names};
use vellum_engine::card::Purpose;
use vellum_engine::card::{Castings, ObjectAbility};
use vellum_engine::{
    Candidates, Choice, Decision, DecisionKind, GameTable, Large, Layout, Observation, Opt,
    PlayerSet, Profile, Replay, Scratch, Slot, SlotId as _, State, Step, TurnStep, apply, next,
};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_session::auto_pay::plain_plan;
use vellum_session::preview::{add_previews, tapped};
use vellum_session::protocol::{DecisionId, Moment, player_view};
use vellum_session::protocol::{ObjectId, Payment, TargetRef};
use vellum_session::{SessionId, Status, StopsSetting};

/// The candidate at `i` as a choice.
fn choice(i: usize) -> Choice {
    Choice(u16::try_from(i).expect("at most 64 candidates"))
}

/// What the player deciding `d` in `s` is shown for each of its candidates, in candidate order:
/// the ways it is paid, the attackers it may block and the targets it may pick first.
fn previewed(s: &State, t: &GameTable, d: &Decision) -> Vec<Preview> {
    counted(s, t, &mut Scratch::new(), d)
}

/// What one candidate leads to: its payments, the attackers it may block and its first targets.
type Preview = (Vec<Payment>, Vec<ObjectId>, Vec<TargetRef>);

/// [`previewed`], with the engine's work for the payments counted in `x`.
fn counted<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    x: &mut Scratch<L>,
    d: &Decision<L>,
) -> Vec<Preview> {
    let id = DecisionId {
        session: SessionId(1),
        seq: 1,
    };
    let mut view = player_view(
        t,
        Observation::new(s, d.decider),
        Moment::Deciding(id, d, None),
        StopsSetting::SMART,
        &[],
    );
    add_previews(&mut view, s, t, x, d);
    let Status::Deciding { decision } = view.status else {
        panic!("the decision is open");
    };
    decision
        .candidates
        .into_iter()
        .map(|c| (c.payments, c.blocks, c.targets))
        .collect()
}

fn payments(s: &State, t: &GameTable, d: &Decision) -> Vec<Vec<Payment>> {
    previewed(s, t, d).into_iter().map(|c| c.0).collect()
}

fn blocks(s: &State, t: &GameTable, d: &Decision) -> Vec<Vec<ObjectId>> {
    previewed(s, t, d).into_iter().map(|c| c.1).collect()
}

fn targets(s: &State, t: &GameTable, d: &Decision) -> Vec<Vec<TargetRef>> {
    previewed(s, t, d).into_iter().map(|c| c.2).collect()
}

/// The first decision of a scenario with `hand` and `battlefield` for the first player,
/// in their main phase, and the ways each of its candidates pays.
fn priority(hand: &'static [&'static str], battlefield: &'static [Permanent]) -> Paid {
    let scenario = Scenario::new("payments")
        .hand(P0, hand)
        .permanents(P0, battlefield);
    let (t, mut s) = vellum_scenario::position(&CARDS, &scenario).unwrap();
    let Step::Decide(d) = next(&mut s, &t, &mut Scratch::new(), &mut Replay) else {
        panic!("a decision");
    };
    assert_eq!(d.kind, DecisionKind::Priority);
    let payments = payments(&s, &t, &d);
    let Candidates::Options(opts) = d.candidates else {
        panic!("options");
    };
    let named = |slot: Slot| s.definition_name(&t, slot);
    Paid(
        opts.iter()
            .zip(payments)
            .map(|(&o, p)| {
                let card = match o {
                    Opt::Cast { slot, how } => Some((named(slot), how.costs() == Castings::NONE)),
                    _ => None,
                };
                let taps = p
                    .into_iter()
                    .map(|p| {
                        (
                            p.x,
                            p.plan,
                            p.taps
                                .iter()
                                .map(|&t| named(Slot::from_num(t.0).unwrap()))
                                .collect(),
                        )
                    })
                    .collect();
                (card, taps)
            })
            .collect(),
    )
}

/// A payment as (X, plan, the names of the permanents it taps).
type Named = (Option<u64>, Option<u16>, Vec<&'static str>);

/// A cast as (the card, whether with no optional cost).
type Cast = Option<(&'static str, bool)>;

/// Per candidate: the cast it is, if one, and its payments.
struct Paid(Vec<(Cast, Vec<Named>)>);

impl Paid {
    fn cast(&self, card: &str, plain: bool) -> &[Named] {
        &self
            .0
            .iter()
            .find(|(c, _)| *c == Some((card, plain)))
            .expect("the cast is offered")
            .1
    }
}

const ISLANDS: &[Permanent] = &[Permanent::new(names::ISLAND); 4];

#[test]
fn a_kicked_cast_pays_for_each_value_of_x() {
    let paid = priority(&[names::THIEVING_SKYDIVER], ISLANDS);
    let island = names::ISLAND;
    // {1}{U}: two Islands.
    assert_eq!(
        paid.cast(names::THIEVING_SKYDIVER, true),
        [(None, None, vec![island; 2])]
    );
    // Kicker {X}, X from 1 as far as four Islands go.
    assert_eq!(
        paid.cast(names::THIEVING_SKYDIVER, false),
        [
            (Some(1), None, vec![island; 3]),
            (Some(2), None, vec![island; 4])
        ]
    );
    // Nothing to pay for anything else: passing.
    assert!(
        paid.0
            .iter()
            .filter(|(c, _)| c.is_none())
            .all(|(_, p)| p.is_empty())
    );
}

#[test]
fn each_value_of_x_says_the_total_cost_it_makes() {
    let scenario = Scenario::new("payments")
        .hand(P0, &[names::THIEVING_SKYDIVER])
        .permanents(P0, ISLANDS);
    let (t, mut s) = vellum_scenario::position(&CARDS, &scenario).unwrap();
    let Step::Decide(d) = next(&mut s, &t, &mut Scratch::new(), &mut Replay) else {
        panic!("a decision");
    };
    let costs: Vec<_> = payments(&s, &t, &d)
        .into_iter()
        .flatten()
        .map(|p| (p.x, p.cost))
        .collect();
    // {1}{U}, kicker {X}: the plain cast has no X to price.
    assert_eq!(
        costs,
        [
            (None, None),
            (Some(1), Some("{2}{U}".to_owned())),
            (Some(2), Some("{3}{U}".to_owned())),
        ]
    );
}

#[test]
fn paying_for_a_spell_unless_countered_lights_what_pays() {
    use vellum_scenario::{Action, Pick};
    // Thundertrap Trainer taps two of four lands; Mana Tithe asks {1} of the rest.
    const SCENARIO: Scenario = Scenario::new("payments")
        .at(3, P0, TurnStep::PrecombatMain)
        .permanents(P0, &[Permanent::new(names::ISLAND); 4])
        .hand(P0, &[names::THUNDERTRAP_TRAINER])
        .library(P0, &[names::ISLAND; 4])
        .permanents(P1, &[Permanent::new(names::PLAINS)])
        .hand(P1, &[names::MANA_TITHE])
        .library(P1, &[names::ISLAND; 4])
        .actions(&[
            Action::cast(P0, names::THUNDERTRAP_TRAINER),
            Action::cast(P1, names::MANA_TITHE),
            Action::answer(P0, DecisionKind::YesNo, Pick::No),
        ]);
    let mut seen = None;
    vellum_scenario::visit(&CARDS, &SCENARIO, |t, s, d| {
        if d.prompt.purpose == Purpose::UnlessPays {
            let untapped =
                |ObjectId(slot): ObjectId| !s.object(Slot::from_num(slot).unwrap()).is_tapped();
            let paid = payments(s, t, d);
            let yes = (0..d.len())
                .position(|i| d.candidates.option(choice(i)) == Some(Opt::Yes))
                .expect("a yes");
            seen = Some(
                paid.iter()
                    .enumerate()
                    .map(|(i, p)| {
                        let taps = p.iter().flat_map(|p| p.taps.iter().copied());
                        (i == yes, taps.filter(|&s| untapped(s)).count())
                    })
                    .collect::<Vec<_>>(),
            );
        }
    })
    .unwrap();
    // Yes taps one untapped Island; No taps nothing.
    let mut seen = seen.expect("the payment is asked");
    seen.sort_unstable();
    assert_eq!(seen, [(false, 0), (true, 1)]);
}

#[test]
fn a_payment_shows_the_treasure_it_sacrifices() {
    use vellum_cards::tokens::TREASURE_TOKEN;
    use vellum_scenario::Action;
    const SIX_PLAINS: &[Permanent] = &[Permanent::new(names::PLAINS); 6];
    // Beza taps four of five Plains and makes a Treasure (P1 has six lands to five), then
    // the last Plains and the Treasure cast the Skydiver.
    const SCENARIO: Scenario = Scenario::new("payments")
        .hand(
            P0,
            &[names::BEZA_THE_BOUNDING_SPRING, names::THIEVING_SKYDIVER],
        )
        .permanents(P0, &[Permanent::new(names::PLAINS); 5])
        .library(P0, &[names::ISLAND])
        .permanents(P1, SIX_PLAINS)
        .actions(&[
            Action::cast(P0, names::BEZA_THE_BOUNDING_SPRING),
            Action::Resolve,
            Action::Resolve,
            Action::cast(P0, names::THIEVING_SKYDIVER),
        ]);
    let mut taps = Vec::new();
    vellum_scenario::visit(&CARDS, &SCENARIO, |t, s, d| {
        let named = |ObjectId(slot): ObjectId| s.definition_name(t, Slot::from_num(slot).unwrap());
        taps = payments(s, t, d)
            .into_iter()
            .zip((0..d.len()).map(|i| d.candidates.option(choice(i))))
            .filter(|(_, o)| {
                matches!(
                    o,
                    Some(Opt::Cast { how, .. }) if how.costs() == Castings::NONE
                )
            })
            .flat_map(|(p, _)| p)
            .map(|p| p.taps.iter().map(|&t| named(t)).collect::<Vec<_>>())
            .collect();
    })
    .unwrap();
    assert_eq!(taps, [vec![names::PLAINS, TREASURE_TOKEN]]);
}

#[test]
fn plans_that_leave_different_mana_floating_tap_different_permanents() {
    const LANDS: &[Permanent] = &[
        Permanent::new(names::ISLAND),
        Permanent::new(names::ISLAND),
        Permanent::new(names::MANA_CRYPT),
    ];
    let paid = priority(&[names::THIEVING_SKYDIVER], LANDS);
    // Two Islands, leaving nothing floating; or an Island and the Crypt, leaving {C}.
    assert_eq!(
        paid.cast(names::THIEVING_SKYDIVER, true),
        [
            (None, Some(0), vec![names::ISLAND, names::ISLAND]),
            (None, Some(1), vec![names::ISLAND, names::MANA_CRYPT]),
        ]
    );
}

#[test]
fn each_value_of_x_is_paid_by_its_default_plan_alone() {
    const LANDS: &[Permanent] = &[
        Permanent::new(names::ISLAND),
        Permanent::new(names::ISLAND),
        Permanent::new(names::ISLAND),
        Permanent::new(names::MANA_CRYPT),
    ];
    let paid = priority(&[names::THIEVING_SKYDIVER], LANDS);
    // Kicker {X}: each X could tap the Crypt or not, leaving different mana floating, but the
    // UI shows one payment for each X, the engine's default plan. Paying every plan of every X
    // on its own copy of the game grew with the plans, into the thousands with mana floating.
    assert_eq!(
        paid.cast(names::THIEVING_SKYDIVER, false),
        [
            (
                Some(1),
                None,
                vec![names::ISLAND, names::ISLAND, names::ISLAND]
            ),
            (
                Some(2),
                None,
                vec![names::ISLAND, names::ISLAND, names::MANA_CRYPT]
            ),
            (
                Some(3),
                None,
                vec![
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::MANA_CRYPT
                ]
            ),
        ]
    );
}

#[test]
fn a_payment_keeps_open_the_colours_the_hand_needs() {
    // {1}{U} from three Islands and a Plains: the Plains pays {1}, so the two Islands
    // left still cast Mana Drain ({U}{U}), even with cards in hand that want {W}, of
    // which the two lands left could cast only one.
    const LANDS: &[Permanent] = &[
        Permanent::new(names::ISLAND),
        Permanent::new(names::ISLAND),
        Permanent::new(names::ISLAND),
        Permanent::new(names::PLAINS),
    ];
    let jace = names::JACE_VRYNS_PRODIGY;
    for hand in [
        &[jace, names::MANA_DRAIN][..],
        &[jace, names::MANA_DRAIN, names::GET_LOST],
        &[jace, names::GET_LOST, names::MANA_DRAIN],
        &[jace, names::MANA_DRAIN, names::GET_LOST, names::OUST],
    ] {
        let paid = priority(hand.to_vec().leak(), LANDS);
        assert_eq!(
            paid.cast(jace, true),
            [(None, None, vec![names::ISLAND, names::PLAINS])],
            "with {hand:?}"
        );
    }
}

#[test]
fn a_blocker_may_block_the_attackers_its_evasion_allows() {
    const ATTACKERS: &[Permanent] = &[
        Permanent::new(names::THUNDERTRAP_TRAINER),
        Permanent::new(names::THIEVING_SKYDIVER),
    ];
    const BLOCKERS: &[Permanent] = &[
        Permanent::new(names::ELITE_SPELLBINDER),
        Permanent::new(names::OVERLORD_OF_THE_MISTMOORS),
    ];
    let scenario = Scenario::new("blocks")
        .at(2, P0, TurnStep::BeginningOfCombat)
        .permanents(P0, ATTACKERS)
        .permanents(P1, BLOCKERS);
    let (t, mut s) = vellum_scenario::position(&CARDS, &scenario).unwrap();
    let named = |s: &State, slot: Slot| s.definition_name(&t, slot);
    let mut scratch = Scratch::new();
    // Pass to combat and attack with both; the defending player's block declaration opens.
    let d = loop {
        let Step::Decide(d) = next(&mut s, &t, &mut scratch, &mut Replay) else {
            panic!("a decision");
        };
        let Candidates::Options(opts) = &d.candidates else {
            panic!("options");
        };
        let pick = match d.kind {
            DecisionKind::Blocker => break d,
            DecisionKind::Attacker => opts
                .iter()
                .position(|o| matches!(o, Opt::Attack { .. }))
                .unwrap_or(0),
            _ => opts.iter().position(|o| *o == Opt::Pass).unwrap_or(0),
        };
        apply(&mut s, &t, &mut scratch, &mut Replay, choice(pick));
    };
    let Candidates::Options(opts) = &d.candidates else {
        panic!("options");
    };
    let blocks: Vec<_> = opts
        .iter()
        .zip(blocks(&s, &t, &d))
        .filter_map(|(o, b)| {
            let Opt::Block(blocker) = *o else {
                assert!(b.is_empty(), "only a blocker blocks");
                return None;
            };
            let attackers = b
                .into_iter()
                .map(|a| named(&s, Slot::from_num(a.0).unwrap()));
            Some((named(&s, blocker), attackers.collect::<Vec<_>>()))
        })
        .collect();
    // A flyer blocks either attacker; a creature without flying or reach only the one
    // without flying (CR 702.9b).
    assert_eq!(
        blocks,
        [
            (
                names::ELITE_SPELLBINDER,
                vec![names::THUNDERTRAP_TRAINER, names::THIEVING_SKYDIVER]
            ),
            (
                names::OVERLORD_OF_THE_MISTMOORS,
                vec![names::THUNDERTRAP_TRAINER]
            ),
        ]
    );
}

#[test]
fn up_to_one_target_previews_what_the_target_may_be() {
    const TEFERI: &[Permanent] = &[Permanent::new(names::TEFERI_TIME_RAVELER)];
    const STAFF: &[Permanent] = &[Permanent::new(names::STAFF_OF_THE_STORYTELLER)];
    let scenario = Scenario::new("targets")
        .permanents(P0, TEFERI)
        .permanents(P1, STAFF);
    let (t, mut s) = vellum_scenario::position(&CARDS, &scenario).unwrap();
    let named =
        |s: &State, ObjectId(slot): ObjectId| s.definition_name(&t, Slot::from_num(slot).unwrap());
    let mut scratch = Scratch::new();
    // Teferi's −3, its third ability: "Return up to one target artifact, creature, or
    // enchantment to its owner's hand."
    let d = loop {
        let Step::Decide(d) = next(&mut s, &t, &mut scratch, &mut Replay) else {
            panic!("a decision");
        };
        if d.kind == DecisionKind::TargetCount {
            break d;
        }
        let Candidates::Options(opts) = &d.candidates else {
            panic!("options");
        };
        let minus = opts
            .iter()
            .position(
                |o| matches!(o, Opt::Activate { ability, .. } if *ability == ObjectAbility::own(2)),
            )
            .expect("Teferi's −3");
        apply(&mut s, &t, &mut scratch, &mut Replay, choice(minus));
    };
    let Candidates::Options(opts) = &d.candidates else {
        panic!("options");
    };
    let previews: Vec<_> = opts
        .iter()
        .zip(targets(&s, &t, &d))
        .map(|(&o, targets)| {
            let what: Vec<_> = targets
                .into_iter()
                .map(|target| match target {
                    TargetRef::Object { slot } => named(&s, slot),
                    TargetRef::Player { .. } => panic!("a player target"),
                    TargetRef::Ability { .. } => panic!("an ability target"),
                })
                .collect();
            (o, what)
        })
        .collect();
    // No target names nothing; one target, the Staff, the only artifact, creature or
    // enchantment.
    assert_eq!(
        previews,
        [
            (Opt::Number(0), vec![]),
            (Opt::Number(1), vec![names::STAFF_OF_THE_STORYTELLER]),
        ]
    );
}

#[test]
fn a_cast_with_dozens_of_plans_previews_its_default_alone() {
    // Cascading Cataracts turns {5} from other lands into five mana in any colours, so a cast
    // beside it has many plans. Playing out each, and each plan the engine asked for after
    // one, never finished building the view.
    const LANDS: &[Permanent] = &[
        Permanent::new(names::ISLAND),
        Permanent::new(names::ISLAND),
        Permanent::new(names::PLAINS),
        Permanent::new(names::PLAINS),
        Permanent::new(names::SWAMP),
        Permanent::new(names::SWAMP),
        Permanent::new(names::MOUNTAIN),
        Permanent::new(names::MOUNTAIN),
        Permanent::new(names::CASCADING_CATARACTS),
    ];
    let jace = priority(&[names::JACE_VRYNS_PRODIGY], LANDS);
    assert_eq!(
        jace.cast(names::JACE_VRYNS_PRODIGY, true),
        [(None, Some(0), vec![names::ISLAND, names::ISLAND])]
    );
    // A cast with a handful of plans still previews every one.
    let wrath = priority(&[names::WRATH_OF_GOD], LANDS);
    let plans: Vec<Option<u16>> = wrath
        .cast(names::WRATH_OF_GOD, true)
        .iter()
        .map(|p| p.1)
        .collect();
    assert_eq!(plans, (0..6).map(Some).collect::<Vec<_>>());
}

/// Two lands of each kind of mana to float, a Swamp and two Mountains to leave untapped, and
/// Illusionary Mask with its {X} ability.
const FLOATING: &[Permanent] = &[
    Permanent::new(names::PLAINS),
    Permanent::new(names::PLAINS),
    Permanent::new(names::ISLAND),
    Permanent::new(names::ISLAND),
    Permanent::new(names::SWAMP),
    Permanent::new(names::SWAMP),
    Permanent::new(names::MOUNTAIN),
    Permanent::new(names::MOUNTAIN),
    Permanent::new(names::FOREST),
    Permanent::new(names::FOREST),
    Permanent::new(names::WASTES),
    Permanent::new(names::WASTES),
    Permanent::new(names::SWAMP),
    Permanent::new(names::MOUNTAIN),
    Permanent::new(names::MOUNTAIN),
    Permanent::new(names::ILLUSIONARY_MASK),
];

/// A player who had floated most of their lands' mana and announced X for Illusionary Mask
/// waited minutes: Auto Pay and then the preview paid each of hundreds of plans, and searched
/// all the plans again several times for each. The work is counted in searches, not in time.
#[test]
fn hundreds_of_plans_are_paid_from_one_search() {
    let scenario = Scenario::new("floating")
        .hand(P0, &[names::GRIZZLY_BEARS])
        .permanents(P0, FLOATING);
    let (t, small) = vellum_scenario::position(&CARDS, &scenario).unwrap();
    let mut s: State<Large> = small.widen();
    s.set_profile(Profile {
        taps_mana: PlayerSet::only(P0),
        ..s.profile()
    });
    let mut x = Scratch::new();
    let mut pick = |s: &mut State<Large>, wanted: &dyn Fn(Opt<Large>) -> bool| {
        let Step::Decide(d) = next(s, &t, &mut x, &mut Replay) else {
            panic!("a decision");
        };
        let c = (0..d.len())
            .map(choice)
            .find(|&c| d.candidates.option(c).is_some_and(wanted))
            .unwrap_or_else(|| panic!("{d:?}"));
        apply(s, &t, &mut x, &mut Replay, c);
    };
    let lands: Vec<_> = (s.battlefield().iter().copied())
        .filter(|&slot| s.definition_name(&t, slot) != names::ILLUSIONARY_MASK)
        .collect();
    for name in [
        names::PLAINS,
        names::ISLAND,
        names::SWAMP,
        names::MOUNTAIN,
        names::FOREST,
        names::WASTES,
    ] {
        let named = lands.iter().filter(|&&l| s.definition_name(&t, l) == name);
        for &land in named.take(2).collect::<Vec<_>>() {
            pick(
                &mut s,
                &|o| matches!(o, Opt::Mana { slot, .. } if slot == land),
            );
        }
    }
    pick(&mut s, &|o| matches!(o, Opt::Activate { .. }));

    let open = |s: &mut State<Large>| match next(s, &t, &mut Scratch::new(), &mut Replay) {
        Step::Decide(d) => d,
        Step::Over(outcome) => panic!("{outcome:?}"),
    };
    let d = open(&mut s);
    assert_eq!((d.kind, d.len()), (DecisionKind::X, 16));
    let mut x = Scratch::new();
    let previews = counted(&s, &t, &mut x, &d);
    assert!(previews.iter().all(|p| p.0.len() == 1), "a payment per X");
    // Each X asks for its plans, lists them and pays with the first.
    assert!(x.counts.solver_runs <= 4 * 16, "{:?}", x.counts);

    apply(&mut s, &t, &mut Scratch::new(), &mut Replay, choice(8));
    let d = open(&mut s);
    assert_eq!(d.kind, DecisionKind::PaymentPlan);
    assert!(d.len() > 50, "only {} plans", d.len());
    let mut x = Scratch::new();
    let previews = counted(&s, &t, &mut x, &d);
    assert_eq!(x.counts.solver_runs, 1, "one search for every plan");
    let mut x = Scratch::new();
    let auto = plain_plan(&s, &t, &mut x, &d).expect("a plan that only taps");
    assert_eq!(x.counts.solver_runs, 1, "one search for every plan");

    let auto = (0..d.len()).find(|&i| choice(i) == auto).unwrap();

    // Each plan is paid as `apply` pays it.
    let mut least = u64::MAX;
    for i in (0..d.len()).step_by(7).chain([auto]) {
        let mut paid = s.clone();
        apply(&mut paid, &t, &mut Scratch::new(), &mut Replay, choice(i));
        assert_eq!(previews[i].0[0].taps, tapped(&s, &paid, &t), "plan {i}");
        let left = paid.player(P0).mana().amounts().iter().sum();
        least = least.min(left);
        if i == auto {
            assert_eq!(left, least, "Auto Pay spends the most floating mana");
        }
    }
}

/// The payments shown for the activation of Goblin Test Pilot, "any target chosen at random", whose
/// controller has two untapped Islands and whose opponent has `theirs`.
fn pilot_payments(theirs: &'static [Permanent]) -> Vec<Payment> {
    const MINE: &[Permanent] = &[
        Permanent::new(names::GOBLIN_TEST_PILOT),
        Permanent::new(names::ISLAND),
        Permanent::new(names::ISLAND),
    ];
    let scenario = Scenario::new("random target")
        .permanents(P0, MINE)
        .permanents(P1, theirs);
    let (t, mut s) = vellum_scenario::position(&CARDS, &scenario).unwrap();
    let Step::Decide(d) = next(&mut s, &t, &mut Scratch::new(), &mut Replay) else {
        panic!("a decision");
    };
    let payments = payments(&s, &t, &d);
    let Candidates::Options(opts) = d.candidates else {
        panic!("options");
    };
    opts.iter()
        .zip(payments)
        .find(|&(&o, _)| {
            matches!(o, Opt::Activate { slot, .. }
                if s.definition_name(&t, slot) == names::GOBLIN_TEST_PILOT)
        })
        .expect("the Pilot's ability is offered")
        .1
}

/// The lands a preview marks would say whether a permanent that costs {2} more to target is about
/// to be drawn, so none is shown where the game has such a cost.
#[test]
fn the_payment_for_a_random_target_does_not_tell_what_will_be_drawn() {
    const TAXED: &[Permanent] = &[
        Permanent::new(names::KOPALA_WARDEN_OF_WAVES),
        Permanent::new(names::MERFOLK_OF_THE_PEARL_TRIDENT),
    ];
    const PLAIN: &[Permanent] = &[Permanent::new(names::MERFOLK_OF_THE_PEARL_TRIDENT)];
    assert_eq!(pilot_payments(TAXED), []);
    assert_eq!(pilot_payments(PLAIN).len(), 1);
}
