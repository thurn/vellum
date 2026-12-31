//! What happens at once after damage is prevented or replaced: life gained, tokens created, cards
//! exiled, permanents sacrificed, or damage a spell deals.
//!
//! Implements: none. Part of the prevention effects that its parent module applies.

use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret;
use crate::layout::Layout;
use crate::replacement::event::{Dealers, Recipient};
use crate::replacement::event::{LossCause, Reason};
use crate::resolution::Resolution;
use crate::state::{ObjectRef, Zone, ZoneKey};
use crate::zones::counters::{self, Putter};
use crate::zones::tokens::stack::split_one;
use vellum_kernel::Number as _;
use vellum_kernel::UnsignedNumber as _;
use vellum_kernel::reference::Permanent;

use super::{Cards, CounterChange, On, Prevented, Row, Then, trigger_for, waiting};
use crate::bitboard::Bitboard;
use crate::card::ObjectAbility;
use crate::layout::Queue as _;
use crate::state::{CounterKind, State};

impl<L: Layout> Prevented<L> {
    /// Adds what `then` does for `amount` damage that `ability` of the permanent `by` replaced.
    /// Damage other than combat damage is dealt to each token of a stack, each of which replaces its
    /// own, as in [`super::reflexive`].
    pub(super) fn for_each_dealt(
        &mut self,
        game: &Game<'_, L>,
        (by, ability): (L::Slot, ObjectAbility),
        then: Then<L>,
        (amount, combat): (L::Count, bool),
    ) -> Result<(), Full> {
        let s = game.state();
        let dealt = if combat { 1 } else { s.multiplicity(by) };
        let amount = amount.to_u64().checked_mul(dealt);
        let amount = amount
            .and_then(L::Count::try_from_u64)
            .ok_or_else(Full::here)?;
        let by = (s.object_ref(by), s.controller(by));
        self.then(by, ability, then, amount)
    }
}

/// Only shields that prevented the same damage share the splits of its source stacks.
/// Damage they deal in turn has its own sources (see CR 615.5, "the rest of the effect
/// takes place immediately afterward").
pub(super) fn follow_ups<L: Layout>(
    game: &mut Game<'_, L>,
    rows: &[Option<Cards<L>>],
) -> Result<(), Full> {
    let outer = std::mem::take(&mut game.sink.reflected_parts);
    let result = rows
        .iter()
        .flatten()
        .try_for_each(|cards| follow_up(game, cards));
    game.sink.reflected_parts = outer;
    result
}

/// Carries out what follows for the damage that one ability or shield prevented.
fn follow_up<L: Layout>(game: &mut Game<'_, L>, cards: &Cards<L>) -> Result<(), Full> {
    if let Then::Trigger(on, times) = cards.then {
        trigger_for(game, cards, on, times)?;
        return Ok(());
    }
    if let Then::Offer(_, on, target) = cards.then {
        offer_damage(game, cards, on, target)?;
        return Ok(());
    }
    if let Then::Deal(_, on, to) = cards.then {
        deal_prevented(game, cards, on, to)?;
        return Ok(());
    }
    if let Then::GainLife = cards.then {
        gain_life(game, cards)?;
        return Ok(());
    }
    if let Then::Mill(players) = cards.then {
        if let Some(by) = cards.by {
            game.sink.enter_source(|| by);
        }
        let done = crate::actions::mill::mill_each(game, players, cards.amount);
        if cards.by.is_some() {
            game.sink.leave();
        }
        return done.map(|_| ());
    }
    if let Then::Create(token) = cards.then {
        create_tokens(game, cards, token)?;
        return Ok(());
    }
    if let Then::CarryOut(on, _, carried) = cards.then {
        carry_out(game, cards, on, carried)?;
        return Ok(());
    }
    for player in game.state.players_in_turn_order(game.state.players()) {
        let times = match cards.then {
            Then::ExileTop(players)
            | Then::ExileFromGraveyard(players)
            | Then::ExileFromGraveyardOrLose(players, _) => u8::from(players.contains(player)),
            Then::BothDraw(that) => u8::from(player == cards.you) + u8::from(player == that),
            Then::Mill(_)
            | Then::Trigger(..)
            | Then::CarryOut(..)
            | Then::Sacrifice
            | Then::GainLife
            | Then::Create(_)
            | Then::Offer(..)
            | Then::Deal(..)
            | Then::Draw(_) => 0,
        };
        for _ in 0..times {
            if let Some(by) = cards.by {
                game.sink.enter_source(|| by);
            }
            let done = match cards.then {
                Then::ExileTop(_) => exile_top(game, player, cards.amount),
                Then::ExileFromGraveyard(_) => {
                    exile_from_graveyard(game, cards.by, player, cards.amount)
                }
                Then::ExileFromGraveyardOrLose(_, on) => {
                    exile_from_graveyard_or_lose(game, (cards.by, on), player, cards.amount)
                }
                Then::BothDraw(_)
                | Then::Mill(_)
                | Then::Draw(_)
                | Then::Trigger(..)
                | Then::CarryOut(..)
                | Then::Sacrifice
                | Then::GainLife
                | Then::Create(_)
                | Then::Offer(..)
                | Then::Deal(..) => crate::zones::drawing::draw(game, player, cards.amount),
            };
            if cards.by.is_some() {
                game.sink.leave();
            }
            done?;
        }
    }
    Ok(())
}

/// "If damage is prevented this way, [effect]": carries out the body of the ability `on` as a
/// resolution carries out instructions, though nothing is on the stack. The card table refuses a
/// body that asks something (`vellum_card`'s check of [`vellum_card::Replacement::IF_PREVENTED`]).
/// The body reads `carried` as [`vellum_card::Objects::Carried`].
#[allow(
    clippy::disallowed_methods,
    reason = "the ability is one printed on the face whose ability made the shield"
)]
fn carry_out<L: Layout>(
    game: &mut Game<'_, L>,
    row: &Cards<L>,
    on: On<L>,
    carried: Option<ObjectRef<L>>,
) -> Result<(), Full> {
    let ability = &game.table.def(on.card).face(on.face).abilities[on.ability.index()];
    crate::coverage::hit(ability);
    if ability.kind() == vellum_card::AbilityKind::Triggered {
        // "Whenever damage from a creature is prevented this way": queue a separate triggered
        // ability for each prevented creature source (see CR 615.5; see CR 603.12).
        let Some(source) = carried else {
            return Ok(());
        };
        if !crate::replacement::damage::accepts_source(
            game.state,
            game.table,
            vellum_card::Filter::Types(vellum_card::Types::CREATURE),
            source,
            row.you,
            &vellum_card::Words::NONE,
        ) {
            return Ok(());
        }
        let pending = crate::state::PendingTrigger {
            of: crate::state::AbilityRef {
                source: row.by,
                card: on.card,
                face: on.face,
                ability: crate::state::TriggeredAbility::own(on.ability),
                controller: row.you.into(),
            },
            info: crate::state::TriggerInfo::new(Some(source), row.you, row.amount),
            words: None,
            batch: Default::default(),
        };
        crate::stack::trigger::enqueue(game.state, game.table, pending)?;
        return Ok(());
    }
    let mut trigger = waiting(row, on);
    trigger.info.object = carried;
    let mut resolution = Resolution::of_trigger(&trigger, ability);
    if let Some(by) = row.by {
        game.sink.enter_source(|| by);
    }
    let flow = interpret::resolve_apart(game, &mut resolution);
    if row.by.is_some() {
        game.sink.leave();
    }
    interpret::finish(game, flow).map(|_| ())
}

/// `player` exiles `amount` cards from the top of their library, or all of it where it holds
/// fewer (see CR 615.12).
pub(super) fn exile_top<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    amount: L::Count,
) -> Result<(), Full> {
    let held = u32::try_from(game.state.library(player).len()).unwrap_or(u32::MAX);
    let count = u32::try_from(amount.to_u64()).unwrap_or(u32::MAX).min(held);
    let top = crate::zones::library::top(game.state, player, count);
    crate::zones::move_all_by(game, player, top, Zone::Exile, Reason::Effect)
}

/// `player` exiles `amount` cards of their choice from their graveyard for the ability of the
/// permanent `by`, or all of it where it holds no more, which asks nothing (see [CR 609.3]): "If an
/// effect attempts to do something impossible, it does only as much as possible."
///
/// [CR 609.3]: https://yawgatog.com/resources/magic-rules/#R6093
pub(super) fn exile_from_graveyard<L: Layout>(
    game: &mut Game<'_, L>,
    by: Option<ObjectRef<L>>,
    player: Seat,
    amount: L::Count,
) -> Result<(), Full> {
    use crate::decision::{Decision, DecisionKind, collapse};
    use vellum_card::{Prompt, Purpose};
    let s = &*game.state;
    let held = s.only_cards(s.zone(ZoneKey::Of(player, Zone::Graveyard)));
    let count = u32::try_from(amount.to_u64()).unwrap_or(u32::MAX);
    let mut picked = Bitboard::EMPTY;
    if s.unstacked(held).count() <= count {
        picked = held;
    }
    while game.state.unstacked(picked).count() < count.min(game.state.unstacked(held).count()) {
        let left = u16::try_from(count - game.state.unstacked(picked).count()).unwrap_or(u16::MAX);
        let mut choice = Decision::objects(
            player,
            DecisionKind::ChooseObject,
            collapse(game.state, held & !picked),
            Prompt::new(Purpose::ExileCost).most(left),
        );
        if let Some(by) = by.filter(|&by| game.state.is_current(by)) {
            choice = choice.about(Bitboard::single(by.slot));
        }
        let answer = crate::replacement::answer(game.state, game.sink, &choice)?;
        picked.insert((choice.candidates.object(answer)).expect("a card offered to exile"));
    }
    crate::zones::move_all_by(game, player, picked, Zone::Exile, Reason::Effect)
}

/// Has the controller of each permanent whose damage was replaced sacrifice that many permanents
/// ([`Then::Sacrifice`]). The players choose in turn order, and then all that was chosen is
/// sacrificed at once (see [CR 101.4]): "the active player ... makes any choices required, then the
/// next player in turn order ... Then the actions happen simultaneously."
///
/// They leave as the damage of the same time is dealt, so none of them is there to see it: their
/// abilities that triggered on it, which are not among the `waiting` that triggered before, are
/// discarded, as the ruling on the card that says this has it.
///
/// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
pub(super) fn sacrifices<L: Layout>(
    game: &mut Game<'_, L>,
    rows: &[Option<Cards<L>>],
    waiting: usize,
) -> Result<(), Full> {
    let rows = rows
        .iter()
        .flatten()
        .filter(|row| row.then == Then::Sacrifice);
    let Some(first) = rows.clone().next() else {
        return Ok(());
    };
    crate::continuous::layers::refresh(game.state, game.table, game.sink)?;
    let mut picked = Bitboard::EMPTY;
    for player in game.state.players_in_turn_order(game.state.players()) {
        for row in rows.clone().filter(|row| row.you == player) {
            choose_sacrifices(game, row, &mut picked)?;
        }
    }
    let (s, t) = (&*game.state, game.table);
    let gone: Vec<_> = (picked.one_per_stack().sorted(|slot| slot).into_iter())
        .map(|slot| s.object_ref(slot))
        .collect();
    game.state.discard_triggers_since(waiting, &|trigger| {
        (trigger.of.source).is_some_and(|source| gone.contains(&source))
            && (crate::stack::trigger::ability(t, &trigger.of).trigger())
                .is_some_and(|on| on.event.is_damage())
    });
    if let Some(by) = first.by {
        game.sink.enter_source(|| by);
    }
    let permanents = game.state.permanents_in(picked);
    let done = crate::actions::sacrifice::sacrifice_all(game, permanents);
    if first.by.is_some() {
        game.sink.leave();
    }
    done
}

/// Adds to `picked` the permanents that the controller of `row` chooses to sacrifice for it, or all
/// they still have where that is no more, which asks nothing (see [CR 609.3]): "If an effect
/// attempts to do something impossible, it does only as much as possible." Each token of a stack is
/// a permanent of its own.
///
/// [CR 609.3]: https://yawgatog.com/resources/magic-rules/#R6093
fn choose_sacrifices<L: Layout>(
    game: &mut Game<'_, L>,
    row: &Cards<L>,
    picked: &mut Bitboard<L::Slot>,
) -> Result<(), Full> {
    use crate::decision::{Decision, DecisionKind, collapse};
    use vellum_card::{Prompt, Purpose};
    let s = &*game.state;
    let theirs = (s.in_zone(Zone::Battlefield)).filter(|slot| s.controller(slot) == row.you);
    let mut able = crate::continuous::rule_change::sacrificable(s, game.table, theirs) & !*picked;
    let mut left = row.amount.to_u64();
    if s.each_token(able).count() <= left {
        *picked |= able;
        return Ok(());
    }
    while left > 0 {
        let mut choice = Decision::objects(
            row.you,
            DecisionKind::ChooseObject,
            collapse(game.state, able),
            Prompt::new(Purpose::Sacrifice).most(u16::try_from(left).unwrap_or(u16::MAX)),
        );
        if let Some(by) = row.by.filter(|&by| game.state.is_current(by)) {
            choice = choice.about(Bitboard::single(by.slot));
        }
        let answer = crate::replacement::answer(game.state, game.sink, &choice)?;
        let slot = (choice.candidates.object(answer)).expect("a permanent offered");
        let one = crate::zones::tokens::stack::split_one(game.state, game.sink, slot)?;
        if one == slot {
            able.remove(slot);
        }
        picked.insert(one);
        left -= 1;
    }
    Ok(())
}

/// [`exile_from_graveyard`] for "exile that many cards from your graveyard instead. If you can't, you
/// lose the game": a player whose graveyard holds fewer than `amount` cards exiles them all (see CR
/// 609.3) and then loses the game by the ability `on` of the permanent `by`.
fn exile_from_graveyard_or_lose<L: Layout>(
    game: &mut Game<'_, L>,
    (by, on): (Option<ObjectRef<L>>, On<L>),
    player: Seat,
    amount: L::Count,
) -> Result<(), Full> {
    let s = &*game.state;
    let held = s.only_cards(s.zone(ZoneKey::Of(player, Zone::Graveyard)));
    let short = u64::from(s.unstacked(held).count()) < amount.to_u64();
    exile_from_graveyard(game, by, player, amount)?;
    if short {
        let cause = LossCause::Effect {
            source: by,
            card: on.card,
            face: on.face,
            ability: Some(vellum_card::FaceAbility::Own(on.ability)),
        };
        crate::game::ending::lose_for(game, crate::PlayerSet::only(player), cause)?;
    }
    Ok(())
}

/// Has the controllers of the sources whose damage was prevented draw their cards
/// ([`Then::Draw`]). When several players draw, each draws all of theirs in turn order
/// (see CR 121.2c), which matters where they share a library.
pub(super) fn sources_draw<L: Layout>(
    game: &mut Game<'_, L>,
    rows: &[Option<Cards<L>>],
) -> Result<(), Full> {
    let draws = |row: &Cards<L>| matches!(row.then, Then::Draw(_));
    if !rows.iter().flatten().any(draws) {
        return Ok(());
    }
    for player in game.state.players_in_turn_order(game.state.players()) {
        for row in rows.iter().flatten() {
            if row.then != Then::Draw(player) {
                continue;
            }
            if let Some(by) = row.by {
                game.sink.enter_source(|| by);
            }
            let done = crate::zones::drawing::draw(game, player, row.amount);
            if row.by.is_some() {
                game.sink.leave();
            }
            done?;
        }
    }
    Ok(())
}

/// Puts the counters of `row` on `permanent` or removes them from it. Of a stack of tokens that was
/// dealt combat damage, only the tokens that were dealt it change ([`Row::lethal`]).
pub(super) fn change_counters<L: Layout>(
    game: &mut Game<'_, L>,
    row: &Row<L>,
    permanent: Permanent<L>,
    you: Seat,
) -> Result<(), Full> {
    let Some(lethal) = row.lethal else {
        return change_each(game, row, permanent, row.amount, you);
    };
    for (tokens, each) in dealt_tokens(game, permanent, row.amount, lethal.get())? {
        change_each(game, row, tokens, each, you)?;
    }
    Ok(())
}

/// Changes the counters of `on`, each token of which was dealt `amount` damage, as `row` says.
fn change_each<L: Layout>(
    game: &mut Game<'_, L>,
    row: &Row<L>,
    on: Permanent<L>,
    amount: L::Count,
    you: Seat,
) -> Result<(), Full> {
    let held = game.state.counters_of(on.slot(), row.kind);
    let (most, trigger) = match row.change {
        CounterChange::Add => {
            return counters::add(game, on, row.kind, amount, Putter::effect(you));
        }
        CounterChange::RemoveOne => (L::Count::ONE, None),
        CounterChange::RemoveThatMany(trigger) => (amount, trigger),
        CounterChange::RemoveAndGiveEach(_) => (amount, None),
    };
    // All the damage is prevented however few counters there are, and the ability
    // counts only those removed. It triggers when one or more are (see CR 603.12).
    counters::remove(game, on, row.kind, most.min(held), Some(you))?;
    // An effect may say that they can't be removed, and then none were.
    let removed = held - game.state.counters_of(on.slot(), row.kind);
    if removed.is_zero() {
        return Ok(());
    }
    if let CounterChange::RemoveAndGiveEach(kind) = row.change {
        return give_each_player(game, on, kind, removed, you);
    }
    let Some((ability, times)) = trigger else {
        return Ok(());
    };
    // Each token that was dealt combat damage has an ability of its own that triggers.
    let times = if row.lethal.is_some() {
        game.state.multiplicity(on.slot())
    } else {
        times
    };
    let cards = Cards {
        by: Some(on.into()),
        you,
        ability: row.ability,
        then: Then::Trigger(ability, times),
        amount: removed,
    };
    trigger_for(game, &cards, ability, times)
}

/// Gives each player `removed` counters of `kind`, by the ability of `on` that removed as many from
/// it, which `you` controls. Each token of a stack has an ability of its own that does.
#[cold]
#[inline(never)]
fn give_each_player<L: Layout>(
    game: &mut Game<'_, L>,
    on: Permanent<L>,
    kind: CounterKind,
    removed: L::Count,
    you: Seat,
) -> Result<(), Full> {
    for _ in 0..game.state.multiplicity(on.slot()) {
        for player in game.state.players_in_turn_order(game.state.players()) {
            counters::give_player_counters(game, player, you, kind, removed)?;
        }
    }
    Ok(())
}

/// Some tokens of a stack, and the damage each of them was dealt.
type Dealt<L> = (Permanent<L>, <L as Layout>::Count);

/// Splits the stack `tokens` by which of them were dealt the `amount` combat damage that was
/// prevented, `lethal` of which would have killed each. As many tokens as it could have killed are
/// dealt that much each. The rest is dealt to one more, or to one of them where it could have
/// killed them all. Returns each group of tokens with what each token of the group was dealt.
#[cold]
#[inline(never)]
pub(super) fn dealt_tokens<L: Layout>(
    game: &mut Game<'_, L>,
    tokens: Permanent<L>,
    amount: L::Count,
    lethal: u64,
) -> Result<Vec<Dealt<L>>, Full> {
    let (stack, total) = (tokens.slot(), amount.to_u64());
    let size = game.state.multiplicity(stack);
    let killed = size.min(total / lethal);
    let rest = total - killed * lethal;
    let mut groups = Vec::new();
    if rest > 0 {
        let one = split_one(game.state, game.sink, stack)?;
        let each = if killed == size { lethal } else { 0 };
        groups.push((one, each + rest));
    }
    let full = killed - u64::from(rest > 0 && killed == size);
    if full > 0 {
        let left = game.state.multiplicity(stack);
        let slot = if full < left {
            game.state.split_token_stack(game.sink, stack, full)?
        } else {
            stack
        };
        groups.push((slot, lethal));
    }
    (groups.into_iter())
        .map(|(slot, each)| {
            let token = game.state.permanent_at(slot);
            let token = token.expect("a token split from a stack on the battlefield");
            let each = L::Count::try_from_u64(each).ok_or_else(Full::here)?;
            Ok((token, each))
        })
        .collect()
}

/// The controller of the permanent with the ability gains life equal to the damage prevented, even
/// if that permanent has left since.
pub(super) fn gain_life<L: Layout>(game: &mut Game<'_, L>, row: &Cards<L>) -> Result<(), Full> {
    let amount = row.amount.to_layout().ok_or_else(Full::here)?;
    by_the_permanent(game, row, |game| {
        crate::game::life::gain_by(game, row.you, row.you, amount)
    })
}

/// The controller of the permanent with the ability creates one `token` for each 1 damage
/// prevented, all at the same time, even if that permanent has left since.
pub(super) fn create_tokens<L: Layout>(
    game: &mut Game<'_, L>,
    row: &Cards<L>,
    token: crate::zones::tokens::ReadToken,
) -> Result<(), Full> {
    use crate::zones::tokens;
    let what = token.made(game.state, game.table)?;
    by_the_permanent(game, row, |game| {
        tokens::create(
            game,
            row.you,
            what,
            row.amount,
            tokens::TokenEntry::default(),
        )
        .map(|_| ())
    })
}

/// Does what follows for `row` as something the permanent with the ability causes.
fn by_the_permanent<L: Layout>(
    game: &mut Game<'_, L>,
    row: &Cards<L>,
    does: impl FnOnce(&mut Game<'_, L>) -> Result<(), Full>,
) -> Result<(), Full> {
    if let Some(by) = row.by {
        game.sink.enter_source(|| by);
    }
    let done = does(game);
    if row.by.is_some() {
        game.sink.leave();
    }
    done
}

/// The spell deals new damage immediately after the prevention (CR 615.5), and is itself the
/// source of that damage (see CR 120.7). The target was checked on resolution (see CR 608.2b).
/// A zone change makes it a new object (see CR 400.7), even if the same card is back.
#[allow(
    clippy::disallowed_methods,
    reason = "the shield identifies its printed rider"
)]
pub(super) fn offer_damage<L: Layout>(
    game: &mut Game<'_, L>,
    row: &Cards<L>,
    on: On<L>,
    target: ObjectRef<L>,
) -> Result<(), Full> {
    use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
    use vellum_card::{Prompt, Purpose};
    let Some(spell) = row.by else { return Ok(()) };
    if row.amount.is_zero() || !can_be_dealt(game.state, target) {
        return Ok(());
    }
    crate::coverage::hit(&game.table.def(on.card).face(on.face).abilities[on.ability.index()]);
    let mut options = L::Queue::<Opt<L>, OPTIONS>::default();
    options.push(Opt::Yes)?;
    options.push(Opt::No)?;
    let count = u16::try_from(row.amount.to_u64()).unwrap_or(u16::MAX);
    let choice = Decision::options(
        row.you,
        DecisionKind::YesNo,
        options,
        Prompt::new(Purpose::MayDamage).count(count),
    )
    .about(Bitboard::single(target.slot));
    let answer = crate::replacement::answer(game.state, game.sink, &choice)?;
    if choice.candidates.option(answer) == Some(Opt::Yes) {
        spell_deals(game, spell, Recipient::Permanent(target), row.amount)?;
    }
    Ok(())
}

/// Whether damage can be dealt to `target`: it is on the battlefield as the object it was, and a
/// creature, a planeswalker or a battle now (see CR 120.1).
fn can_be_dealt<L: Layout>(s: &State<L>, target: ObjectRef<L>) -> bool {
    use vellum_card::Types;
    let dealt = Types::CREATURE.union(Types::PLANESWALKER);
    s.permanent(target).is_some()
        && s.derived(target.slot)
            .types
            .intersects(dealt.union(Types::BATTLE))
}

/// Has `spell` deal its damage after the original event (CR 615.5). Even when several sources
/// dealt that damage, this hit triggers on its own.
fn spell_deals<L: Layout>(
    game: &mut Game<'_, L>,
    spell: ObjectRef<L>,
    to: Recipient<L>,
    amount: L::Count,
) -> Result<(), Full> {
    let together = game.state.deals_at_once();
    game.state.set_dealing_at_once(false);
    game.sink.enter_source(|| spell);
    // Another shield may prevent part of this, and what it does comes after the rest is dealt.
    let mut prevented = Prevented::while_replacing(game);
    let kept = prevented.as_mut();
    let result = crate::combat::damage::dealt(game, spell, to, amount, false, false, kept);
    game.sink.leave();
    game.state.set_dealing_at_once(together);
    let (dealt, to, _) = result?;
    let mut total = crate::stack::trigger::damage::SourceTotal::new(spell);
    total.add(to, dealt, Dealers::ONE)?;
    crate::combat::damage::dealt_in_all(game, &total)?;
    prevented.map_or(Ok(()), |prevented| prevented.put(game))
}

/// "If damage is prevented this way, [this] deals that much damage to any target", or "to that source's
/// controller": the spell deals it to its second target or that player with no choice for anyone (see CR 615.5). The target was checked as the
/// spell resolved, so protection from being targeted gained since changes nothing. A permanent that
/// has left, or a player who has left the game, is dealt none.
#[allow(
    clippy::disallowed_methods,
    reason = "the shield identifies its printed rider"
)]
pub(super) fn deal_prevented<L: Layout>(
    game: &mut Game<'_, L>,
    row: &Cards<L>,
    on: Option<On<L>>,
    to: Recipient<L>,
) -> Result<(), Full> {
    let dealt = match to {
        Recipient::Permanent(target) => can_be_dealt(game.state, target),
        Recipient::Player(player) => game.state.players().contains(player),
    };
    let Some(spell) = row.by.filter(|_| dealt) else {
        return Ok(());
    };
    if let Some(on) = on {
        crate::coverage::hit(&game.table.def(on.card).face(on.face).abilities[on.ability.index()]);
    }
    spell_deals(game, spell, to, row.amount)
}

/// Has a spell deal `damage`, to which every effect has applied, because of the damage another source
/// deals at the same time ([`Prevented::aside`]).
pub(super) fn deal_aside<L: Layout>(
    game: &mut Game<'_, L>,
    damage: &super::super::Damage<L>,
) -> Result<(), Full> {
    if damage.amount.is_zero() {
        return Ok(());
    }
    let together = game.state.deals_at_once();
    game.state.set_dealing_at_once(false);
    game.sink.enter_source(|| damage.source);
    let dealt = crate::combat::damage::deal_replaced(game, damage);
    game.sink.leave();
    game.state.set_dealing_at_once(together);
    dealt?;
    let mut total = crate::stack::trigger::damage::SourceTotal::new(damage.source);
    total.add(damage.to, damage.amount, Dealers::ONE)?;
    crate::combat::damage::dealt_in_all(game, &total)
}
