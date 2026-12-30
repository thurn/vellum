//! Phyrexian mana symbols in a cost (CR 107.4f): how many are paid with life, chosen as the
//! cost is determined, and the life paid for them.
//!
//! Implements: CR 107.4f
//!
//! [CR 107.4f](https://yawgatog.com/resources/magic-rules/#R1074f): "Phyrexian mana symbols
//! are colored mana symbols ... A Phyrexian mana symbol represents a cost that can be paid
//! either with one mana of its color or by paying 2 life."
//!
//! A cost holds a Phyrexian symbol as a symbol of its color, with a count of how many of them
//! are Phyrexian ([`ManaCost::phyrexian`]), so the mana value is the printed one however the
//! cost is paid. Casting asks how many to pay with life ([`CastStep::Phyrexian`]) once X is
//! announced and before the modes and targets, as Arena does. Its total cost then loses those
//! symbols before the cost increases, reductions and minimums apply (see CR 601.2f), and
//! their life is paid as the first of the parts that are not mana. A game whose cards have no
//! Phyrexian symbol never reaches any of this ([`Capability::Phyrexian`]).

use crate::card::{ManaCost, Prompt, Purpose};
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::game::{Game, life};
use crate::layout::{Layout, Queue};
use crate::mana;
use crate::replacement::event::Sink;
use crate::state::{CastStep, Casting, StackEntry, StackItem, State};
use crate::table::{Capability, GameTable};
use vellum_card::Zone;

use vellum_kernel::memos::Memo;
use vellum_kernel::{Number as _, UnsignedNumber as _};

use super::costs::{Payability, base_spell_cost, total_cost};
use super::steps::top;
use super::targets::costs as target_costs;

/// The step after X is announced, or the first if there is no X: the choice of how to pay the
/// cost's Phyrexian symbols, where it has some in a game whose cards have them, and otherwise
/// the modes or the targets. Arena asks for the Phyrexian payment before the targets ("Select
/// Cost", then "Target a creature.", `g_Oit-lEcs4 10:46`).
#[inline]
pub(super) fn after_x<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    free: bool,
) -> CastStep<L> {
    if t.can_either(Capability::Phyrexian, Capability::Replicate) {
        extra_payment(s, t, entry, free)
    } else {
        super::modal::first(s, t, entry)
    }
}

/// The cast's optional Phyrexian or replicate payment, in a game with either.
#[cold]
#[inline(never)]
fn extra_payment<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    free: bool,
) -> CastStep<L> {
    if t.can(Capability::Phyrexian) && symbols(s, t, entry, free) > 0 {
        CastStep::Phyrexian
    } else {
        super::replicate::after_phyrexian(s, t, entry)
    }
}

/// How many Phyrexian symbols of the cost of the spell or ability `entry`, cast with no payment of
/// its mana cost if `free`, are asked about here: none where a rule lets its controller pay life
/// for every symbol of their color, which asks about them all at once ([`super::color_for_life`]).
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face of the stack entry being paid for"
)]
#[cold]
#[inline(never)]
pub(super) fn symbols<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    free: bool,
) -> u8 {
    let face = t.def(entry.card()).face(entry.face());
    let (symbols, color) = match (entry.item, entry.ability()) {
        (StackItem::Spell { object, costs, .. }, _) => {
            let cost = base_spell_cost(
                s,
                t,
                entry.controller(),
                object.slot,
                face,
                costs,
                0,
                0,
                free,
            );
            (cost.phyrexian(), cost.phyrexian_color())
        }
        (_, Some(ability)) => {
            let ability = face.ability(ability);
            let mana = super::own_mana_cost::of_entry(s, t, entry, ability);
            (mana.phyrexian(), mana.phyrexian_color())
        }
        (_, None) => (0, None),
    };
    let ruled = super::color_for_life::color_to_cast(s, t, entry.controller());
    if ruled.is_some_and(|ruled| color == Some(ruled.index())) {
        0
    } else {
        symbols
    }
}

/// `cost`, which has Phyrexian symbols, once as many of them as the casting `c` chose are paid
/// with 2 life each. Until it has chosen ([`CastStep::X`] and [`CastStep::Phyrexian`]), the
/// cost keeps its Phyrexian symbols, which the checks of what is payable read as mana or life
/// (`mana::life_symbols`).
#[cold]
#[inline(never)]
pub(super) fn paying_life<N, L: Layout>(cost: ManaCost<N>, c: &Casting<L>) -> ManaCost<N> {
    if matches!(c.step, CastStep::X | CastStep::Phyrexian) {
        cost
    } else {
        cost.paying_life(c.phyrexian_life())
    }
}

/// Makes the choice of [`CastStep::Phyrexian`], which `c` has reached, without asking where
/// it has only one answer, so a player who cannot pay life, or can pay the cost only with
/// life, is not asked: `c` then goes on to the modes or the targets.
#[cold]
#[inline(never)]
pub(super) fn settle<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &mut Casting<L>,
) -> Result<(), Full> {
    let options = options(s, t, c)?;
    if options.len() > 1 {
        return Ok(());
    }
    if let Some(&Opt::Number(life)) = options.as_slice().first() {
        *c = c.with_phyrexian_life(life.to_u8_saturating());
    }
    c.step = super::replicate::after_phyrexian(s, t, top(s));
    super::costs::lock_reduction(s, t, c)?;
    super::steps::settle_optional_payment(s, t, c)
}

/// The answers to [`CastStep::Phyrexian`]: each number of the cost's Phyrexian symbols the
/// player may pay with 2 life each, from none up, where the rest of the cost can then be
/// paid, with what some legal targets add to it. A player pays life only from a life total at least as large (see CR 119.4).
fn options<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
    let entry = top(s);
    let payability = Payability::of(s, t, entry);
    let mut out: L::Queue<Opt<L>, OPTIONS> = Default::default();
    let owed = match entry.item {
        StackItem::Spell { object, .. } if c.from == Zone::Command => {
            super::commander::life_tax(s, t, object.slot)
        }
        StackItem::Spell { object, .. } => super::graveyard::life_owed(s, t, object),
        StackItem::Activated { .. } | StackItem::Triggered { .. } => 0,
    };
    for life in 0..=mana::life_symbols(s, t, c.player, symbols(s, t, entry, c.free())) {
        // The life a permission to cast it from a graveyard asks for is paid too.
        if owed > 0 && !life::can_pay_to_cast(s, t, c.player, (2 * life).saturating_add(owed)) {
            break;
        }
        let mut chosen = Casting {
            step: CastStep::TargetCount,
            ..c.with_phyrexian_life(life)
        };
        super::costs::lock_reduction(s, t, &mut chosen)?;
        let cost = total_cost(s, t, entry, &chosen)?;
        if target_costs::covers(s, t, &chosen, entry, &payability, cost)? {
            out.push(Opt::Number(L::Count::from(life)))?;
        }
    }
    if out.is_empty() {
        // The cast was offered as payable, so some answer pays: the payability checks and
        // this one disagree only where one of them is wrong, and paying with mana is the
        // answer that asks nothing of the player's life.
        out.push(Opt::Number(L::Count::from(0)))?;
    }
    Ok(out)
}

/// The question of [`CastStep::Phyrexian`]: one for the whole cost, its answer how many of
/// the symbols are paid with life, as Arena's "Select Cost" asks once a spell
/// (`g_Oit-lEcs4 10:46`). The prompt carries the cost and how many of its symbols are
/// Phyrexian.
#[cold]
#[inline(never)]
pub(super) fn decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
) -> Result<Decision<L>, Full> {
    let entry = top(s);
    let cost = total_cost(s, t, entry, c)?;
    let prompt = Prompt::new(Purpose::PhyrexianCost)
        .cost(cost.prompt_cost())
        .most(u16::from(symbols(s, t, entry, c.free())));
    Ok(Decision::options(
        c.player,
        DecisionKind::Mode,
        options(s, t, c)?,
        prompt,
    ))
}

/// Pays 2 life for each symbol the casting `c` chose to pay with life, those that a granted replicate
/// repeats among them ([`super::given_replicate`]), and the life its targets add
/// ([`super::target_life`]) or its caster chose to pay for a lower cost ([`super::life_for_less`]), as the first of the cost's parts that are not mana, whose payment
/// begins at part `from` (see CR 119.4):
/// "If a player pays life, the payment is subtracted from their life total".
#[inline]
pub(super) fn pay_life<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    c: &Casting<L>,
    from: u8,
) -> Result<(), Full> {
    if from == 0
        && (c.symbols_for_life() > 0 || super::given_replicate::symbols_for_life(s, t, top(s)) > 0)
    {
        lose_life(s, t, sink, c)?;
    }
    if from == 0 && c.target_life > 0 {
        lose_target_life(s, t, sink, c)?;
    }
    Ok(())
}

#[cold]
#[inline(never)]
fn lose_target_life<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    c: &Casting<L>,
) -> Result<(), Full> {
    life::pay(
        &mut Game::new(s, t, sink),
        c.player,
        L::Life::from(c.target_life),
    )
}

#[cold]
#[inline(never)]
fn lose_life<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    c: &Casting<L>,
) -> Result<(), Full> {
    // A cast for life has no Phyrexian symbol, as its mana cost is not paid: its count marks
    // the life to pay instead.
    let symbols = if c.phyrexian_life() > 0
        && super::life_for_mana::in_game(t)
        && super::life_for_mana::pay(s, t, sink)?
    {
        c.life_for().map_or(0, |(_, symbols)| symbols.into())
    } else {
        c.symbols_for_life()
    };
    let symbols = symbols + super::given_replicate::symbols_for_life(s, t, top(s));
    if symbols == 0 {
        return Ok(());
    }
    if t.can(Capability::Compleated) && !c.free() {
        remember_life_paid(s, c)?;
    }
    let player = top(s).controller();
    let amount = L::Life::try_from_u64(2 * u64::from(symbols)).ok_or(Full::here())?;
    life::pay(&mut Game::new(s, t, sink), player, amount)
}

/// Has the spell being cast, if it is one, remember how many of its Phyrexian symbols are paid with
/// life ([`Memo::PhyrexianLife`]), whatever the card, since the permanent it becomes may copy
/// one with compleated. Life paid for symbols under a rule change ([`Casting::life_for`]) is not
/// counted: compleated asks only about symbols that are Phyrexian (see CR 702.150a).
fn remember_life_paid<L: Layout>(s: &mut State<L>, c: &Casting<L>) -> Result<(), Full> {
    match top(s).spell() {
        Some(spell) if c.phyrexian_life() > 0 => {
            s.remember(spell.slot, Memo::PhyrexianLife(c.phyrexian_life()))
        }
        _ => Ok(()),
    }
}
