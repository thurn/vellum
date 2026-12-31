//! What a candidate would lead to, played out on a copy of the game: what a cast or an
//! activation would tap, so the UI can light the permanents a payment taps before the player
//! commits to it and tell payment plans apart by what they tap rather than by number; and which
//! attackers a blocker may block, so the UI can take a whole block declaration in any order
//! before it sends the engine's picks; and what a count of targets lets the first target be, so
//! the UI can take the count with the target.

use vellum_engine::card::{AbilityKind, Purpose};
use vellum_engine::layout::Queue;
use vellum_engine::state::Pending;
use vellum_engine::table::Capability;
use vellum_engine::{
    Candidates, Choice, Decision, DecisionKind, GameTable, Layout, Number as _, Opt, Replay,
    Scratch, Seat, SlotId, State, Step, Zone, apply, apply_decided, apply_each, cost_awaits_draw,
    cost_being_cast, next,
};

use crate::prompt::forced;
use crate::protocol::ObjectId;
use crate::protocol::Status;
use crate::protocol::{Payment, PlayerView, TargetRef};

/// Adds to `view`, at the open decision `d` in `s`, the ways each candidate is paid
/// ([`payments`]) and the attackers each blocker may block ([`blocks`]). They read the whole
/// state, not the viewer's observation, but only the costs, the viewer's own permanents and
/// the attackers' public characteristics decide them. `scratch` counts the work of the payments.
pub fn add_previews<L: Layout>(
    view: &mut PlayerView,
    s: &State<L>,
    t: &GameTable,
    scratch: &mut Scratch<L>,
    d: &Decision<L>,
) {
    if let Status::Deciding { decision } = &mut view.status {
        for (((c, p), b), targets) in decision
            .candidates
            .iter_mut()
            .zip(payments(s, t, scratch, d))
            .zip(blocks(s, t, d))
            .zip(targets(s, t, d))
        {
            c.payments = p;
            c.blocks = b;
            c.targets = targets;
        }
    }
}

/// The candidate at `i` as a choice.
fn choice(i: usize) -> Choice {
    Choice::at(i)
}

/// The attackers each candidate of `d`, the open decision in `s`, may block, by slot, in
/// candidate order: none but for a blocker of the block declaration.
///
/// [CR 509.1a](https://yawgatog.com/resources/magic-rules/#R5091a): "For each of the chosen
/// creatures, the defending player chooses one creature for it to block that's attacking that
/// player, a planeswalker they control, or a battle they protect." The engine asks it as the
/// pick after the blocker, with evasion pruning the attackers (architecture §11); identical
/// attackers are one candidate (§7.2).
fn blocks<L: Layout>(s: &State<L>, t: &GameTable, d: &Decision<L>) -> Vec<Vec<ObjectId>> {
    let Candidates::Options(opts) = &d.candidates else {
        return vec![Vec::new(); d.len()];
    };
    opts.iter()
        .enumerate()
        .map(|(i, &o)| {
            if d.kind != DecisionKind::Blocker || !matches!(o, Opt::Block(_)) {
                return Vec::new();
            }
            let mut copy = forced(s);
            let mut scratch = Scratch::for_trial();
            apply(&mut copy, t, &mut scratch, &mut Replay, choice(i));
            match next(&mut copy, t, &mut scratch, &mut Replay) {
                // The attackers offered, which are objects.
                Step::Decide(d) if d.kind == DecisionKind::BlockTarget => d
                    .object_candidates()
                    .map(|slot| ObjectId(slot.num()))
                    .collect(),
                _ => Vec::new(),
            }
        })
        .collect()
}

/// What the first target each candidate of `d`, the open decision in `s`, announces may be,
/// in candidate order: none but for a count of targets above zero.
///
/// [CR 601.2c](https://yawgatog.com/resources/magic-rules/#R6012c): "If the spell has a
/// variable number of targets, the player announces how many targets they will choose before
/// they announce those targets." The engine asks the targets as the picks after the count;
/// identical objects are one candidate (§7.2).
fn targets<L: Layout>(s: &State<L>, t: &GameTable, d: &Decision<L>) -> Vec<Vec<TargetRef>> {
    let Candidates::Options(opts) = &d.candidates else {
        return vec![Vec::new(); d.len()];
    };
    let side = |p: Seat| crate::protocol::side_in(s, d.decider, p);
    opts.iter()
        .enumerate()
        .map(|(i, &o)| {
            if d.kind != DecisionKind::TargetCount || o == Opt::Number(L::Count::from(0)) {
                return Vec::new();
            }
            let mut copy = forced(s);
            let mut scratch = Scratch::for_trial();
            apply(&mut copy, t, &mut scratch, &mut Replay, choice(i));
            match next(&mut copy, t, &mut scratch, &mut Replay) {
                Step::Decide(next) if next.kind == DecisionKind::Target => match &next.candidates {
                    Candidates::Objects(_) => next
                        .object_candidates()
                        .map(|slot| TargetRef::Object {
                            slot: ObjectId(slot.num()),
                        })
                        .collect(),
                    Candidates::Options(_)
                    | Candidates::Catalog(_)
                    | Candidates::NumberRange(_) => next
                        .candidates
                        .options()
                        .filter_map(|o| match o {
                            Opt::Player(p) => Some(TargetRef::Player { player: side(p) }),
                            // "Any target" lists the permanents it can choose after the players.
                            Opt::Object(slot) => Some(TargetRef::Object {
                                slot: ObjectId(slot.num()),
                            }),
                            Opt::Ability(place) => Some(TargetRef::Ability {
                                place: place.into(),
                            }),
                            _ => None,
                        })
                        .collect(),
                },
                _ => Vec::new(),
            }
        })
        .collect()
}

/// The ways each candidate of `d`, the open decision in `s`, can be paid, in candidate order:
/// none for a candidate that starts no cast or activation, or for one whose cost a target still to
/// be drawn at random may change ([`cost_awaits_draw`]), as its payment would tell what is drawn.
///
/// [CR 601.2b](https://yawgatog.com/resources/magic-rules/#R6012b): "If the spell has a
/// variable cost that will be paid as it's being cast (such as an {X} in its mana cost; see
/// rule 107.3), the player announces the value of that variable." So a cast that asks for X
/// has a payment per value. [CR 601.2g](https://yawgatog.com/resources/magic-rules/#R6012g):
/// "If the total cost includes a mana payment, the player then has a chance to activate mana
/// abilities"; the engine settles which sources among plans with the same consequences
/// (architecture §10), so a payment per plan it offers.
///
/// The payment plans of a cast are each played out from one search ([`apply_each`]). A plan
/// question asked within a resolution searches again for each plan, so there, past
/// [`PLANS_PREVIEWED`], the first plan that taps the same permanents as one before it is the last
/// played out: the prompt tells plans apart by what they tap, and draws none of them once two tap
/// the same.
fn payments<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    scratch: &mut Scratch<L>,
    d: &Decision<L>,
) -> Vec<Vec<Payment>> {
    let Candidates::Options(opts) = &d.candidates else {
        return vec![Vec::new(); d.len()];
    };
    let mut before_scratch = Scratch::for_trial();
    let before = if matches!(s.pending(), Pending::Resolving(_)) {
        vellum_engine::view(s, t, &mut before_scratch)
    } else {
        s
    };
    if d.kind == DecisionKind::PaymentPlan {
        return plan_payments(s, before, t, scratch, d);
    }
    opts.iter()
        .enumerate()
        .map(|(i, &o)| {
            let at = match (d.kind, o) {
                (
                    _,
                    Opt::Cast { .. }
                    | Opt::Activate { .. }
                    | Opt::TurnFaceUp(_)
                    | Opt::PlotTop(_)
                    | Opt::CancelDelayed(_)
                    | Opt::EndEffect(_)
                    | Opt::Unlock { .. }
                    | Opt::Lock { .. },
                ) => Payment::default(),
                (DecisionKind::X, Opt::Number(n)) => Payment {
                    x: Some(vellum_engine::UnsignedNumber::to_u64(n)),
                    ..Payment::default()
                },
                (DecisionKind::YesNo, Opt::Yes)
                    if matches!(d.prompt.purpose, Purpose::UnlessPays | Purpose::MayPay) =>
                {
                    return vec![unless_paid(s, t, d, i)];
                }
                _ => return Vec::new(),
            };
            // Playing the cast out on the copy would draw the target the game is about to draw.
            if cost_awaits_draw(before, t, o) {
                return Vec::new();
            }
            // The walk sees where the cast ends.
            let at = priced(at, before, t);
            let mut copy = forced(s);
            apply(&mut copy, t, scratch, &mut Replay, choice(i));
            let mut out = Vec::new();
            walk(before, copy, t, scratch, (d.player, &at), &mut out);
            out
        })
        .collect()
}

/// [`payments`] at a choice among payment plans.
fn plan_payments<L: Layout>(
    s: &State<L>,
    before: &State<L>,
    t: &GameTable,
    scratch: &mut Scratch<L>,
    d: &Decision<L>,
) -> Vec<Vec<Payment>> {
    let searches_each = d.len() > PLANS_PREVIEWED && !matches!(s.pending(), Pending::Casting(_));
    let mut out: Vec<Vec<Payment>> = Vec::with_capacity(d.len());
    let each = &mut |c, paid, scratch: &mut Scratch<L>| {
        let at = match d.candidates.option(c) {
            Some(Opt::Plan(plan)) => Payment {
                plan: Some(plan.into()),
                ..Payment::default()
            },
            // An activation offered beside the plans.
            Some(Opt::Activate { .. }) => Payment::default(),
            _ => {
                out.push(Vec::new());
                return true;
            }
        };
        let mut payments = Vec::new();
        walk(before, paid, t, scratch, (d.player, &at), &mut payments);
        let taps = |payments: &[Payment]| payments.first().map(|p| p.taps.clone());
        let shown = taps(&payments);
        let repeated = searches_each && shown.is_some() && out.iter().any(|p| taps(p) == shown);
        out.push(payments);
        !repeated
    };
    apply_each(forced(s), t, scratch, &mut Replay, d, each);
    out.resize(d.len(), Vec::new());
    out
}

/// What paying an "unless pays" cost taps, by the yes at `i` of `d`, the open decision in `s`,
/// and the engine's default payment plan
/// ([CR 118.12a](https://yawgatog.com/resources/magic-rules/#R11812a): "This means the same
/// thing as '[A player may do something else]. If [that player doesn't], [do something].'"),
/// so the UI can light the permanents that would pay.
fn unless_paid<L: Layout>(s: &State<L>, t: &GameTable, d: &Decision<L>, i: usize) -> Payment {
    let mut copy = forced(s);
    let mut scratch = Scratch::for_trial();
    apply(&mut copy, t, &mut scratch, &mut Replay, choice(i));
    while let Step::Decide(paying) = next(&mut copy, t, &mut scratch, &mut Replay)
        && paying.player == d.player
        // "Unless you waterbend {2}" taps permanents before the mana is paid.
        && matches!(paying.prompt.purpose, Purpose::Mana | Purpose::Waterbend)
    {
        apply(&mut copy, t, &mut scratch, &mut Replay, Choice(0));
    }
    Payment {
        taps: tapped(s, &copy, t),
        ..Payment::default()
    }
}

/// Whether a cast or face-up payment is still in progress in `s`, including a cast
/// inside a paused resolution whose state is visible only in the replayed view.
fn casting_in_progress<L: Layout>(s: &State<L>, t: &GameTable, scratch: &mut Scratch<L>) -> bool {
    match s.pending() {
        Pending::Casting(_)
        | Pending::TurningFaceUp { .. }
        | Pending::UnlockingDoor { .. }
        | Pending::PlottingTop { .. }
        | Pending::CancelDelayedPayment { .. }
        | Pending::EndEffectPayment { .. } => true,
        Pending::Resolving(_) => {
            matches!(
                vellum_engine::view(s, t, scratch).pending(),
                Pending::Casting(_)
            )
        }
        _ => false,
    }
}

/// The most payment plans a cast may offer and have each played out; a cast with more has
/// only its default plan, the first, played out. Playing a plan out copies the game and
/// searches its plans again, and beside a source that makes mana in any combination of colors
/// a cast offers dozens of plans, each search of which is slow. The prompts read only a
/// cast's first payment.
const PLANS_PREVIEWED: usize = 8;

/// Answers the rest of the cast in `s`: every value of X, each payment plan of a cast with no
/// X (the default alone past [`PLANS_PREVIEWED`]), each on a copy, and the first answer to anything else (targets cost the same whichever is
/// chosen; a cast with an X takes its default plan).
/// Pushes what `payer` tapped for each finished cast, from `before` on.
fn walk<L: Layout>(
    before: &State<L>,
    mut s: State<L>,
    t: &GameTable,
    scratch: &mut Scratch<L>,
    (payer, at): (Seat, &Payment),
    out: &mut Vec<Payment>,
) {
    while casting_in_progress(&s, t, scratch) {
        let Step::Decide(d) = next(&mut s, t, scratch, &mut Replay) else {
            return;
        };
        let Candidates::Options(opts) = &d.candidates else {
            apply_decided(&mut s, t, scratch, &mut Replay, &d, Choice(0));
            continue;
        };
        let branch = |o: Opt<L>| match (d.kind, o) {
            (DecisionKind::X, Opt::Number(n)) => Some(Payment {
                x: Some(vellum_engine::UnsignedNumber::to_u64(n)),
                ..at.clone()
            }),
            // A cast with a value of X takes its default plan, the first, which is the one
            // payment the UI shows for that X. Branching on every plan of every X made the
            // walk pay each pair on its own copy of the game: with mana floating, a cast with
            // twenty values of X offered dozens of plans for each, so one view took minutes.
            //
            // A later plan question of the same cast takes its default too: after some plans
            // the engine asks again with as many to choose from, and branching each time
            // multiplied the copies until the view was never built.
            (DecisionKind::PaymentPlan, Opt::Plan(plan))
                if opts.len() > 1 && at.x.is_none() && at.plan.is_none() =>
            {
                Some(Payment {
                    plan: Some(plan.into()),
                    ..at.clone()
                })
            }
            _ => None,
        };
        if opts
            .as_slice()
            .first()
            .is_some_and(|&o| branch(o).is_some())
        {
            let most = match d.kind {
                DecisionKind::PaymentPlan if opts.len() > PLANS_PREVIEWED => 1,
                _ => usize::MAX,
            };
            for (i, &o) in opts.iter().enumerate().take(most) {
                // A payment with outlets offers them after its plans: each plan is a branch,
                // and an outlet is a step towards one of them, which the plans already show.
                let Some(branch) = branch(o) else {
                    continue;
                };
                let shown = vellum_engine::view(&s, t, scratch);
                let at = priced(branch, shown, t);
                let mut copy = s.clone();
                apply_decided(&mut copy, t, scratch, &mut Replay, &d, choice(i));
                walk(before, copy, t, scratch, (payer, &at), out);
            }
            return;
        }
        apply_decided(&mut s, t, scratch, &mut Replay, &d, Choice(0));
    }
    let after = vellum_engine::view(&s, t, scratch);
    let mut taps = tapped(before, after, t);
    // Two players pay for one spell with assist, each by a payment of their own.
    if t.can(Capability::Assist) {
        let theirs: Vec<_> = (before.battlefield().iter())
            .filter(|&&slot| before.controller(slot) == payer)
            .map(|slot| ObjectId(slot.num()))
            .collect();
        taps.retain(|slot| theirs.contains(slot));
    }
    out.push(Payment { taps, ..at.clone() });
}

/// `at` with the total cost its X makes, announced at the X decision open in `s`
/// ([CR 601.2f](https://yawgatog.com/resources/magic-rules/#R6012f): "The total cost is the
/// mana cost or alternative cost (as determined in rule 601.2b), plus all additional costs and
/// cost increases, and minus all cost reductions").
fn priced<L: Layout>(at: Payment, s: &State<L>, t: &GameTable) -> Payment {
    match at.x {
        Some(x) if at.cost.is_none() => Payment {
            cost: L::Count::try_from_u64(x)
                .and_then(|x| cost_being_cast(s, t, x))
                .map(vellum_card_text::mana_text),
            ..at
        },
        _ => at,
    }
}

/// The permanents untapped in `before` and tapped in `after`, by slot, with those the payment
/// sacrificed for mana, as a Treasure
/// ([CR 111.10a](https://yawgatog.com/resources/magic-rules/#R11110a)): "{T}, Sacrifice this
/// token: Add one mana of any color.", or exiled for it, as Ether. A permanent sacrificed otherwise, as Strip Mine for its
/// own ability, paid no mana.
pub fn tapped<L: Layout>(before: &State<L>, after: &State<L>, t: &GameTable) -> Vec<ObjectId> {
    let untapped = |s: &State<L>, slot| {
        let o = s.object(slot);
        o.zone() == Zone::Battlefield && !o.is_tapped()
    };
    let consumed_for_mana = |slot: L::Slot| {
        let face = before.definition(slot).face(t);
        face.abilities
            .iter()
            .any(|a| a.kind() == AbilityKind::Mana && a.consumes_permanent())
    };
    before
        .battlefield()
        .iter()
        .filter(|&&slot| untapped(before, slot))
        .filter(|&&slot| {
            if after.is_current(before.object_ref(slot)) {
                !untapped(after, slot)
            } else {
                consumed_for_mana(slot)
            }
        })
        .map(|slot| ObjectId(slot.num()))
        .collect()
}
