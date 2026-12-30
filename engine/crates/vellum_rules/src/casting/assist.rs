//! Assist: another player pays part of the generic mana of a spell's total cost.
//!
//! Implements: CR 702.132, CR 734
//!
//! [CR 702.132a](https://yawgatog.com/resources/magic-rules/#R702132a): "Assist is a static ability that modifies the rules of paying for the spell with
//! assist (see rules 601.2g-h). If the total cost to cast a spell with assist includes a generic
//! mana component, before you activate mana abilities while casting it, you may choose another
//! player. That player has a chance to activate mana abilities. Once that player chooses not to
//! activate any more mana abilities, you have a chance to activate mana abilities. Before you begin
//! to pay the total cost of the spell, the player you chose may pay for any amount of the generic
//! mana in the spell's total cost."
//!
//! Once the total cost is known the caster chooses a player or nobody ([`CastStep::AssistHelper`]).
//! That player gives a number ([`CastStep::AssistPay`]) and pays it at once, with the steps any
//! payment of mana takes ([`Casting::assisting`]). The caster then pays what is left. The number is
//! asked before anything is tapped for it, which leaves every amount the rule allows open, and says
//! at once whether the caster can pay the rest.
//!
//! Where they can't, the cast is undone. [CR 734.1]: "If a player takes an illegal action or starts
//! to take an action but can't legally complete it, the entire action is reversed and any payments
//! already made are canceled. No abilities trigger and no effects apply as a result of an undone
//! action. If the action was casting a spell, the spell returns to the zone it came from." Nobody has
//! activated a mana ability for the spell by then, so none is left to reverse. [CR 734.2]: "When
//! reversing illegal spells and abilities, the player who had priority retains it and may take
//! another action or pass."
//!
//! A spell whose caster needs the help is offered where another player could give it, as far as
//! everybody can see ([`helped`]). Any other spell with assist still asks its caster, who can pay for
//! it alone.
//!
//! A card that only went back to exile, a graveyard or a library would have lost the permission it
//! was cast with, and a use of a once-each-turn permission would be spent. So an undone cast from
//! there restores the state it began from: one that a resolving spell or ability offered keeps that
//! itself ([`super::start::cast_during_resolution`]), and one by a player with priority keeps it in
//! the state until its caster begins to pay ([`keep_before`]).
//!
//! [CR 734.1]: https://yawgatog.com/resources/magic-rules/#R7341
//! [CR 734.2]: https://yawgatog.com/resources/magic-rules/#R7342

use crate::bitboard::Bitboard;
use crate::card::{CastingOption, Castings, Face, FaceIx, ManaCost, Prompt, Purpose};
use crate::continuous::rule_change::CastProbe;
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Number as _, PaymentCost, Queue as _, UnsignedNumber as _};
use crate::mana::{self, Paying};
use crate::replacement::event::Sink;
use crate::state::{CastStep, Casting, Pending, StackEntry, StackItem, State, Zone, ZoneKey};
use crate::table::{Capability, GameTable};

use super::costs::{From, Payability, as_mana_pays, total_by_symbol, total_cost};
use super::departed;
use super::payment_keywords;
use super::steps::{pay_beside_assist, pay_mana, pay_total, top};
use super::x_options::affordable_x_options;

/// The most generic mana one player pays for a spell. [`Casting::substituted`] holds no more.
const MOST: u64 = u8::MAX as u64;

/// Whether the spell being cast, `entry`, has assist: one test in a game with no such card.
#[inline]
#[allow(clippy::disallowed_methods, reason = "reads the face being cast")]
fn of_entry<L: Layout>(s: &State<L>, t: &GameTable, entry: &StackEntry<L>) -> bool {
    t.can(Capability::Assist)
        && matches!(entry.item, StackItem::Spell { object, controller, card, face, .. }
            if has(s, t, controller, object.slot, t.def(card).face(face)))
}

/// Whether the card in `slot`, which `player` casts or may cast with `face`, has assist, which the
/// face prints or a rule change in force gives it.
fn has<L: Layout>(s: &State<L>, t: &GameTable, player: Seat, slot: L::Slot, face: &Face) -> bool {
    face.casting.contains(&CastingOption::Assist)
        || payment_keywords::gives_assist(s, t, player, slot, face)
}

/// Whether `player` can pay `generic` generic mana for what `paying` is for, without `exclude`.
fn pays<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    generic: u64,
    exclude: Bitboard<L::Slot>,
    paying: Paying<L>,
) -> Result<bool, Full> {
    let mana = u8::try_from(generic).map_err(|_| Full::here())?;
    mana::payable(s, t, player, ManaCost::generic(mana), exclude, paying)
}

/// The most generic mana, up to `limit`, that everybody can see `player` could pay. Their hand may
/// hold a card with a mana ability, which only they know.
fn most_seen<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    limit: u64,
    paying: Paying<L>,
) -> Result<u64, Full> {
    let hidden = s.zone(ZoneKey::Of(player, Zone::Hand));
    let mut most = 0;
    while most < limit.min(MOST) && pays(s, t, player, most + 1, hidden, paying)? {
        most += 1;
    }
    Ok(most)
}

/// Whether the last cast of the card in `slot` by `caster` was undone, nobody has passed priority
/// since and they still have as much mana. The same help is not asked for again until then, so that
/// the same cast is not proposed without end.
fn just_undone<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    caster: Seat,
    slot: L::Slot,
) -> Result<bool, Full> {
    let Some(mana) = s.undone_assist(slot) else {
        return Ok(false);
    };
    Ok(available(s, t, caster)? == mana)
}

/// How much mana `player` could pay for anything with, up to 255.
fn available<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Result<u8, Full> {
    let mut most = 0;
    while most < u8::MAX
        && pays(
            s,
            t,
            player,
            u64::from(most) + 1,
            Bitboard::EMPTY,
            Paying::NOTHING,
        )?
    {
        most += 1;
    }
    Ok(most)
}

/// `cost` with `generic` of its generic mana paid by another player.
fn beside<L: Layout>(mut cost: PaymentCost<L>, generic: u64) -> PaymentCost<L> {
    cost.generic -= L::Mana::try_from_u64(generic).expect("at most the generic mana of the cost");
    cost
}

/// Whether casting the card in `slot` with `face` may be undone for want of help, so that the state
/// it begins from is kept.
#[allow(clippy::disallowed_methods, reason = "reads the face being cast")]
pub(super) fn may_undo<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: FaceIx,
) -> bool {
    t.can(Capability::Assist) && has(s, t, player, slot, s.copiable(slot).turned(t, face).face(t))
}

/// Keeps the state as it is before `player`, who has priority, casts the card in `slot` with `face`,
/// where that cast may be undone and moving the card back would not undo all of it.
#[inline]
pub(super) fn keep_before<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: FaceIx,
) -> Result<(), Full> {
    if t.can(Capability::Assist)
        && !matches!(s.object(slot).zone(), Zone::Hand | Zone::Command)
        && may_undo(s, t, player, slot, face)
    {
        s.keep_before_cast()?;
    }
    Ok(())
}

/// What `player`, who may cast the card in `slot` but can't pay `cost`, its total cost
/// by its own symbols, would have to pay beside the player who could help them most: `None` where
/// nobody could help.
#[cold]
#[inline(never)]
pub(super) fn helped<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    way: (L::Slot, FaceIx, &Face, Castings),
    from: From,
    cost: PaymentCost<L>,
    probe: &CastProbe,
) -> Option<PaymentCost<L>> {
    rest_beside_help(s, t, player, way, from, cost).unwrap_or_else(|_| {
        probe.mark_incomplete();
        None
    })
}

/// [`helped`], which may fail for want of room.
fn rest_beside_help<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    (slot, face_index, face, costs): (L::Slot, FaceIx, &Face, Castings),
    from: From,
    cost: PaymentCost<L>,
) -> Result<Option<PaymentCost<L>>, Full> {
    let generic = cost.generic.to_u64();
    if generic == 0 || !has(s, t, player, slot, face) || just_undone(s, t, player, slot)? {
        return Ok(None);
    }
    let paying = Paying::casting(s, t, slot, face_index)
        .cast_by(s, t, player)
        .for_costs(t, face, costs, from.free());
    let mut most = 0;
    for helper in others(s, player) {
        most = most.max(most_seen(s, t, helper, generic, paying)?);
    }
    Ok((most > 0).then(|| beside::<L>(cost, most)))
}

/// The players other than `caster`, in turn order after them.
fn others<L: Layout>(s: &State<L>, caster: Seat) -> impl Iterator<Item = Seat> + use<L> {
    let mut players = s.players();
    players.remove(caster);
    s.players_in_turn_order_from(caster, players)
}

/// The payment of mana for the spell on top of the stack by the player who helps its caster, who
/// owes none of what else the caster pays for it.
pub(super) fn paying<L: Layout>(s: &State<L>, t: &GameTable, c: &Casting<L>) -> Paying<L> {
    Paying::of_cast(s, t, top(s), c).owing_all(mana::toll::Toll::NONE)
}

/// Whether the caster of `c`, a spell with assist whose total cost is `cost`, or `symbols` by its
/// own symbols, can pay it with the help of another player, while they may still choose one.
#[cold]
#[inline(never)]
pub(super) fn covers<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    entry: &StackEntry<L>,
    (cost, symbols): (PaymentCost<L>, Option<PaymentCost<L>>),
    payability: &Payability<L>,
) -> Result<bool, Full> {
    if !of_entry(s, t, entry) || is_settled(c) {
        return Ok(false);
    }
    let caster = entry.controller();
    let spell = entry.object().expect("a spell").slot;
    // Mana that may be spent as though it were of any color leaves the colored part of the cost to
    // the caster, though it is paid as generic mana is. `cost` may count targets still to come.
    let colored = (total_cost(s, t, entry, c)?.generic.to_u64())
        .saturating_sub(total_by_symbol(s, t, entry, c, 0)?.generic.to_u64());
    let generic = symbols
        .map_or(cost.generic, |symbols| symbols.generic.min(cost.generic))
        .to_u64()
        .saturating_sub(if symbols.is_none() { colored } else { 0 });
    if generic == 0 || just_undone(s, t, caster, spell)? {
        return Ok(false);
    }
    let paying = Paying::of_cast(s, t, entry, c).owing_all(mana::toll::Toll::NONE);
    let mut most = 0;
    for helper in others(s, caster) {
        most = most.max(most_seen(s, t, helper, generic, paying)?);
    }
    if most == 0 {
        return Ok(false);
    }
    let cost = beside::<L>(cost, most);
    let symbols = symbols.map(|symbols| beside::<L>(symbols, most));
    payability.covers_by(s, t, c, entry, cost, symbols)
}

/// Whether `c` is past the choice of a player to help: its payment has begun.
fn is_settled<L: Layout>(c: &Casting<L>) -> bool {
    matches!(
        c.step,
        CastStep::Plan
            | CastStep::PlanAfterMana { .. }
            | CastStep::Manual { .. }
            | CastStep::Objects(_)
            | CastStep::Outlet { .. }
    )
}

/// Whether the caster of `c` can pay the total cost with nobody's help, or with none beyond what has
/// been paid.
fn pays_alone<L: Layout>(s: &State<L>, t: &GameTable, c: &Casting<L>) -> Result<bool, Full> {
    let entry = top(s);
    let cost = total_cost(s, t, entry, c)?;
    Payability::of(s, t, entry).covers_by(s, t, c, entry, cost, None)
}

/// The same with `generic` of the generic mana paid by another player.
fn pays_beside<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    generic: u8,
) -> Result<bool, Full> {
    let mut c = *c;
    c.substituted = c.substituted.checked_add(generic).ok_or(Full::here())?;
    pays_alone(s, t, &c)
}

/// The players the caster of `c` may choose, in turn order after them, and whether they may choose
/// nobody. A player who could pay nothing, as far as everybody can see, is not among them, nor, where
/// the caster needs help, one who could not give enough.
fn helpers<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
) -> Result<(L::Queue<Opt<L>, OPTIONS>, bool), Full> {
    let mut out: L::Queue<Opt<L>, OPTIONS> = Default::default();
    let alone = pays_alone(s, t, c)?;
    let generic = generic_left(s, t, c)?;
    let paying = paying(s, t, c);
    for helper in others(s, c.player) {
        let most = most_seen(s, t, helper, generic, paying)?;
        let most = u8::try_from(most).expect("at most 255");
        if most > 0 && (alone || pays_beside(s, t, c, most)?) {
            out.push(Opt::Player(helper))?;
        }
    }
    Ok((out, alone))
}

/// The generic mana of the total cost that nobody has paid yet, which is all another player may pay:
/// never a colored symbol, whatever mana may be spent on it.
fn generic_left<L: Layout>(s: &State<L>, t: &GameTable, c: &Casting<L>) -> Result<u64, Full> {
    Ok(total_by_symbol(s, t, top(s), c, 0)?.generic.to_u64())
}

/// Whether the caster of `c` is asked which player helps them to pay for it, before anything is paid.
#[inline]
pub(super) fn asks<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    c: &Casting<L>,
) -> Result<bool, Full> {
    if !of_entry(s, t, top(s)) {
        return Ok(false);
    }
    ask(s, t, c)
}

#[cold]
#[inline(never)]
fn ask<L: Layout>(s: &mut State<L>, t: &GameTable, c: &Casting<L>) -> Result<bool, Full> {
    let spell = top(s).object().expect("a spell").slot;
    if generic_left(s, t, c)? == 0
        || just_undone(s, t, c.player, spell)?
        || helpers(s, t, c)?.0.is_empty()
    {
        return Ok(false);
    }
    s.ask(Pending::Casting(Casting {
        step: CastStep::AssistHelper,
        ..*c
    }));
    Ok(true)
}

/// The question of [`CastStep::AssistHelper`]: nobody first, where the caster can pay alone, and then
/// the players who could help.
#[cold]
#[inline(never)]
pub(super) fn helper_decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
) -> Result<Decision<L>, Full> {
    let (players, alone) = helpers(s, t, c)?;
    let mut list: L::Queue<Opt<L>, OPTIONS> = Default::default();
    if alone {
        list.push(Opt::Done)?;
    }
    for &player in players.iter() {
        list.push(player)?;
    }
    Ok(about_spell(
        s,
        Decision::options(
            c.player,
            DecisionKind::ChooseObject,
            list,
            Prompt::new(Purpose::AssistHelper),
        ),
    ))
}

/// The question of [`CastStep::AssistPay`]: how much of the generic mana `helper` pays, from 0.
#[cold]
#[inline(never)]
pub(super) fn pay_decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    helper: Seat,
) -> Result<Decision<L>, Full> {
    let limit = generic_left(s, t, c)?.min(MOST);
    let paying = paying(s, t, c);
    let list = affordable_x_options::<L>(0, |n| {
        Ok(n == 0 || n <= limit && pays(s, t, helper, n, Bitboard::EMPTY, paying)?)
    })?;
    let prompt = Prompt::new(Purpose::AssistPay);
    Ok(about_spell(
        s,
        Decision::options(helper, DecisionKind::Mode, list, prompt),
    ))
}

fn about_spell<L: Layout>(s: &State<L>, d: Decision<L>) -> Decision<L> {
    d.about(Bitboard::single(top(s).object().expect("a spell").slot))
}

/// Applies the answer to [`CastStep::AssistHelper`]: asks the player chosen how much they pay, or
/// goes on to the caster's payment.
#[cold]
#[inline(never)]
pub(super) fn choose_helper<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut c: Casting<L>,
    option: Option<Opt<L>>,
) -> Result<(), Full> {
    match option {
        Some(Opt::Player(helper)) => {
            c.step = CastStep::AssistPay(helper);
            s.ask(Pending::Casting(c));
            Ok(())
        }
        Some(Opt::Done) => pay_beside_assist(s, t, sink, c),
        _ => unreachable!("a player to help with the cost, or nobody"),
    }
}

/// Applies the answer of `helper` to [`CastStep::AssistPay`]: they pay that much generic mana, or the
/// cast is undone if its caster could not pay the rest.
#[cold]
#[inline(never)]
pub(super) fn choose_amount<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut c: Casting<L>,
    helper: Seat,
    option: Option<Opt<L>>,
) -> Result<(), Full> {
    let Some(Opt::Number(n)) = option else {
        unreachable!("an amount of mana");
    };
    let n = u8::try_from(n.to_u64()).expect("at most 255");
    if !pays_beside(s, t, &c, n)? {
        return undo(s, t, sink, &c);
    }
    if n == 0 {
        return as_caster(s, t, sink, c, pay_beside_assist);
    }
    let total = total_by_symbol(s, t, top(s), &c, 0)?.generic;
    c.begin_assist(helper, n, total);
    sink.enter_action(helper);
    let paid = pay_mana(s, t, sink, c);
    sink.leave();
    paid
}

/// Goes on once the player who helps has paid what they said ([`Casting::assisting`]): the caster
/// pays the rest.
#[cold]
#[inline(never)]
pub(super) fn paid<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut c: Casting<L>,
) -> Result<(), Full> {
    let helper = c.player;
    let n = c.assisting().expect("a payment for assist");
    let caster = top(s).controller();
    hit(t, top(s));
    let total = c.end_assist(caster);
    // What was spent is spent on the caster's spell, whoever's mana it was.
    let marks = s.take_payment_marks(t, helper);
    if marks != 0 {
        s.note_payment_marks(t, caster, marks)?;
    }
    // The helper's mana abilities may have sacrificed what raised or lowered the total cost, which was
    // locked in before (see CR 601.2f).
    let now = total_by_symbol(s, t, top(s), &c, 0)?;
    let paid = L::Mana::from(n);
    // Objects tapped or exiled for the spell are chosen by its cost as it is, so a spell that they may
    // pay for keeps that.
    let locked = total.filter(|&total| total != now.generic && !t.can(Capability::PaysWithObjects));
    c.substituted = u8::try_from(now.generic.to_u64().min(n.into())).expect("at most a u8");
    if let Some(total) = locked {
        let spell = top(s).object().expect("a spell");
        let rest = PaymentCost::<L> {
            generic: total - paid,
            ..now
        };
        let cost = as_mana_pays(s, t, spell, &c, rest)?;
        c.step = CastStep::PlanAfterMana { cost };
    }
    // One of them may have sacrificed what the caster's mana came from too, such as a permanent that
    // gives every land another type. The payment is canceled then, and the mana is in the helper's
    // pool again, without its colors, which nothing keeps. Where the state before the cast is kept,
    // the helper's mana abilities are reversed with the cast instead, which CR 734.1 allows too.
    if !pays_alone(s, t, &c)? {
        if !s.may_undo_cast() {
            let mana = vellum_card::ManaColor::Colorless;
            let event = s.add_mana(helper, None, mana, paid)?;
            sink.push(event);
            s.take_payment_marks(t, caster);
        }
        return undo(s, t, sink, &c);
    }
    let spell = top(s).object().expect("a spell").slot;
    s.note_assisted_by(spell, helper, n)?;
    // The locked cost is paid with mana alone.
    if locked.is_some() {
        s.forget_before_cast();
        return as_caster(s, t, sink, c, pay_mana);
    }
    as_caster(s, t, sink, c, pay_beside_assist)
}

/// Marks assist as exercised, for the generated-scenario coverage check: a player has paid for it.
#[allow(clippy::disallowed_methods, reason = "reads the face being cast")]
fn hit<L: Layout>(t: &GameTable, entry: &StackEntry<L>) {
    for option in t.def(entry.card()).face(entry.face()).casting {
        if matches!(option, CastingOption::Assist) {
            crate::coverage::hit(option);
        }
    }
}

/// The next step of a payment.
type Step<L> = fn(&mut State<L>, &GameTable, &mut Sink<L>, Casting<L>) -> Result<(), Full>;

/// Does `step` of `c` as an action of its caster, whoever answered the question before it.
fn as_caster<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    c: Casting<L>,
    step: Step<L>,
) -> Result<(), Full> {
    sink.enter_action(c.player);
    let done = step(s, t, sink, c);
    sink.leave();
    done
}

/// Undoes the cast `c`, whose caster can't pay the rest of its cost (see CR 734.1): the card goes
/// back to where it was cast from, and the caster still has priority.
fn undo<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    c: &Casting<L>,
) -> Result<(), Full> {
    let slot = top(s).object().expect("a spell").slot;
    let caster = top(s).controller();
    departed::take_back(s, t, sink, c)?;
    // A resolution that offered the cast restores its own state, and offers the cast no more.
    if !c.resolving() {
        let mana = available(s, t, caster)?;
        s.note_undone_assist(slot, mana)?;
    }
    Ok(())
}

/// Whether `c` waits for a choice or a payment for assist.
pub(super) fn is_pending<L: Layout>(c: &Casting<L>) -> bool {
    c.assisting().is_some() || matches!(c.step, CastStep::AssistHelper | CastStep::AssistPay(_))
}

/// Goes on with `c`, which waits for a choice or a payment for assist, once another player has left
/// the game. The question stays open where it is still the same, `before` being what it was. Else the
/// caster chooses anew who helps, and what a player who left had begun to pay is lost with them.
#[cold]
#[inline(never)]
pub(super) fn settle_departed<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    c: &Casting<L>,
    before: Option<&Decision<L>>,
) -> Result<(), Full> {
    let caster = top(s).controller();
    let helper = if let CastStep::AssistPay(helper) = c.step {
        Some(helper)
    } else {
        c.assisting().map(|_| c.player)
    };
    if helper.is_some_and(|helper| s.players().contains(helper))
        && before == Some(&super::decision(s, t, sink, c)?)
    {
        return Ok(());
    }
    let mut again = *c;
    if again.assisting().is_some() {
        let _ = again.end_assist(caster);
    }
    // Before the payment, so that the help of the players who are left counts.
    again.step = CastStep::AssistHelper;
    let entry = top(s);
    let cost = total_cost(s, t, entry, &again)?;
    if !Payability::of(s, t, entry).covers(s, t, &again, entry, cost)? {
        return departed::take_back(s, t, sink, &again);
    }
    s.settle_question();
    pay_total(s, t, sink, again)
}

/// The mana that another player paid for assist to cast the spell in `slot`.
#[inline]
pub(super) fn paid_for<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> u8 {
    if !t.can(Capability::Assist) {
        return 0;
    }
    s.assisted_by(slot).map_or(0, |(_, mana)| mana)
}

/// What is noted on the card in `slot` of a cast that was undone ([`State::undone_assist`]), as it is
/// cast again: the spell keeps it, so that the same help isn't asked for once more.
#[inline]
pub(super) fn undone_before<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> Option<u8> {
    if t.can(Capability::Assist) {
        s.undone_assist(slot)
    } else {
        None
    }
}
