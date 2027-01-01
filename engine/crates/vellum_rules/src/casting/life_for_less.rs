//! Paying life for a spell to cost fewer symbols of a color, as "As an additional cost to cast blue
//! permanent spells, you may pay 2 life. Those spells cost {U} less to cast if you paid life this
//! way." lets a permanent's controller do ([`Governed::LifeForLess`]).
//!
//! Implements: none. Offers an additional cost (see CR 118.8) and its reduction (see CR 601.2f).
//!
//! Each permanent that says it offers the payment once for each spell, for one symbol of its color.
//! So a caster chooses, for each such color, how many times to pay, at
//! [`CastStep::LifeForLess`]: once every other choice that changes the total cost is made, and
//! before any of it is paid. The spell keeps the answers ([`CostChange::LifeForLess`]) and
//! [`Casting::target_life`] their life. Only a number of times that the cost can then be paid with
//! is offered. A payment may be made where no symbol of the color is left for it to take: it is an
//! additional cost, which the caster announces whatever it goes on to reduce (CR 601.2b: "If the
//! spell has alternative or additional costs that will be paid as it's being cast ... the player
//! announces their intentions to pay any or all of those costs").
//!
//! A color whose symbols a rule in force lets life pay for one by one
//! ([`super::color_for_life`]) isn't asked about here: that payment takes the same life for the
//! same symbols. A game none of whose cards says this reads one empty set.

use vellum_card::{Governed, ManaColor};
use vellum_kernel::layout::PaymentCost;
use vellum_kernel::{Number as _, UnsignedNumber as _};

use crate::card::{Castings, Face, ManaCost};
use crate::continuous::rule_change::{self, Less};
use crate::continuous::spell_cost::least_spell_cost;
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::game::life;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::state::{
    CastStep, Casting, Continuous, CostChange, Duration, ObjectRef, Pending, RuleKind, StackEntry,
    StackItem, State,
};
use crate::table::GameTable;

use super::color_for_life::{self, pays_none, prompt};
use super::costs::{Payability, as_mana_pays, total_cost};
use super::owed;
use super::steps::top;

/// The life each payment takes.
const LIFE: u64 = 2;

/// Whether some card of the game has such a rule.
#[inline]
pub(super) fn possible(t: &GameTable) -> bool {
    !t.rules_of(RuleKind::LifeForLess).is_empty()
}

/// How many times the caster of a spell may pay, for each color by [`ManaColor::index`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Offers([u8; 5]);

impl Offers {
    pub(super) fn is_empty(self) -> bool {
        self == Offers::default()
    }

    /// Those for the colors after `color`.
    fn after(mut self, color: ManaColor) -> Offers {
        self.0[..=color.index()].fill(0);
        self
    }

    /// Whether `pays` holds of what is left of `cost` after some number of payments of each color
    /// offered, none first, given how many there are in all. `take` says what is left after a
    /// number of payments of one color.
    pub(super) fn any<C: Copy>(
        self,
        cost: C,
        take: &dyn Fn(C, ManaColor, u8) -> C,
        pays: &mut dyn FnMut(C, u8) -> Result<bool, Full>,
    ) -> Result<bool, Full> {
        self.any_from(0, cost, 0, take, pays)
    }

    fn any_from<C: Copy>(
        self,
        from: usize,
        cost: C,
        paid: u8,
        take: &dyn Fn(C, ManaColor, u8) -> C,
        pays: &mut dyn FnMut(C, u8) -> Result<bool, Full>,
    ) -> Result<bool, Full> {
        let Some(at) = (from..self.0.len()).find(|&at| self.0[at] > 0) else {
            return pays(cost, paid);
        };
        let color = ManaColor::ALL[at];
        for n in 0..=self.0[at] {
            let left = if n == 0 { cost } else { take(cost, color, n) };
            if self.any_from(at + 1, left, paid.saturating_add(n), take, pays)? {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

/// What some payments leave of a spell's cost before the rule changes, and what is still to be taken
/// off once those have added their own symbols: "Blue spells you cast cost {U} more to cast." adds one
/// to a spell cast without paying its mana cost, and a payment may take that one too.
#[derive(Clone, Copy)]
pub(super) struct Left {
    pub(super) base: ManaCost<u64>,
    after: ManaCost,
    /// How many symbols the rule changes add, by [`ManaColor::index`].
    added: [u64; 6],
}

impl Left {
    /// `less` and what is still to be taken off, or `None` where nothing is.
    pub(super) fn less(self, less: Less) -> Option<Less> {
        (!self.after.is_zero()).then(|| less.and_symbols(self.after))
    }

    /// This once `n` symbols of `color` are paid for. The symbols that only that color pays for go
    /// first, the added ones among them, and hybrid and Phyrexian ones last, as
    /// [`ManaCost::less_symbols_of`] takes them from a total cost.
    fn paying(mut self, color: ManaColor, n: u8) -> Left {
        let at = color.index();
        let phyrexian = if self.base.phyrexian_color() == Some(at) {
            self.base.phyrexian()
        } else {
            0
        };
        let plain = self.base.symbols[at].saturating_sub(phyrexian);
        let added = u8::try_from(self.added[at]).unwrap_or(u8::MAX);
        let after = n.saturating_sub(plain).min(added);
        self.base = self.base.less_symbols_of(color, n - after);
        self.after.symbols[at] = after;
        self
    }
}

impl Offers {
    /// [`Offers::any`] of the cost `base` that a cast of `face` has before the rule changes and
    /// before `less` is taken off. The payments take only symbols that are in the total cost: those
    /// a colored increase adds, and none that a reduction takes away.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn any_before_changes<L: Layout>(
        self,
        s: &State<L>,
        t: &GameTable,
        player: Seat,
        slot: L::Slot,
        (face, costs, x): (&Face, Castings, u64),
        base: ManaCost<u64>,
        less: &Less,
        pays: &mut dyn FnMut(Left, u8) -> Result<bool, Full>,
    ) -> Result<bool, Full> {
        let total = if self.is_empty() {
            base
        } else {
            rule_change::reduced_spell_cost(s, t, player, slot, face, costs, x, base, less)?
        };
        let more = |color| (total.symbols_of(color)).saturating_sub(base.symbols_of(color));
        let left = Left {
            base,
            after: ManaCost::NONE,
            added: ManaColor::ALL.map(more),
        };
        // A payment past the symbols in the total cost takes nothing. Taking it from `base` would
        // let a reduction that `less` still holds spill onto the generic mana instead.
        let take = |left: Left, color, n: u8| {
            let symbols = u8::try_from(total.symbols_of(color)).unwrap_or(u8::MAX);
            left.paying(color, n.min(symbols))
        };
        self.any(left, &take, pays)
    }
}

/// What `player` is offered as they cast a spell of `face`: a payment for each permanent they
/// control that says so of such spells, but none that no life can be paid for
/// ([`life::pays_to_cast`]).
#[inline]
pub(super) fn offers<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
) -> Offers {
    if possible(t) {
        in_force(s, t, player, slot, face)
    } else {
        Offers::default()
    }
}

#[cold]
#[inline(never)]
fn in_force<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
) -> Offers {
    let mut offers = Offers::default();
    if !life::pays_to_cast(s, t, player) {
        return offers;
    }
    let ruled = color_for_life::color_to_cast(s, t, player);
    for (maker, id, controller) in rule_change::makers(s, t, RuleKind::LifeForLess) {
        let rule = t.rule(id);
        let Governed::LifeForLess { spells, color } = rule.what else {
            unreachable!("a rule of kind LifeForLess");
        };
        if ruled != Some(color)
            && s.is_for(&rule.players, player, controller)
            && rule_change::accepts_cast(s, t, player, slot, spells, face, 0)
        {
            let makers = u8::try_from(s.multiplicity(maker)).unwrap_or(u8::MAX);
            let offered = &mut offers.0[color.index()];
            *offered = offered.saturating_add(makers);
        }
    }
    offers
}

/// [`offers`] for the spell `entry`: none for an ability.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face the spell is cast with"
)]
fn offers_of_entry<L: Layout>(s: &State<L>, t: &GameTable, entry: &StackEntry<L>) -> Offers {
    match entry.item {
        StackItem::Spell {
            object, card, face, ..
        } => offers(
            s,
            t,
            entry.controller(),
            object.slot,
            t.def(card).face(face),
        ),
        StackItem::Activated { .. } | StackItem::Triggered { .. } => Offers::default(),
    }
}

/// Whether the caster of `c`, a spell, has still to choose how often to pay. Its total cost keeps
/// every symbol until then, even where mana of any type may pay for them.
#[inline]
pub(super) fn undecided<L: Layout>(t: &GameTable, c: &Casting<L>) -> bool {
    possible(t) && !c.life_for_less_settled() && matches!(c.kind, crate::state::CastKind::Spell(_))
}

/// The least a spell can cost, whatever its mana cost: a minimum such as Trinisphere's "Each spell
/// that would cost less than three mana to cast costs three mana to cast." applies after the
/// reductions (see CR 601.2f).
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face the spell is cast with"
)]
fn least_total<L: Layout>(s: &State<L>, t: &GameTable, entry: &StackEntry<L>) -> Result<u64, Full> {
    let StackItem::Spell {
        object,
        card,
        face,
        costs,
        ..
    } = entry.item
    else {
        return Ok(0);
    };
    let face = t.def(card).face(face);
    let player = entry.controller();
    let x = entry.x.to_u64();
    least_spell_cost(s, t, player, object.slot, face, costs, x)
}

/// `cost`, a spell's total cost, with `times` fewer symbols of `color`, and as much generic mana as
/// keeps it at `least` mana.
fn less<L: Layout>(
    cost: PaymentCost<L>,
    color: ManaColor,
    times: u8,
    least: u64,
) -> PaymentCost<L> {
    let mut left = cost.less_symbols_of(color, times);
    let symbols = cost
        .symbols_of(color)
        .saturating_sub(left.symbols_of(color));
    let taken = u8::try_from(symbols).unwrap_or(times);
    let short = least.saturating_sub(left.total(0));
    if short > 0 {
        // No more than the symbols taken, so it fits wherever the cost did.
        left.generic += L::Mana::from(u8::try_from(short).unwrap_or(taken).min(taken));
    }
    left
}

/// `cost`, the total cost of the spell `object` as the rules find it, less the symbols its caster
/// has paid life for.
#[inline]
pub(super) fn left_of_spell<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    object: ObjectRef<L>,
    cost: PaymentCost<L>,
) -> Result<PaymentCost<L>, Full> {
    if possible(t) {
        less_paid_for(s, t, entry, object, cost)
    } else {
        Ok(cost)
    }
}

#[cold]
#[inline(never)]
fn less_paid_for<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    object: ObjectRef<L>,
    mut cost: PaymentCost<L>,
) -> Result<PaymentCost<L>, Full> {
    let mut paid = s.symbols_less_for_life(object).peekable();
    if paid.peek().is_none() {
        return Ok(cost);
    }
    let least = least_total(s, t, entry)?;
    for (color, times) in paid {
        cost = less::<L>(cost, color, times, least);
    }
    Ok(cost)
}

/// Whether `player` can pay `amount` life in all for the cost of a spell (see CR 119.4).
pub(super) fn has_life<L: Layout>(s: &State<L>, t: &GameTable, player: Seat, amount: u64) -> bool {
    L::Life::try_from_u64(amount)
        .is_some_and(|life| life::can_pay_total_to_cast(s, t, player, life))
}

/// `c` owing the life of `times` more payments, or `None` where its caster hasn't that much beside
/// the other life the cost takes (see CR 119.4).
fn owing<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    c: &Casting<L>,
    times: u8,
) -> Option<Casting<L>> {
    if times == 0 {
        return Some(*c);
    }
    let life = u8::try_from(LIFE * u64::from(times)).ok()?;
    let target_life = c.target_life.checked_add(life)?;
    let chosen = Casting { target_life, ..*c };
    has_life(s, t, c.player, owed::beside(s, t, entry, &chosen)).then_some(chosen)
}

/// Whether the caster of `c`, who has still to choose for the colors of `offers`, can pay `cost`,
/// the total cost by its symbols, after some choice, as `payability` judges it.
fn covers_after<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    entry: &StackEntry<L>,
    cost: PaymentCost<L>,
    payability: &Payability<L>,
    offers: Offers,
) -> Result<bool, Full> {
    let least = least_total(s, t, entry)?;
    let settled = c.settle_life_for_less();
    offers.any(
        cost,
        &|cost, color, n| less::<L>(cost, color, n, least),
        &mut |left, times| {
            let Some(chosen) = owing(s, t, entry, &settled, times) else {
                return Ok(false);
            };
            let mana = match entry.spell() {
                Some(spell) => as_mana_pays(s, t, spell, &chosen, left)?,
                None => left,
            };
            payability.covers_by(s, t, &chosen, entry, mana, Some(left))
        },
    )
}

/// Whether the caster of `c`, who has not chosen yet ([`undecided`]), can pay `cost` after some
/// choice.
#[cold]
#[inline(never)]
pub(super) fn covers<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    entry: &StackEntry<L>,
    cost: PaymentCost<L>,
    payability: &Payability<L>,
) -> Result<bool, Full> {
    let offers = offers_of_entry(s, t, entry);
    covers_after(s, t, c, entry, cost, payability, offers)
}

/// The numbers of times that the caster of `c` may pay for `color`, from none up, where the cost can
/// be paid after them and some choice for the colors after it.
fn numbers<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    color: ManaColor,
) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
    let entry = top(s);
    let cost = total_cost(s, t, entry, c)?;
    let least = least_total(s, t, entry)?;
    let offers = offers_of_entry(s, t, entry);
    let payability = Payability::of(s, t, entry);
    let mut out: L::Queue<Opt<L>, OPTIONS> = Default::default();
    for n in 0..=offers.0[color.index()] {
        let Some(chosen) = owing(s, t, entry, c, n) else {
            break;
        };
        let left = if n == 0 {
            cost
        } else {
            less::<L>(cost, color, n, least)
        };
        if covers_after(s, t, &chosen, entry, left, &payability, offers.after(color))? {
            out.push(Opt::Number(L::Count::from(n)))?;
        }
    }
    Ok(out)
}

/// Settles how often the caster of `c` pays, before any of the cost is paid, and returns whether
/// that is asked. A color that nothing can be paid for isn't asked about.
#[inline]
pub(super) fn asks<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    c: &mut Casting<L>,
) -> Result<bool, Full> {
    if undecided(t, c) {
        ask_from(s, t, c, 0)
    } else {
        Ok(false)
    }
}

/// [`asks`] for the colors whose [`ManaColor::index`] is `from` or more.
#[cold]
#[inline(never)]
fn ask_from<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    c: &mut Casting<L>,
    from: usize,
) -> Result<bool, Full> {
    let offers = offers_of_entry(s, t, top(s));
    for at in (from..offers.0.len()).filter(|&at| offers.0[at] > 0) {
        let color = ManaColor::ALL[at];
        if !pays_none::<L>(&numbers(s, t, c, color)?) {
            c.step = CastStep::LifeForLess { color };
            s.ask(Pending::Casting(*c));
            return Ok(true);
        }
    }
    *c = c.settle_life_for_less();
    Ok(false)
}

/// The question of [`CastStep::LifeForLess`], asked as the one about the symbols that life may pay
/// for is ([`color_for_life`]).
#[cold]
#[inline(never)]
pub(super) fn decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    color: ManaColor,
) -> Result<Decision<L>, Full> {
    let numbers = numbers(s, t, c, color)?;
    let cost = total_cost(s, t, top(s), c)?;
    let most = numbers.as_slice().last().map_or(0, |&n| {
        if let Opt::Number(n) = n {
            n.to_u8_saturating().into()
        } else {
            0
        }
    });
    let prompt = prompt(color, cost.prompt_cost()).most(most);
    Ok(Decision::options(
        c.player,
        DecisionKind::Mode,
        numbers,
        prompt,
    ))
}

/// Keeps the answer `times` to [`CastStep::LifeForLess`] about `color`, and returns whether another
/// color is asked about.
#[cold]
#[inline(never)]
pub(super) fn answer<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    c: &mut Casting<L>,
    color: ManaColor,
    times: u8,
) -> Result<bool, Full> {
    if times > 0 {
        let entry = top(s);
        let card = entry.card();
        let spell = (entry.spell().and_then(|spell| s.spell(spell))).expect("a spell being cast");
        let life = u8::try_from(LIFE * u64::from(times)).map_err(|_| Full::here())?;
        c.target_life = c.target_life.checked_add(life).ok_or(Full::here())?;
        let change = CostChange::LifeForLess { color, times };
        s.start_effect(card, Continuous::Cost(spell, change), Duration::Indefinite)?;
    }
    ask_from(s, t, c, color.index() + 1)
}
