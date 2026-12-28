//! Paying life for the Phyrexian symbols of a granted replicate cost, which is the spell's mana
//! cost: with "Each instant and sorcery spell you cast has replicate. The replicate cost is equal
//! to its mana cost.", each payment for a spell that costs {R/P} is {R} or 2 life.
//!
//! Implements: none. Asks for a granted replicate what [`crate::casting::phyrexian`] asks for a
//! spell's own cost (see CR 107.4f).
//!
//! Once every granted replicate has its number of payments, one question
//! ([`CastStep::GrantedReplicateLife`]) asks how many of the symbols they add are paid with life.
//! The spell remembers the answer ([`State::granted_replicate_life`]), which takes those symbols from
//! its total cost, and the life joins [`Casting::target_life`], so that every check of what the
//! caster can pay counts it and it is paid with the spell's other life ([`crate::casting::phyrexian`]).
//! The spell's own Phyrexian symbols are asked about before, in [`CastStep::Phyrexian`].

use vellum_card::{Hybrid, ManaColor, ManaCost, Prompt, Purpose};
use vellum_kernel::{Number as _, UnsignedNumber as _};

use crate::casting::steps::top;
use crate::casting::{color_for_life, extra_payments, pay_more_for_counters};
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::layout::{Layout, Queue};
use crate::state::{CastStep, Casting, State};
use crate::table::GameTable;

/// How many Phyrexian symbols each payment of a granted replicate adds to the cost of the spell
/// being cast: 0 where a rule lets its caster pay life for every symbol of their color, which asks
/// about them all at once ([`color_for_life`]).
#[allow(
    clippy::disallowed_methods,
    reason = "reads the mana cost of the face being cast"
)]
pub(super) fn symbols_each<L: Layout>(s: &State<L>, t: &GameTable, c: &Casting<L>) -> u8 {
    let entry = top(s);
    let cost = t.def(entry.card()).face(entry.face()).cost;
    let ruled = color_for_life::color_to_cast(s, t, c.player);
    if ruled.is_some_and(|ruled| cost.phyrexian_color() == Some(ruled.index())) {
        0
    } else {
        cost.phyrexian()
    }
}

/// How many Phyrexian symbols the granted replicate payments of the spell being cast add in all.
fn symbols<L: Layout>(s: &State<L>, t: &GameTable, c: &Casting<L>) -> u64 {
    let Some(spell) = top(s).spell() else {
        return 0;
    };
    let times = s.granted_replicate_total(spell.slot);
    times.saturating_mul(symbols_each(s, t, c).into())
}

/// Once the last number of payments is chosen and `c` is at the step after it, asks how many of
/// their Phyrexian symbols are paid with life, or settles that without asking where only one
/// answer can be paid.
pub(super) fn settle<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    c: &mut Casting<L>,
) -> Result<(), Full> {
    if symbols(s, t, c) == 0 {
        return Ok(());
    }
    if let &[Opt::Number(only)] = options(s, t, c)?.as_slice() {
        return pay(s, c, only.to_u8_saturating());
    }
    c.step = CastStep::GrantedReplicateLife;
    Ok(())
}

/// The numbers of symbols that can be paid with life so that the rest of the cost can be paid.
fn options<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
    let mut out: L::Queue<Opt<L>, OPTIONS> = Default::default();
    for n in extra_payments::life_choices(s, t, c, symbols(s, t, c))? {
        out.push(Opt::Number(L::Count::from(n)))?;
    }
    if out.is_empty() {
        // The payments were offered as payable, so some answer pays, and paying with mana alone
        // asks nothing of the player's life.
        out.push(Opt::Number(L::Count::ZERO))?;
    }
    Ok(out)
}

/// The question of [`CastStep::GrantedReplicateLife`]. Its cost is what the payments add. A cost
/// marks at most three symbols as Phyrexian, so that of more payments names their color instead,
/// as [`color_for_life::prompt`] does.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the mana cost of the face being cast"
)]
pub(in crate::casting) fn decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
) -> Result<Decision<L>, Full> {
    let entry = top(s);
    let face = t.def(entry.card()).face(entry.face());
    let times = entry
        .spell()
        .map_or(0, |spell| s.granted_replicate_total(spell.slot));
    let none = ManaCost::NONE.map_generic(u64::from);
    let mut cost =
        super::add_mana_cost::<u8>(face, entry.x.to_u64(), none, times, 0)?.prompt_cost();
    let symbols = u16::try_from(symbols(s, t, c)).unwrap_or(u16::MAX);
    let marked = (cost.hybrid)
        .with_phyrexian(u8::try_from(symbols).unwrap_or(u8::MAX))
        .naming_phyrexian_color(face.cost.hybrid.named_phyrexian_color());
    let prompt = if u16::from(marked.phyrexian()) == symbols {
        cost.hybrid = marked;
        Prompt::new(Purpose::PhyrexianCost).cost(cost)
    } else {
        color_for_life::prompt(color(&face.cost), cost)
    };
    Ok(Decision::options(
        c.player,
        DecisionKind::Mode,
        options(s, t, c)?,
        prompt.most(symbols),
    ))
}

/// The color that names the Phyrexian symbols of `cost`: either one of a hybrid Phyrexian symbol.
fn color(cost: &ManaCost) -> ManaColor {
    let of_pair = |pair: u8| Hybrid::PAIRS[usize::from(pair)].trailing_zeros() as usize;
    let index = (cost.phyrexian_color()).or_else(|| cost.hybrid.phyrexian_pair().map(of_pair));
    ManaColor::ALL[index.expect("a cost with Phyrexian symbols")]
}

/// Records the answer `n` to [`CastStep::GrantedReplicateLife`] and goes on to the next step.
#[cold]
#[inline(never)]
pub(in crate::casting) fn answer<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    c: &mut Casting<L>,
    n: u8,
) -> Result<(), Full> {
    pay(s, c, n)?;
    c.step = pay_more_for_counters::after_granted_replicate(s, t, top(s));
    Ok(())
}

/// Has the spell being cast owe 2 life for each of `n` symbols, which leave its total cost.
fn pay<L: Layout>(s: &mut State<L>, c: &mut Casting<L>, n: u8) -> Result<(), Full> {
    if n > 0
        && let Some(spell) = top(s).spell()
    {
        *c = extra_payments::paying_life(c, n)?;
        s.set_granted_replicate_life(spell.slot, n)?;
    }
    Ok(())
}
