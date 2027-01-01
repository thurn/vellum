//! Exile ([CR 701.13](https://yawgatog.com/resources/magic-rules/#R70113)).
//!
//! Implements: CR 701.13, CR 702.85a

use std::cell::Cell;

use vellum_card::{Amount, Effect, ExileMatch, Filter, Objects, Players, Types};

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue};
use crate::replacement::event::Reason;
use crate::state::ObjectRef;
use crate::state::{Zone, ZoneKey};
use crate::table::Capability;
use crate::{stack, zones};
use vellum_kernel::reference::Library;

mod cascade_lands;

/// Exiles a set of objects simultaneously
/// ([CR 701.13a](https://yawgatog.com/resources/magic-rules/#R70113a)): "To exile an object,
/// move it to the exile zone from wherever it is." A spell among them leaves the stack
/// without resolving. `player`, who performs the instruction, takes those that leave a shared
/// library or graveyard.
pub fn exile<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    objects: Bitboard<L::Slot>,
) -> Result<(), Full> {
    let rest = stack::unstack(game, objects, Zone::Exile)?;
    zones::move_all_by(game, player, rest, Zone::Exile, Reason::Exile)
}

impl<L: Layout> Run<'_, '_, L> {
    /// [`Run::now_in`] exile, for an instruction that exiled `objects`. In a game with a card that asks
    /// who controlled the ability that exiled a card, each remembers its controller. The effect of a
    /// spell is not an ability of anybody's (see CR 113.1). One that asks which player exiled it counts
    /// spells too.
    pub(crate) fn now_exiled(&mut self, objects: Bitboard<L::Slot>) -> Result<Outcome<L>, Full> {
        if self.game().table.can(Capability::ReadsExilers)
            && self.resolution().entry.spell().is_none()
        {
            let you = self.you();
            self.game().state.note_exiler(objects, you)?;
        }
        if self.game().table.can(Capability::ReadsWhoExiled) {
            let you = self.you();
            self.game().state.note_who_exiled(objects, you)?;
        }
        Ok(self.now_in(objects, Zone::Exile))
    }
}

type ExiledCards<L> = <L as Layout>::Queue<ObjectRef<L>, 128>;

/// Exiles a library's top cards one at a time, including the first one that matches
/// `stop` ([CR 702.85a]): "exile cards from the top of your library until you exile a
/// nonland card whose mana value is less than this spell’s mana value." The cards retain
/// their new identities in exile so later instructions can recognize them. `reason` is
/// what the move is told as.
///
/// [CR 702.85a]: https://yawgatog.com/resources/magic-rules/#R70285a
pub(crate) fn from_top_until<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    reason: Reason,
    stop: impl Fn(&Game<'_, L>, L::Slot) -> bool,
) -> Result<(ExiledCards<L>, Option<L::Slot>), Full> {
    let mut cards = ExiledCards::<L>::default();
    loop {
        let Some(slot) = game.state.library_cards_from_top(player).next() else {
            return Ok((cards, None));
        };
        let card = game.state.object_ref(slot);
        zones::move_to_by(game, player, card, Zone::Exile, reason)?;
        if game.state.object(slot).zone() == Zone::Exile {
            cards.push(game.state.object_ref(slot))?;
            if stop(game, slot) {
                return Ok((cards, Some(slot)));
            }
        } else if game.state.card_in(card, Library).is_some() {
            return Ok((cards, None));
        }
    }
}

/// [`Effect::Exile`](vellum_card::Effect::Exile): "Exile [objects]" (CR 701.13a). The outcome
/// is the cards that are in exile.
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
) -> Result<Outcome<L>, Full> {
    // A hand is exiled even when it holds no card, so "if you do" holds.
    let did = objects.is_whole_hand();
    let objects = run.to_exile(objects);
    if objects.is_empty() {
        return Ok(Outcome {
            did,
            ..Outcome::NOTHING
        });
    }
    run.remember(objects)?;
    let found = run.with_piles(objects);
    let taker = run.taker();
    let permanents = run.permanents_to_exile(objects)?;
    let before = run.tokens_in(found);
    exile(run.game(), taker, objects)?;
    let exiled = run.now_exiled(found)?;
    let mut outcome = run.moved_from(exiled, found, before);
    outcome.exiled_nontokens = run.keep_exiled_permanents(&permanents);
    run.keep_exiled(outcome.objects);
    Ok(outcome)
}

/// [`Bring::ExileNoting`](vellum_card::Bring::ExileNoting): exiles `objects` as [`instruction`]
/// does, and each card among them keeps the counters it had as a permanent
/// ([`State::note_counters`](crate::state::State::note_counters)). They are read before anything
/// moves, since a new object has none (see CR 122.2).
#[cold]
#[inline(never)]
pub(crate) fn noting_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
) -> Result<Outcome<L>, Full> {
    let s = run.state();
    let had: Vec<_> = (run
        .to_exile(objects)
        .one_per_stack()
        .sorted(|slot| slot)
        .into_iter())
    .filter(|&slot| s.object(slot).on_battlefield())
    .map(|slot| (slot, s.counters(slot).iter().collect::<Vec<_>>()))
    .collect();
    let outcome = instruction(run, objects)?;
    for (slot, counters) in had {
        if outcome.objects.contains(slot) {
            run.game().state.note_counters(slot, &counters)?;
        }
    }
    Ok(outcome)
}

/// [`Effect::ExileUntil`]: "exile cards from the top of [player]'s library until you exile
/// [a matching card]", then an instruction on that card. Runs `when_found` on the matching
/// card, then makes the outcome the exiled cards that are still in exile, with the
/// triggering spell where it was exiled too ([CR 702.85a]): "all cards exiled this way that weren’t cast".
///
/// [CR 702.85a]: https://yawgatog.com/resources/magic-rules/#R70285a
pub(crate) fn until_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Players,
    matching: ExileMatch,
    when_found: &'static Effect,
) -> Result<Outcome<L>, Stop> {
    let Some(player) = run.one(player) else {
        return Ok(Outcome::NOTHING);
    };
    let mut original = None;
    // The cards that match, where several are wanted.
    let mut several = None;
    let (cards, found) = match matching {
        ExileMatch::Cards { filter, count } => {
            let (cards, matched) = until_counted(run, player, filter, count)?;
            several = Some(matched);
            (cards, None)
        }
        ExileMatch::Card { filter, below } => {
            let below = below.map(|below| run.scene().value(below)).transpose()?;
            let shared = (filter.shares_card_type_with())
                .map(|objects| u32::from(run.scene().types_among(objects).0));
            // Only the resolution knows the object that "a different name than that spell" compares
            // with, so the cards of the library that pass are found before any of them moves.
            let named = (shared.is_none() && filter.compares_names()).then(|| {
                let library = run.state().zone(ZoneKey::Of(player, Zone::Library));
                run.scene().passing(library, filter)
            });
            let (game, resolving) = run.resolving();
            let words = resolving.words(game);
            let you = resolving.entry.controller();
            let x = shared.unwrap_or_else(|| {
                vellum_kernel::UnsignedNumber::to_u32_saturating(resolving.entry.x)
            });
            from_top_until(game, player, Reason::Exile, |game, slot| {
                below.is_none_or(|below| {
                    i64::try_from(game.state.mana_value(game.table, slot)).unwrap_or(i64::MAX)
                        < below
                }) && named.map_or_else(
                    || filter.matches_x(game.state, game.table, slot, you, &words, x),
                    |named| named.contains(slot),
                )
            })?
        }
        ExileMatch::SharesTypeWithTriggeringSpell => {
            let types = triggering_spell_types(run);
            let spell = instruction(run, Objects::TriggeredOnIn(Zone::Stack))?.objects;
            original =
                (run.state().each_token(spell).sole()).map(|slot| run.state().object_ref(slot));
            from_top_until(run.game(), player, Reason::Exile, |game, slot| {
                game.state.types(game.table, slot).intersects(types)
            })?
        }
        ExileMatch::TotalManaValue(least) => {
            // See CR 202.3a: a card with no mana cost, such as a land, adds 0.
            let total = core::cell::Cell::new(0u64);
            from_top_until(run.game(), player, Reason::Exile, |game, slot| {
                let value = game.state.mana_value(game.table, slot);
                total.set(total.get().saturating_add(value));
                total.get() >= u64::from(least)
            })?
        }
    };
    let exiled = (cards.iter()).filter_map(|&card| run.state().current(card));
    let exiled = exiled.map(|card| card.reference().slot).collect();
    run.now_exiled(exiled)?;
    cascade_lands::offer(run, player, cards.as_slice())?;
    let found = several.unwrap_or_else(|| found.map_or(Bitboard::EMPTY, Bitboard::single));
    if !found.is_empty() {
        run.carry_out_after(Outcome::acted_on(run.state(), found), when_found)?;
    }
    let s = run.state();
    let exiled: Bitboard<L::Slot> = cards
        .iter()
        .copied()
        .chain(original)
        .filter_map(|card| s.current(card))
        .map(|card| card.reference().slot)
        .collect();
    run.keep_exiled(exiled);
    Ok(Outcome::acted_on(run.state(), exiled))
}

/// [`Bring::ExileUntilToHand`](vellum_card::Bring::ExileUntilToHand): "exile cards from the
/// top of your library until you exile a nonland card, then put that card into your hand. If
/// the card's mana value is 4 or greater, repeat this process"
/// (see [CR 608.2c](https://yawgatog.com/resources/magic-rules/#R6082c)): "The controller of
/// the spell or ability follows its instructions in the order written." A library with no
/// such card left is exiled whole and the process ends
/// (see [CR 609.3](https://yawgatog.com/resources/magic-rules/#R6093)): "it does only as much
/// as possible." The outcome is the cards that reached the hand, and their number.
#[cold]
#[inline(never)]
pub(crate) fn until_to_hand_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Players,
    hit: Filter,
    repeat_at: u8,
) -> Result<Outcome<L>, Stop> {
    let Some(player) = run.one(player) else {
        return Ok(Outcome::NOTHING);
    };
    let (game, resolving) = run.resolving();
    let words = resolving.words(game);
    let you = resolving.entry.controller();
    let x = vellum_kernel::UnsignedNumber::to_u32_saturating(resolving.entry.x);
    let mut drawn = Bitboard::EMPTY;
    let mut exiled = Bitboard::EMPTY;
    let mut number = 0u32;
    loop {
        let (cards, found) = from_top_until(game, player, Reason::Exile, |game, slot| {
            hit.matches_x(game.state, game.table, slot, you, &words, x)
        })?;
        for &card in cards.iter() {
            exiled.insert(card.slot);
        }
        let Some(slot) = found else { break };
        // Read in exile, where the card has its printed mana value (see CR 202.3).
        let repeats = game.state.mana_value(game.table, slot) >= u64::from(repeat_at);
        let card = game.state.object_ref(slot);
        zones::move_to_by(game, player, card, Zone::Hand, Reason::Effect)?;
        game.state.end_event();
        exiled.remove(slot);
        if game.state.object(slot).zone() == Zone::Hand {
            drawn.insert(slot);
            number += 1;
        }
        if !repeats {
            break;
        }
    }
    run.now_exiled(exiled)?;
    Ok(Outcome::of(drawn, number)?)
}

/// Exiles cards from the top of `player`'s library until `count` of them pass `filter`
/// ([`ExileMatch::Cards`]), and returns every card exiled and the matching ones. A library with
/// fewer is exiled whole.
#[cold]
#[inline(never)]
fn until_counted<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    filter: Filter,
    count: Amount,
) -> Result<(ExiledCards<L>, Bitboard<L::Slot>), Full> {
    // Read before anything is exiled (see CR 608.2h).
    let wanted = run.scene().count_amount(count)?;
    if wanted == 0 {
        return Ok((ExiledCards::<L>::default(), Bitboard::EMPTY));
    }
    let (game, resolving) = run.resolving();
    let words = resolving.words(game);
    let you = resolving.entry.controller();
    let x = vellum_kernel::UnsignedNumber::to_u32_saturating(resolving.entry.x);
    let matched = Cell::new((Bitboard::EMPTY, 0));
    let (cards, _) = from_top_until(game, player, Reason::Exile, |game, slot| {
        let (mut slots, mut found) = matched.get();
        if filter.matches_x(game.state, game.table, slot, you, &words, x) {
            slots.insert(slot);
            found += 1;
            matched.set((slots, found));
        }
        found >= wanted
    })?;
    Ok((cards, matched.get().0))
}

/// The types of the spell the ability triggered on, read as it is on the stack or as it
/// last was there (see [CR 608.2h]): "if it’s no longer in that zone ... the effect uses the
/// object’s last known information."
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
fn triggering_spell_types<L: Layout>(run: &Run<'_, '_, L>) -> Types {
    let scene = run.scene();
    let Some(spell) = scene.subject.info.object else {
        return Types::NONE;
    };
    let s = scene.s;
    match s.spell(spell) {
        Some(on_stack) => s.types(scene.t, on_stack.slot()),
        None => (s.departed_spell(spell)).map_or(Types::NONE, |known| known.types),
    }
}
