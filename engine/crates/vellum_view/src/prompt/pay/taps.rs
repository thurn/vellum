//! A cost the engine takes one permanent at a time, worked out in the game: what each
//! permanent could pay toward it, which sets of picks pay without a wasted tap, and how the
//! default would pay what the picks leave.
//!
//! [CR 601.2h](https://yawgatog.com/resources/magic-rules/#R6012h): "The player pays the
//! total cost. First, they pay all costs that don't involve random elements or moving objects
//! from the library to a public zone, in any order." The engine asks a cost paid with
//! permanents as a run of picks: a mana ability to activate
//! ([CR 601.2g](https://yawgatog.com/resources/magic-rules/#R6012g): "the player then has a
//! chance to activate mana abilities"), a permanent to tap, an end where mana pays the rest,
//! and then the payment plan where plans differ. What a set of picks comes to is the
//! engine's to say, so each is played ahead on a copy of the game.

use std::collections::BTreeMap;
use vellum_engine::sorting;

use vellum_engine::card::{ManaColor, ManaCost, Part, Purpose, Supertypes, Types};
use vellum_engine::{
    Choice, Decision, GameTable, Layout, Opt, Replay, Scratch, SlotId as _, State, Step, apply,
    interchangeable, mana_contribution, next,
};
use vellum_messages::Msg;

use super::{Outlook, PaymentRole, Pick};
use crate::preview::tapped;
use crate::prompt::ahead::forced;
use crate::prompt::held::{self, Run, Want, options};
use crate::protocol::ObjectId;
use crate::protocol::mana_text;
use crate::script::Subject;

/// The index of colorless mana among the symbols of a cost.
const COLORLESS: usize = ManaColor::Colorless as usize;

/// A mana ability to activate: its permanent and the color of mana it makes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Activation {
    slot: ObjectId,
    color: ManaColor,
}

/// One way a permanent can pay toward the cost: by its mana, or by being tapped where the
/// cost takes a tap in place of mana
/// ([CR 701.67a](https://yawgatog.com/resources/magic-rules/#R70167a): "you may tap an
/// untapped artifact or creature you control rather than pay that mana") or counts what the
/// tapped permanent has
/// ([CR 702.122a](https://yawgatog.com/resources/magic-rules/#R702122a): "Tap any number of
/// other untapped creatures you control with total power N or greater").
#[derive(Clone, Debug)]
struct Contribution {
    mana: Option<Activation>,
    amount: u16,
    /// Paying this way uses the permanent up: it is sacrificed for its mana.
    consumed: bool,
}

/// A cost as its prompt opens.
#[derive(Clone, Debug)]
pub(super) struct Due {
    purpose: Purpose,
    /// How much the picks pay toward: the units of the cost that are not paid already.
    need: u16,
    /// The ways each permanent that could pay can, by slot.
    sources: BTreeMap<ObjectId, Vec<Contribution>>,
    /// Mana pays what the picks leave, by the engine's payment plan. Otherwise permanents
    /// alone pay.
    mana_pays: bool,
    /// The spell requires the player to pay the remaining cost with creatures.
    manual_convoke: bool,
    /// The player may tap more creatures than the power a crew, saddle or teamwork cost asks
    /// ([`vellum_engine::may_tap_more`]).
    surplus: bool,
}

/// Whether the engine offers the permanent in `offered` for the one in `wanted` too: of
/// interchangeable permanents it offers one (architecture §7.2).
fn alike<L: Layout>(s: &State<L>, offered: L::Slot, wanted: L::Slot) -> bool {
    offered == wanted || interchangeable(s, offered, wanted)
}

/// The candidate at `i` as a choice.
fn choice(i: usize) -> Choice {
    Choice::at(i)
}

/// Whether `cost` is of mana; otherwise the prompt counts it.
fn of_mana(cost: ManaCost) -> bool {
    cost != ManaCost::default()
}

/// How many units are left to pay at `d`, a pick of the payment in `s`: for a cost the
/// prompt counts, what its part still takes; for mana, each symbol of what is owed.
fn left<L: Layout>(s: &State<L>, d: &Decision<L>) -> u16 {
    if !of_mana(d.prompt.cost) {
        return d.prompt.most;
    }
    let rest = owed(s, d);
    u16::try_from(rest.total(0)).unwrap_or(u16::MAX)
}

/// The mana cost `d`, a pick of the payment in `s`, still asks for, less the mana floating
/// that pays any of it: floating mana of any kind pays generic mana, and which colored
/// symbols it pays is the engine's to say.
fn owed<L: Layout>(s: &State<L>, d: &Decision<L>) -> ManaCost {
    let mut rest = d.prompt.cost;
    if rest.symbols.iter().all(|&n| n == 0) && !rest.has_colored_symbols() {
        let pool: u16 = (s.player(d.player).mana().amounts().into_iter())
            .map(|n| u16::try_from(vellum_engine::UnsignedNumber::to_u64(n)).unwrap_or(u16::MAX))
            .sum();
        rest.generic = u8::try_from(u16::from(rest.generic).saturating_sub(pool)).unwrap_or(0);
    }
    rest
}

impl Due {
    /// The cost `first`, the open decision in `before`, begins to pay.
    pub(super) fn of<L: Layout>(before: &State<L>, t: &GameTable, first: &Decision<L>) -> Due {
        let offered = options(first);
        let manual_convoke = first.prompt.purpose == Purpose::Convoke
            && before.stack().last().is_some_and(|entry| {
                entry.spell().is_some() && t.def(entry.card()).face(entry.face()).cant_spend_mana()
            });
        let taps = offered.iter().any(|o| matches!(o, Opt::Object(_)));
        let cost = first.prompt.cost;
        let units = if manual_convoke {
            u16::try_from(cost.total(0)).unwrap_or(u16::MAX)
        } else {
            left(before, first)
        };
        // Convoke also pays colored symbols (CR 702.51a). The engine checks which
        // creatures can pay them as we play each proposed selection ahead.
        let colored = u16::try_from(cost.symbol_count()).unwrap_or(u16::MAX);
        let need = if taps && of_mana(cost) && first.prompt.purpose != Purpose::Convoke {
            units.saturating_sub(colored)
        } else {
            units
        };
        let surplus =
            super::pays_power(first.prompt.purpose) && vellum_engine::may_tap_more(before, t);
        let mut sources = BTreeMap::new();
        for &slot in before.battlefield() {
            let mut roles = Vec::new();
            let color = offered.iter().find_map(|o| match *o {
                Opt::Mana { slot: s, color } if alike(before, s, slot) => Some(color),
                _ => None,
            });
            if let Some(color) = color
                && let Some((amount, consumed)) = mana_contribution(before, t, first.player, slot)
            {
                roles.push(Contribution {
                    mana: Some(Activation {
                        slot: ObjectId(slot.num()),
                        color,
                    }),
                    amount: amount.into(),
                    consumed,
                });
            }
            let tapped = (offered.iter())
                .position(|o| matches!(*o, Opt::Object(s) if alike(before, s, slot)));
            if let Some(i) = tapped {
                let amount = if of_mana(cost) {
                    1
                } else {
                    counted(before, t, first, i, units)
                };
                // A creature with no power can still be tapped past what the cost asks.
                if amount > 0 || surplus {
                    roles.push(Contribution {
                        mana: None,
                        amount,
                        consumed: false,
                    });
                }
            }
            if !roles.is_empty() {
                sources.insert(ObjectId(slot.num()), roles);
            }
        }
        // The first pick need not offer to stop. Once enough permanents have tapped,
        // mana can pay the rest unless the spell forbids spending it.
        let mana_pays = (of_mana(cost) && !manual_convoke)
            || (offered.iter()).any(|o| matches!(o, Opt::Done | Opt::Mana { .. } | Opt::Pool(_)));
        Due {
            purpose: first.prompt.purpose,
            need,
            sources,
            manual_convoke,
            mana_pays,
            surplus,
        }
    }

    /// The mana ability to offer when the permanent can also tap in place of mana.
    pub(super) fn mana_alternative(&self, slot: ObjectId) -> Option<Msg> {
        if !matches!(self.purpose, Purpose::Improvise | Purpose::Waterbend) {
            return None;
        }
        let roles = self.sources.get(&slot)?;
        roles.iter().find(|role| role.mana.is_none())?;
        let role = roles.iter().find(|role| role.mana.is_some())?;
        let mut mana = ManaCost::NONE;
        mana.symbols[role.mana?.color.index()] = u8::try_from(role.amount).ok()?;
        Some(super::super::wording::mana_label(
            &mana_text(mana),
            role.consumed,
        ))
    }

    /// Whether the spell can only be paid by picking creatures.
    pub(super) fn manual_convoke(&self) -> bool {
        self.manual_convoke
    }

    /// Whether any permanent could pay toward the cost.
    pub(super) fn is_payable(&self) -> bool {
        !self.sources.is_empty() || self.mana_pays
    }
}

/// The pick the session makes itself at `d`, a pick of a convoke cost in `s` for a spell no
/// mana may be spent to cast, such as Hogaak, Arisen Necropolis: when the creatures that can
/// convoke pay exactly what is left, each one is tapped, so asking would offer no choice. The
/// cast preview marks those creatures, and the cast taps them. Where more creatures could pay
/// than the cost takes, or a creature pays one of two symbols, the player picks.
pub fn forced_convoke<L: Layout>(s: &State<L>, t: &GameTable, d: &Decision<L>) -> Option<Choice> {
    if d.prompt.purpose != Purpose::Convoke
        || !options(d).iter().all(|o| matches!(o, Opt::Object(_)))
    {
        return None;
    }
    let due = Due::of(s, t, d);
    let tapped = |roles: &Vec<Contribution>| {
        roles.len() == 1 && roles[0].mana.is_none() && roles[0].amount == 1
    };
    let forced = due.manual_convoke
        && due.sources.values().all(tapped)
        && due.sources.len() == usize::from(due.need);
    (forced && !d.is_empty()).then_some(Choice(0))
}

/// How much of the `units` a counted cost still takes the pick at `i` of `first`, the open
/// decision in `before`, pays: what the engine's next pick says is left, taken away.
fn counted<L: Layout>(
    before: &State<L>,
    t: &GameTable,
    first: &Decision<L>,
    i: usize,
    units: u16,
) -> u16 {
    let mut copy = forced(before);
    let mut scratch = Scratch::for_trial();
    apply(&mut copy, t, &mut scratch, &mut Replay, choice(i));
    match next(&mut copy, t, &mut scratch, &mut Replay) {
        Step::Decide(d) if d.prompt.purpose == first.prompt.purpose => {
            units.saturating_sub(left(&copy, &d))
        }
        _ => units,
    }
}

type Selection = (u8, u8, Vec<Contribution>);

/// Finds a way for each of `selected` to pay toward `need`. Each row keeps the best way to
/// reach a total with a given smallest contribution. A set can overpay with a source of
/// several units only when omitting even its smallest contribution would leave it short.
fn roles(
    selected: &[Pick],
    sources: &BTreeMap<ObjectId, Vec<Contribution>>,
    need: u16,
) -> Option<Vec<Contribution>> {
    if selected.len() > usize::from(need) {
        return None;
    }
    let mut ways = BTreeMap::from([((0, u16::MAX), (0, 0, Vec::new()))]);
    for (i, pick) in selected.iter().enumerate() {
        if selected[..i].iter().any(|other| other.slot == pick.slot) {
            return None;
        }
        let mut next: BTreeMap<_, Selection> = BTreeMap::new();
        for (&(total, least), (consumed, tapped, plan)) in &ways {
            for role in sources.get(&pick.slot)? {
                let kind = if role.mana.is_some() {
                    PaymentRole::Mana
                } else {
                    PaymentRole::Tap
                };
                if pick.role.is_some_and(|chosen| chosen != kind) {
                    continue;
                }
                let total = total + role.amount;
                let least = least.min(role.amount);
                if total - least >= need {
                    continue;
                }
                let score = (
                    consumed + u8::from(role.consumed),
                    tapped + u8::from(role.mana.is_none()),
                );
                let entry = next.entry((total, least)).or_insert_with(|| {
                    let mut plan = plan.clone();
                    plan.push(role.clone());
                    (score.0, score.1, plan)
                });
                if score < (entry.0, entry.1) {
                    entry.0 = score.0;
                    entry.1 = score.1;
                    entry.2.clone_from(plan);
                    entry.2.push(role.clone());
                }
            }
        }
        ways = next;
    }
    ways.into_iter()
        .min_by_key(|&((total, _), (consumed, tapped, _))| {
            (need.saturating_sub(total), consumed, tapped, total)
        })
        .map(|(_, (_, _, roles))| roles)
}

/// The way each of `selected` pays toward `need` where permanents alone pay, each by being
/// tapped: none once the picks before the last pay it all, as the engine asks for no more, unless
/// the player may tap a `surplus`.
fn in_turn(
    selected: &[Pick],
    sources: &BTreeMap<ObjectId, Vec<Contribution>>,
    need: u16,
    surplus: bool,
) -> Option<Vec<Contribution>> {
    let mut total = 0;
    let mut roles = Vec::new();
    for (i, pick) in selected.iter().enumerate() {
        if (total >= need && !surplus) || selected[..i].iter().any(|other| other.slot == pick.slot)
        {
            return None;
        }
        let role = (sources.get(&pick.slot)?.iter()).find(|role| role.mana.is_none())?;
        total += role.amount;
        roles.push(role.clone());
    }
    Some(roles)
}

/// The permanents that tapped pay `remaining` where permanents alone pay, beyond those of
/// `picked`: the set that costs their controller least, creatures that could not attack this
/// turn before those that could, and as little attacking power and as few permanents as
/// cover it
/// ([CR 302.6](https://yawgatog.com/resources/magic-rules/#R3026): "A creature can't attack
/// unless it has been under its controller's control continuously since their most recent
/// turn began"; tapping one for another permanent's cost is not an ability of its own, so
/// nothing stops it).
fn cover<L: Layout>(
    before: &State<L>,
    due: &Due,
    picked: &[ObjectId],
    remaining: u16,
) -> Option<Vec<ObjectId>> {
    let forgone = |slot: ObjectId| {
        let Some(slot) = L::Slot::from_num(slot.0) else {
            return 0;
        };
        let attacks = before.derived(slot).types.contains(Types::CREATURE)
            && !before.object(slot).is_summoning_sick();
        if attacks {
            u16::try_from(vellum_engine::Number::to_i64(before.derived(slot).power).max(0))
                .unwrap_or(u16::MAX)
        } else {
            0
        }
    };
    // By the total reached, capped at what is left: what it costs, how many it taps, which.
    let mut best = BTreeMap::from([(0, ((0, 0), Vec::new()))]);
    for (&slot, roles) in &due.sources {
        let Some(role) = roles.iter().find(|role| role.mana.is_none()) else {
            continue;
        };
        if picked.contains(&slot) {
            continue;
        }
        for (total, ((price, count), set)) in best.clone() {
            if total >= remaining {
                continue;
            }
            let reached = remaining.min(total + role.amount);
            let cost = (price + forgone(slot), count + 1);
            if best.get(&reached).is_none_or(|(least, _)| cost < *least) {
                let mut set = set;
                set.push(slot);
                best.insert(reached, (cost, set));
            }
        }
    }
    best.remove(&remaining).map(|(_, set)| set)
}

/// What the picks of `picked` come to for the cost `due`, begun at `first`, the open
/// decision in `before`: none if they do not pay toward it without a wasted pick.
pub(super) fn outlook<L: Layout>(
    before: &State<L>,
    t: &GameTable,
    first: &Decision<L>,
    due: &Due,
    picked: &[Pick],
) -> Option<Outlook> {
    let ways = |picked: &[Pick]| {
        if due.mana_pays {
            roles(picked, &due.sources, due.need)
        } else {
            in_turn(picked, &due.sources, due.need, due.surplus)
        }
    };
    // The picks as the engine takes them, each permanent's mana before any is tapped
    // otherwise, if it takes them all: whatever pays the rest.
    let taken = |picked: &[Pick]| {
        let roles = ways(picked)?;
        let activations: Vec<_> = roles.iter().filter_map(|r| r.mana).collect();
        let taps: Vec<_> = (picked.iter().zip(&roles))
            .filter_map(|(pick, role)| role.mana.is_none().then_some(pick.slot))
            .collect();
        let line = line(before, t, first, &taps, &activations, None)?;
        Some((roles, activations, taps, line))
    };
    let (roles, activations, mut taps, selected) = taken(picked)?;
    let slots: Vec<_> = picked.iter().map(|pick| pick.slot).collect();
    let mut eligible = Vec::new();
    let mut extra = picked.to_vec();
    for &slot in due.sources.keys().filter(|slot| !slots.contains(slot)) {
        extra.push(Pick { slot, role: None });
        if taken(&extra).is_some() {
            eligible.push(slot);
        }
        extra.pop();
    }
    if due.manual_convoke {
        let paid = selected.convoke_left.is_none();
        return Some(Outlook {
            eligible,
            suggested: Vec::new(),
            left: mana_text(selected.convoke_left.unwrap_or_default()),
            paid,
            run: paid.then(|| selected.run(due.purpose)),
        });
    }
    let remaining = (roles.iter()).fold(due.need, |left, role| left.saturating_sub(role.amount));
    let line = if due.mana_pays {
        automatic(before, t, first, &taps, &activations, remaining)
    } else {
        // Permanents alone may not reach `remaining`, as when every creature that can
        // convoke is picked and lands pay the rest
        // ([CR 702.51a](https://yawgatog.com/resources/magic-rules/#R70251a): "For each
        // generic mana in this spell's total cost, you may tap an untapped creature you
        // control rather than pay that mana."). "May" leaves the rest of the cost to mana,
        // so the line is played with no more taps and the engine's mana plan pays the rest.
        let more = cover(before, due, &slots, remaining).unwrap_or_default();
        taps.extend(more);
        line(before, t, first, &taps, &activations, Some(0))
    };
    let left = selected
        .convoke_left
        .map_or_else(|| unpaid(before, first, &roles, remaining), mana_text);
    let Some(line) = line else {
        return Some(Outlook {
            eligible,
            suggested: Vec::new(),
            left,
            paid: false,
            run: None,
        });
    };
    let run = line.run(due.purpose);
    Some(Outlook {
        eligible,
        // Of interchangeable permanents the engine taps the one it offers: the one picked
        // shows as paying, and the one tapped for it is not the default's.
        suggested: (line.tapped.iter().copied())
            .filter(|slot| !slots.contains(slot) && !line.stood.contains(slot))
            .collect(),
        paid: line.tapped.len() == picked.len(),
        left,
        run: Some(run),
    })
}

/// Takes one mana of `kind`, or of none a cost names, off a cost with monocolored hybrid
/// symbols such as {2/W}: a symbol of its color, else generic mana, else half of a symbol's {2}.
fn pay_monocolored(rest: &mut ManaCost, kind: Option<usize>) {
    let symbols = rest.hybrid.monocolored();
    let (left, generic) = match kind.and_then(|kind| symbols.paying_color(kind)) {
        Some(paid) => paid,
        None if rest.generic > 0 => {
            rest.generic -= 1;
            return;
        }
        None => symbols.paying_generic(1),
    };
    rest.hybrid = rest.hybrid.with_monocolored(left);
    rest.generic += generic;
}

/// Takes one colorless mana off a cost whose colored symbols it may pay, as "you may spend
/// colorless mana as though it were mana of any color" lets it, or as the colorless half of a
/// symbol such as {C/W} is paid: the first such symbol, else generic mana.
fn pay_colored(rest: &mut ManaCost) {
    let paid = (0..COLORLESS).find_map(|color| rest.paying_half_with_colorless(color));
    if let Some(paid) = paid {
        *rest = paid;
    } else if let Some((pair, _)) = rest.hybrid.pairs().next() {
        rest.hybrid = rest.hybrid.without_one(pair);
    } else if let Some(color) =
        (0..COLORLESS).find(|&color| rest.hybrid.monocolored().count(color) > 0)
    {
        pay_monocolored(rest, Some(color));
    } else {
        rest.generic = rest.generic.saturating_sub(1);
    }
}

/// What `roles`, the ways the permanents picked pay, leave of the cost begun at `first` in
/// `before`, as the screen writes it: for a cost the prompt counts, the `remaining` of it;
/// for mana, the cost less each unit paid, a unit of mana paying a symbol of its own kind
/// before generic mana, one of a snow permanent an {S}, and a permanent tapped in place of mana
/// paying generic mana.
fn unpaid<L: Layout>(
    before: &State<L>,
    first: &Decision<L>,
    roles: &[Contribution],
    remaining: u16,
) -> String {
    if !of_mana(first.prompt.cost) {
        return remaining.to_string();
    }
    let mut rest = owed(before, first);
    let mut in_turn: Vec<_> = roles.iter().collect();
    if rest.colorless_pays_colored() {
        // Colorless mana that may pay a colored symbol pays one that the other mana does not.
        sorting::by_key(&mut in_turn, |role| {
            (role.mana).is_some_and(|activation| activation.color == ManaColor::Colorless)
        });
    }
    for role in in_turn {
        let kind = role.mana.map(|activation| activation.color.index());
        let snow = rest.snow() > 0
            && (role.mana).is_some_and(|activation| makes_snow(before, activation.slot));
        for _ in 0..role.amount {
            let hybrid = kind.and_then(|kind| {
                (rest.hybrid.pairs())
                    .map(|(pair, _)| pair)
                    .find(|&pair| pair & (1 << kind) != 0)
            });
            match (kind, hybrid) {
                _ if snow && rest.snow() > 0 => rest = rest.with_snow(rest.snow() - 1),
                (Some(kind), _) if rest.symbols[kind] > 0 => rest.symbols[kind] -= 1,
                (Some(COLORLESS), _) if rest.colorless_pays_colored() => pay_colored(&mut rest),
                // Colored mana spent as though it were colorless mana.
                (Some(kind), _)
                    if rest.symbols[COLORLESS] > 0
                        && (rest.hybrid.only_color()).is_some_and(|c| usize::from(c) != kind) =>
                {
                    rest.symbols[COLORLESS] -= 1;
                }
                (_, Some(pair)) => rest.hybrid = rest.hybrid.without_one(pair),
                _ if rest.hybrid.has_monocolored() => pay_monocolored(&mut rest, kind),
                _ => rest.generic = rest.generic.saturating_sub(1),
            }
        }
    }
    mana_text(rest)
}

/// Whether the permanent `id` of `s` is snow, so that its mana pays {S} (see CR 107.4h).
pub(super) fn makes_snow<L: Layout>(s: &State<L>, id: ObjectId) -> bool {
    (s.battlefield().iter())
        .filter(|slot| slot.num() == id.0)
        .any(|&slot| s.derived(slot).supertypes.intersects(Supertypes::SNOW))
}

/// A whole payment played ahead: the picks that make it, and what it taps.
struct Line {
    /// The picks of the cost's own prompt, in the engine's order.
    steps: Vec<held::Step>,
    /// The payment plan chosen where the engine asks for one after them.
    plan: Option<u16>,
    activations: Vec<Activation>,
    /// The permanents tapped by a pick of theirs.
    tappers: Vec<ObjectId>,
    /// Those of them the engine took in place of a permanent picked.
    stood: Vec<ObjectId>,
    /// Everything the payment taps or sacrifices for mana.
    tapped: Vec<ObjectId>,
    /// What the engine still asks for after the selected creatures convoke, including
    /// a balance only mana can pay.
    convoke_left: Option<ManaCost>,
}

impl Line {
    /// Notes the pick of `option`, made for the permanent in `picked` if for one picked.
    fn take<L: Layout>(&mut self, option: Opt<L>, picked: Option<ObjectId>) {
        let pick = |want: Want| held::Step::One(Part::Pick, want);
        match option {
            Opt::Mana { slot, color } => {
                let slot = ObjectId(slot.num());
                self.activations.push(Activation { slot, color });
                self.steps.push(pick(Want::Mana { slot, color }));
            }
            Opt::Pool(color) => self.steps.push(pick(Want::Pool(color))),
            Opt::PayLifeForMana { life, color } => {
                self.steps.push(pick(Want::PayLife { life, color }));
            }
            Opt::Object(slot) => {
                self.tappers.push(ObjectId(slot.num()));
                let on = Subject::Object {
                    slot: ObjectId(slot.num()),
                };
                self.steps.push(held::Step::Among(Part::Pick, vec![on]));
            }
            Opt::Done => self.steps.push(pick(Want::Done)),
            Opt::Plan(plan) => self.plan = u16::try_from(Into::<usize>::into(plan)).ok(),
            _ => {}
        }
        // The permanent the engine takes in place of the one picked.
        if let (Opt::Mana { slot, .. } | Opt::Object(slot), Some(picked)) = (option, picked)
            && ObjectId(slot.num()) != picked
        {
            self.stood.push(ObjectId(slot.num()));
        }
    }

    /// The run of picks that makes the payment, for a prompt of `purpose`: its own picks,
    /// then the payment plan where the engine asks for one.
    fn run(&self, purpose: Purpose) -> Run {
        let plan = (self.plan).map(|plan| {
            Run::new(
                Purpose::Mana,
                [held::Step::One(Part::Plan, Want::Plan(plan))],
            )
        });
        Run::new(purpose, self.steps.iter().cloned()).over(plan)
    }
}

/// The default's payment of what `taps` and `activations` leave of the cost begun at
/// `first`, `remaining` units of it: mana pays the rest. It taps no artifact or creature the
/// player did not pick, but as a permanent tapped in place of mana where its own mana would
/// use it up.
fn automatic<L: Layout>(
    before: &State<L>,
    t: &GameTable,
    first: &Decision<L>,
    taps: &[ObjectId],
    activations: &[Activation],
    remaining: u16,
) -> Option<Line> {
    let explicit = |slot| {
        before
            .derived(slot)
            .types
            .intersects(Types::ARTIFACT.union(Types::CREATURE))
    };
    let safe = |line: &Line| {
        before.battlefield().iter().copied().all(|slot| {
            let n = ObjectId(slot.num());
            !line.tapped.contains(&n)
                || line.tappers.contains(&n)
                || line.activations.iter().any(|m| m.slot == n)
                || before.controller(slot) != first.player
                || !explicit(slot)
        })
    };
    let plan = line(before, t, first, taps, activations, Some(remaining))?;
    if safe(&plan) {
        return Some(plan);
    }

    // The usual mana plan can prefer a mana rock. Keep what the permanents tapped in place of
    // mana pay, and try funding the rest with ordinary sources that require no manual pick.
    let mut funded = activations.to_vec();
    let spared = u16::try_from(plan.tappers.len() - taps.len()).ok()?;
    let mut left = remaining.saturating_sub(spared);
    for option in options(first) {
        let Opt::Mana { slot, color } = option else {
            continue;
        };
        if explicit(slot) || funded.iter().any(|m| m.slot == ObjectId(slot.num())) {
            continue;
        }
        let Some((amount, false)) = mana_contribution(before, t, first.player, slot) else {
            continue;
        };
        if left == 0 {
            break;
        }
        left = left.saturating_sub(u16::from(amount));
        funded.push(Activation {
            slot: ObjectId(slot.num()),
            color,
        });
        let plan = line(before, t, first, taps, &funded, Some(remaining))?;
        if safe(&plan) {
            return Some(plan);
        }
    }
    None
}

/// Plays the payment begun at `first`, the open decision in `before`, on a copy: floating
/// mana first, then each of `activations`, then each of `taps` (or a permanent the engine
/// offers in its place), and then, given `spare`, the default for what is left: up to
/// `spare` permanents tapped in place of the mana they would be sacrificed for, the end,
/// where mana pays the rest, and the first payment plan. None if a pick cannot be made, or
/// permanents the default will not choose must still be tapped.
fn line<L: Layout>(
    before: &State<L>,
    t: &GameTable,
    first: &Decision<L>,
    taps: &[ObjectId],
    activations: &[Activation],
    mut spare: Option<u16>,
) -> Option<Line> {
    let purpose = first.prompt.purpose;
    let mut copy = forced(before);
    // The last creature may leave only one mana plan. Ask for that plan on the
    // preview copy so its prompt reports the exact symbols left before lands tap.
    let preview_convoke = purpose == Purpose::Convoke && spare.is_none();
    if preview_convoke && !taps.is_empty() {
        let mut profile = copy.profile();
        profile.asks_payment.insert(copy.decider(first.player));
        copy.set_profile(profile);
    }
    let mut scratch = Scratch::for_trial();
    let mut decision = first.clone();
    let mut line = Line {
        steps: Vec::new(),
        plan: None,
        activations: Vec::new(),
        tappers: Vec::new(),
        stood: Vec::new(),
        tapped: Vec::new(),
        convoke_left: None,
    };
    let mut made = 0;
    loop {
        let offered = options(&decision);
        let find = |wanted: &dyn Fn(Opt<L>) -> bool| offered.iter().position(|&o| wanted(o));
        let paying = decision.prompt.purpose == purpose && decision.prompt.part == Part::Pick;
        // The candidate taken, and the permanent picked that it is taken for, if one.
        let (index, picked) = if !paying {
            // The plan that follows a cost paid by tapping is the default's.
            if decision.prompt.purpose != Purpose::Mana || decision.prompt.part != Part::Plan {
                break;
            }
            if preview_convoke {
                line.convoke_left = Some(decision.prompt.cost);
                break;
            }
            (0, None)
        } else if let Some(i) = find(&|o| matches!(o, Opt::Pool(_))) {
            // Mana floating pays before anything is tapped for more.
            (i, None)
        } else if let Some(activation) = activations.get(line.activations.len()) {
            let wanted = L::Slot::from_num(activation.slot.0)?;
            let made = |o| {
                matches!(o, Opt::Mana { slot, color }
                    if activation.color == color && alike(before, slot, wanted))
            };
            (find(&made)?, Some(activation.slot))
        } else if let Some(&picked) = taps.get(made) {
            let wanted = L::Slot::from_num(picked.0)?;
            made += 1;
            let tapped = |o| matches!(o, Opt::Object(slot) if alike(before, slot, wanted));
            (find(&tapped)?, Some(picked))
        } else {
            // The picks are made: the rest is the default's, where it is wanted.
            let Some(spare) = &mut spare else {
                if purpose == Purpose::Convoke {
                    line.convoke_left = Some(decision.prompt.cost);
                }
                break;
            };
            let spared = |o: Opt<L>| {
                matches!(o, Opt::Object(slot) if *spare > 0
                    && mana_contribution(&copy, t, decision.player, slot)
                        .is_some_and(|(_, consumed)| consumed))
            };
            let index = if let Some(i) = find(&spared) {
                // Tapped in place of mana, the permanent stays on the battlefield.
                *spare -= 1;
                i
            } else if let Some(i) = find(&|o| o == Opt::Done) {
                i
            } else if (offered.iter()).all(|o| {
                matches!(
                    o,
                    Opt::Mana { .. } | Opt::Pool(_) | Opt::PayLifeForMana { .. }
                )
            }) {
                // Each unit paid by hand: every source offered leaves the rest payable. Life is paid
                // for mana only where nothing else can pay.
                find(&|o| !matches!(o, Opt::PayLifeForMana { .. })).unwrap_or(0)
            } else {
                return None;
            };
            (index, None)
        };
        line.take(*offered.get(index)?, picked);
        apply(&mut copy, t, &mut scratch, &mut Replay, choice(index));
        match next(&mut copy, t, &mut scratch, &mut Replay) {
            Step::Decide(next) => decision = next,
            Step::Over(_) => break,
        }
    }
    if taps.len() != made || activations.len() > line.activations.len() {
        return None;
    }
    line.tapped = tapped(before, &copy, t);
    Some(line)
}
