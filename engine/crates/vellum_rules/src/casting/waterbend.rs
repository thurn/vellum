//! Waterbending outside a printed activation cost of a fixed amount: a spell's additional cost
//! ("waterbend {5}", "waterbend {X}", "you may waterbend {4}"), the cost a casting permission
//! has a spell's caster pay ("you may cast the exiled card by waterbending {X} rather than
//! paying its mana cost"), an ability's "Waterbend {X}", and the payment a player makes
//! while a spell or ability resolves ("unless you waterbend {2}", "Ward—Waterbend {4}"). The
//! steps of `parts` tap the permanents for a spell or an ability on the stack.
//!
//! Implements: CR 701.67
//!
//! [CR 701.67a](https://yawgatog.com/resources/magic-rules/#R70167a): "“Waterbend [cost]”
//! means “Pay [cost]. For each generic mana in that cost, you may tap an untapped artifact or
//! creature you control rather than pay that mana.”"

use crate::bitboard::Bitboard;
use crate::card::{
    Castings, CostAction, CostPart, Face, FaceIx, Flow, ManaCost, Measure, Prompt, Purpose, Stop,
    Types,
};
use crate::decision::{Candidates, OPTIONS, Opt};
use crate::engine::collapse;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::choices;
use crate::layout::{Layout, Queue};
use crate::mana::{self, FreeSubstitutes, Funds, Paying};
use crate::replacement::event::{self, Event};
use crate::resolution::Resolution;
use crate::state::{Casting, StackEntry, StackItem, State};
use crate::table::GameTable;
use vellum_card::trigger::Act;
use vellum_kernel::UnsignedNumber as _;
use vellum_kernel::layout::PaymentCost;

use super::costs::spent_by_entry;
use super::for_objects::ForObjects;
use super::{convoke, delve, parts, start};

/// What a spell with a waterbend cost has its caster do rather than pay generic mana, for every
/// waterbend cost in its total cost at once. The casting steps name it by [`PART`].
pub(super) static WATERBEND: CostPart = CostPart::waterbend(u8::MAX);

/// The index the casting steps give [`WATERBEND`] among a spell's parts, past any it prints and
/// beside delve's, convoke's and improvise's.
pub(super) const PART: u8 = u8::MAX - 3;

/// How much generic mana of the cost of the spell `entry` its caster may tap artifacts and
/// creatures for: what its own waterbend cost has ([`printed`]), and what the permission it was
/// cast by says.
///
/// [CR 701.67b](https://yawgatog.com/resources/magic-rules/#R70167b): "If a waterbend cost
/// is part of the total cost to cast a spell or activate an ability (usually because the
/// waterbend cost itself is an additional cost), the alternate method to pay for mana
/// described in rule 701.67a may be used only to pay for the amount of generic mana in the
/// waterbend cost, even if the total cost to cast that spell or activate that ability
/// includes other generic mana components."
#[inline]
#[allow(clippy::disallowed_methods, reason = "the face being cast")]
pub(super) fn most<L: Layout>(s: &State<L>, t: &GameTable, entry: &StackEntry<L>) -> u8 {
    match entry.item {
        StackItem::Spell {
            object,
            card,
            face,
            costs,
            ..
        } => {
            let printed = printed(t, t.def(card).face(face), costs, entry.x.to_u64());
            s.cost_waterbend(object)
                .saturating_add(printed.unwrap_or(0))
        }
        StackItem::Activated { .. } | StackItem::Triggered { .. } => 0,
    }
}

/// The generic mana in the waterbend cost among the costs of casting `face` with `costs`, with X
/// at `x`: its additional cost's ([`CostPart::spell_waterbend`]), or that of an option the
/// caster chose to pay. None where no waterbend cost is paid.
#[inline]
fn printed(t: &GameTable, face: &Face, costs: Castings, x: u64) -> Option<u8> {
    if face.waterbends() {
        printed_amount(t, face, costs, x)
    } else {
        None
    }
}

#[cold]
#[inline(never)]
fn printed_amount(t: &GameTable, face: &Face, costs: Castings, x: u64) -> Option<u8> {
    face.cost_parts(costs, t.keyed_grants()).find_map(|part| {
        let part = part
            .spell_waterbend()
            .and_then(|cost| cost.parts().first())
            .unwrap_or(part);
        let CostPart::Chosen(CostAction::Tap, chosen) = part else {
            return None;
        };
        if let Measure::ForGeneric(n) = chosen.measure {
            Some(n)
        } else {
            (chosen.measure == Measure::ForGenericX).then(|| u8::try_from(x).unwrap_or(u8::MAX))
        }
    })
}

/// Whether the costs of the spell `entry`, as far as they are chosen, include a waterbend cost.
/// A copy of a spell counts, as it copies the choice of its costs (see [CR 707.10]).
///
/// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
#[allow(clippy::disallowed_methods, reason = "the face being cast")]
pub fn waterbends<L: Layout>(s: &State<L>, t: &GameTable, entry: &StackEntry<L>) -> bool {
    let StackItem::Spell {
        object,
        card,
        face,
        costs,
        ..
    } = entry.item
    else {
        return false;
    };
    printed(t, t.def(card).face(face), costs, 0).is_some() || s.cost_waterbend(object) > 0
}

/// The untapped artifacts and creatures `player` controls. One that came under their control
/// this turn may be tapped: the cost taps it, not an ability of its own with {T}
/// (see CR 302.6).
fn objects<L: Layout>(s: &State<L>, player: Seat) -> Bitboard<L::Slot> {
    let types = Types::ARTIFACT.union(Types::CREATURE);
    s.permanents_with_derived()
        .filter(|&(slot, d)| {
            d.controller == player && d.types.intersects(types) && !s.object(slot).is_tapped()
        })
        .map(|(slot, _)| slot)
        .collect()
}

/// Whether `player` can pay `cost`, what is left of the cost of a spell of `face`, tapping up to
/// `most` artifacts and creatures for its generic mana and none of `used`. Convoke or improvise
/// of the spell's own taps for the rest. Where more objects than `most` can only waterbend, the
/// ones that make no mana count first, so the answer may say no to a payment that exists and
/// never yes to one that does not. With no `funds` the spell may not be paid for with mana.
#[allow(clippy::too_many_arguments)]
pub(super) fn pays<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    funds: Option<&Funds<L>>,
    player: Seat,
    spell: L::Slot,
    face: &Face,
    cost: ForObjects<L>,
    most: u8,
    used: Bitboard<L::Slot>,
    paying: Paying<L>,
) -> bool {
    let able = objects(s, player) & !used;
    let Some(part) = convoke::part_of(s, t, player, spell, face) else {
        return if let Some(funds) = funds {
            cost.pays_with_substitutes(s, t, funds, most, able, used, paying)
        } else {
            let objects = s.each_token(able).count();
            let most = most.min(u8::try_from(objects).unwrap_or(u8::MAX));
            delve::after_delving::<L>(cost.cost, most).is_zero()
        };
    };
    let own = convoke::objects(s, player, part) & !used;
    let others = able & !own;
    let makes_mana = |slot: L::Slot| funds.is_some_and(|funds| funds.has_source(slot));
    let first = |among: Bitboard<L::Slot>, room: u32| {
        s.each_token(among)
            .fold((Bitboard::EMPTY, 0), |(mut taken, n), slot, tokens| {
                if n < u64::from(room) {
                    taken.insert(slot);
                }
                (taken, n + tokens)
            })
            .0
    };
    let idle = first(others.filter(|slot| !makes_mana(slot)), most.into());
    let paid_by_idle = s.each_token(idle).count().min(u64::from(most));
    let room = u32::from(most) - u32::try_from(paid_by_idle).unwrap_or(u32::MAX);
    let bending = idle | first(others.filter(makes_mana), room);
    let kinds = |slot: L::Slot| {
        if own.contains(slot) {
            convoke::kinds(s, part, slot)
        } else {
            0
        }
    };
    let able = own | bending;
    match funds {
        Some(funds) => cost.pays_with_objects(s, t, funds, used, paying, able, &kinds),
        None => FreeSubstitutes::objects_only(s, able, kinds).pays(cost.cost),
    }
}

/// Whether `player` could cast the card in `slot` as `face`, paying `cost`, by waterbending: for
/// the card's own waterbend cost, with X at `x`, or under a permission that has them waterbend
/// for it. `increase` is the generic mana the way of casting adds: none for a cast that uses no
/// such permission. None of `used` pays. `paying` is that cast.
#[allow(clippy::too_many_arguments)]
pub(super) fn card_pays<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    funds: &Funds<L>,
    player: Seat,
    slot: L::Slot,
    face_index: FaceIx,
    face: &Face,
    costs: Castings,
    increase: u8,
    cost: ForObjects<L>,
    x: u64,
    used: Bitboard<L::Slot>,
    paying: Paying<L>,
) -> bool {
    let mut most = printed(t, face, costs, x).unwrap_or(0);
    if increase > 0 {
        let permission = start::permission(s, t, player, slot, face_index);
        most = most.saturating_add(permission.map_or(0, |p| p.terms.waterbend()));
    }
    if most == 0 {
        return false;
    }
    after_delve(s, t, player, slot, face, costs, cost, &|cost, gone| {
        let (funds, used) = (Some(funds), used | gone);
        pays(s, t, funds, player, slot, face, cost, most, used, paying)
    })
}

/// Whether `pays` says so for the rest of `cost` once delve, if `face` has it, exiled all it can,
/// with the cards that no mana ability may take ([`delve::Split`]).
#[allow(clippy::too_many_arguments)]
fn after_delve<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    costs: Castings,
    cost: ForObjects<L>,
    pays: &dyn Fn(ForObjects<L>, Bitboard<L::Slot>) -> bool,
) -> bool {
    if !delve::delves(s, t, player, slot, face) {
        return pays(cost, Bitboard::EMPTY);
    }
    let cards = delve::delve_candidates(s, t, player, slot);
    let most = delve::delve_most(s, t, player, slot, face, costs, cards);
    delve::Split::before_picks(cards, most).pays(s, t, player, &|most, gone| {
        pays(cost.left(delve::after_delving::<L>(cost.cost, most)), gone)
    })
}

/// Whether what is being cast or activated can pay `cost` by waterbending: a spell with a
/// waterbend cost of its own or by the permission it is cast by, or an ability with a waterbend cost, whose amount is read with the X
/// in `entry`.
#[cold]
#[inline(never)]
#[allow(clippy::disallowed_methods, reason = "the face being cast")]
pub(super) fn entry_pays<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    entry: &StackEntry<L>,
    cost: ForObjects<L>,
) -> Result<bool, Full> {
    let StackItem::Spell {
        object,
        card,
        face,
        costs,
        ..
    } = entry.item
    else {
        return ability_pays(
            s,
            t,
            c.player,
            entry,
            cost.by_mana(s, t, c.player, || Paying::NOTHING),
        );
    };
    let most = most(s, t, entry);
    if most == 0 {
        return Ok(false);
    }
    let face = t.def(card).face(face);
    let funds = if parts::forbids_mana(t, entry) {
        None
    } else {
        Some(Funds::of(s, t, c.player)?)
    };
    let used = parts::kept::reserved_by(s, t, entry);
    let paying = Paying::of_cast(s, t, entry, c);
    let (player, slot) = (c.player, object.slot);
    Ok(after_delve(
        s,
        t,
        player,
        slot,
        face,
        costs,
        cost,
        &|cost, gone| {
            let (funds, used) = (funds.as_ref(), used | gone);
            pays(s, t, funds, player, slot, face, cost, most, used, paying)
        },
    ))
}

fn ability_pays<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    entry: &StackEntry<L>,
    cost: PaymentCost<L>,
) -> Result<bool, Full> {
    let Some(ability) = entry.ability_in(t) else {
        return Ok(false);
    };
    let Some((_, CostAction::Tap, chosen, most)) =
        parts::substitute(ability.cost().parts(), entry.x.to_u64())
    else {
        return Ok(false);
    };
    let source = entry.object().expect("an activated ability's source").slot;
    let words = s.entry_words(entry);
    let able = parts::candidates_through(s, t, player, source, CostAction::Tap, chosen, words);
    let (used, paying) = (
        spent_by_entry(s, t, entry),
        Paying::entry(s, t, entry, false),
    );
    let funds = Funds::of(s, t, player)?;
    Ok(parts::payable_with_substitutes(
        s,
        t,
        &funds,
        cost,
        most,
        able & !used,
        used,
        paying,
    ))
}

/// Whether `player`, asked to waterbend `cost` while a spell or ability resolves, can pay all of
/// it ([CR 118.3]): "A player can't pay a cost without having the necessary resources to pay it
/// fully."
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
fn payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cost: ManaCost,
    used: Bitboard<L::Slot>,
) -> Result<bool, Full> {
    let funds = Funds::of(s, t, player)?;
    let cost = cost
        .map_generic(L::Mana::from)
        .try_map_symbols()
        .expect("printed symbols fit");
    Ok(parts::payable_with_substitutes(
        s,
        t,
        &funds,
        cost,
        u8::MAX,
        objects(s, player) & !used,
        used,
        Paying::NOTHING,
    ))
}

/// The answers while `player` waterbends what is left of a cost, `cost`, as a spell or ability
/// resolves: the end, where mana can pay the rest, each artifact or creature whose tap leaves
/// the rest payable, and, until one is tapped, each mana ability the player may activate first
/// (see CR 608.2g). Empty when there is no choice to make.
fn options<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cost: ManaCost,
    tapped: bool,
) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
    let mut out: L::Queue<Opt<L>, OPTIONS> = Default::default();
    if cost.is_zero() {
        return Ok(out);
    }
    if mana::payable(s, t, player, cost, Bitboard::EMPTY, Paying::NOTHING)? {
        out.push(Opt::Done)?;
    }
    let fewer = ManaCost {
        generic: cost.generic - 1,
        ..cost
    };
    Candidates::<L>::extend_options(&mut out, collapse(s, objects(s, player)), |out, slot| {
        if payable(s, t, player, fewer, Bitboard::single(slot))? {
            out.push(Opt::Object(slot))?;
        }
        Ok(())
    })?;
    if !tapped && s.profile().taps_mana.contains(player) {
        mana::waterbend_mana_options(s, t, player, &mut out);
    }
    if out.as_slice() == [Opt::Done] {
        return Ok(Default::default());
    }
    Ok(out)
}

/// `player` waterbends `cost`, generic mana alone, or does not, as an effect that resolves offers
/// (see CR 118.12). They are asked `prompt` about the objects `about`, and on a yes tap artifacts
/// and creatures one at a time and pay the rest with mana. A player who cannot pay all of it is
/// not asked. Returns whether they paid.
#[cold]
#[inline(never)]
pub(super) fn may_pay<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    cost: ManaCost,
    prompt: Prompt,
    about: Bitboard<L::Slot>,
) -> Result<bool, Stop> {
    let prompt = prompt.cost(cost).most(u16::from(cost.generic));
    if !payable(game.state, game.table, player, cost, Bitboard::EMPTY)?
        || !choices::yes_no(game, resolution, player, prompt, about)?
    {
        return Ok(false);
    }
    pay(game, resolution, player, cost)?;
    bent(game.state, game.table, player)?;
    game.sink.note(Event::ResolutionPayment {
        player,
        item: resolution.entry.clone(),
    });
    Ok(true)
}

/// `player` paid a waterbend cost, by tapping permanents or with mana alone
/// ([CR 701.67c](https://yawgatog.com/resources/magic-rules/#R70167c)): "An ability that triggers
/// whenever a player waterbends triggers whenever that player pays a waterbend cost, regardless
/// of how they paid that cost." A spell cast by a permission says so once its waterbending is
/// done, since its card prints no such cost.
pub(super) fn bent<L: Layout>(s: &mut State<L>, t: &GameTable, player: Seat) -> Result<(), Full> {
    use vellum_kernel::Number as _;
    let waiting = s.triggers().len();
    let before = s.counted(
        t,
        crate::state::Count::Bends,
        vellum_card::Span::ThisTurn,
        player,
    );
    crate::stack::trigger::player_acted(s, t, player, Act::Waterbends)?;
    let after = s.counted(
        t,
        crate::state::Count::Bends,
        vellum_card::Span::ThisTurn,
        player,
    );
    let added = after.checked_sub(before).unwrap_or(L::Count::ZERO);
    s.note_cast_raised(waiting, crate::state::Count::Bends, player, added)
}

/// `player` pays `cost`, which they can, by waterbending it.
fn pay<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    cost: ManaCost,
) -> Flow {
    let mut left = cost;
    let mut tapped = false;
    loop {
        let options = options(game.state, game.table, player, left, tapped)?;
        if options.is_empty() {
            break;
        }
        let prompt = Prompt::new(Purpose::Waterbend).cost(left);
        let answer = choices::pay(game, resolution, player, options.as_slice(), prompt)?;
        if answer == Opt::Done {
            break;
        }
        let (s, t, sink) = (&mut *game.state, game.table, &mut *game.sink);
        sink.enter_action(player);
        let done = if let Opt::Object(slot) = answer {
            left.generic -= 1;
            tapped = true;
            tap(s, t, sink, slot)
        } else if let Opt::Mana { slot, color } = answer
            && let Some(permanent) = s.permanent_at(slot)
        {
            mana::activate(s, t, sink, permanent, color)
        } else {
            Ok(())
        };
        sink.leave();
        done?;
        crate::continuous::layers::refresh(game.state, game.table, game.sink)?;
    }
    if left.is_zero() {
        return Ok(());
    }
    super::payment::pay(game, resolution, player, left)
}

fn tap<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut event::Sink<L>,
    slot: L::Slot,
) -> Result<(), Full> {
    match s.permanent_at(slot) {
        Some(permanent) => event::tap_together(s, t, sink, permanent),
        None => Ok(()),
    }
}
