//! Drawing a card ([CR 121]).
//!
//! [CR 121]: https://yawgatog.com/resources/magic-rules/#R121
//!
//! Implements: CR 121

use vellum_card::{Amount, Behavior, Effect, Players, Prompt, Purpose, SpecIx};

use crate::bitboard::Bitboard;
#[cfg(doc)]
use crate::card::Replaced;
use crate::card::{Ability, Stop};
use crate::card::{AbilityIx, FaceAbility};
use crate::continuous::rule_change;
use crate::decision::{Answers, Choice, Decision};
use crate::fixed::Full;
use crate::game::Game;
use crate::game::ending;
use crate::ids::Seat;
use crate::interpret::{self, Outcome, Run, choices};
use crate::layout::{Layout, Queue};
use crate::observation::Observation;
#[cfg(doc)]
use crate::replacement::event::Sink;
use crate::replacement::event::{Event, ReplacementKind};
use crate::replacement::{self, DrawReplacement, DrawnInstead};
use crate::resolution::Resolution;
use crate::state::TriggeredAbility;
use crate::state::{
    AbilityRef, Affects, Count, NextDraw, NextDrawAt, PendingTrigger, Target, TargetPlace,
    TriggerInfo, TurnStep,
};
use crate::table::Capability;
use vellum_kernel::format::SimultaneousDraws;
use vellum_kernel::replacement::{self as card_replacement, Instead};
use vellum_kernel::{Number as _, UnsignedNumber as _};

pub(crate) mod replaced_count;

/// A player draws cards, one at a time ([CR 121.2]): "If a player is instructed to draw multiple
/// cards, that player performs that many individual card draws." The event counts the cards
/// actually drawn, if any.
///
/// A replacement that refers to the number of cards drawn changes the whole instruction
/// first ([CR 121.2a]): "This modification occurs before considering any of the individual
/// card draws."
///
/// Each draw is offered first to the dredge abilities of cards in the player's graveyard
/// ([`replacement::dredge`]), which the player may choose one of, then to the replacement effects of
/// permanents ([`Replaced::Draw`], [`replacement::draw`]) and of resolved spells and abilities
/// ([`Effect::ReplaceNextDraw`]), an empty library or not (see [CR 614.11]):
/// "Some effects replace card draws. These effects are applied even if no cards could be drawn
/// because there are no cards in the affected player's library." What happens instead follows
/// the cards drawn before it ([`instead`]). Where it ends the game, the draws left are never
/// made. With no such permanent on the battlefield a draw reads no ability.
///
/// A card drawn remembers it until it leaves the hand or the turn ends, in a game with a card
/// that asks which cards were drawn this turn (`Memo::Drawn`). In a game with a card with
/// miracle, the first card a player draws each turn may be revealed as it is drawn, before the
/// next draw ([`crate::keywords::miracle::as_drawn`]).
///
/// Each card drawn is counted for the player this turn, and in their own draw step for that occurrence (see [CR 504.1]): "First, the active player draws a card." A replaced draw never happened
/// (see [CR 614.6]): "If an event is replaced, it never happens." Neither is a draw from an empty
/// library, which draws no card.
///
/// A draw a rule change says can't happen, as "Each opponent can't draw more than one card each
/// turn." says of a second one ([`rule_change::draws_allowed`]), is not made, and is offered to
/// no dredge ability or replacement effect (see [CR 614.17c]): "If an event can't happen, it can
/// only be replaced by a self-replacement effect (see rule 614.15). Other replacement and/or
/// prevention effects can't modify or replace it."
///
/// [CR 121.2]: https://yawgatog.com/resources/magic-rules/#R1212
/// [CR 121.2a]: https://yawgatog.com/resources/magic-rules/#R1212a
/// [CR 614.11]: https://yawgatog.com/resources/magic-rules/#R61411
/// [CR 504.1]: https://yawgatog.com/resources/magic-rules/#R5041
/// [CR 614.6]: https://yawgatog.com/resources/magic-rules/#R6146
/// [CR 614.17c]: https://yawgatog.com/resources/magic-rules/#R61417c
pub fn draw<L: Layout>(game: &mut Game<'_, L>, player: Seat, cards: L::Count) -> Result<(), Full> {
    draw_instruction(game, player, cards, None, None)
}

/// What an instruction to draw drew, for the instructions after it.
struct Drawn<L: Layout> {
    /// The cards a later instruction may name as "the card drawn": none a replacement supplied.
    cards: Bitboard<L::Slot>,
    /// How many cards the instructed players drew, as modified.
    number: u64,
}

impl<L: Layout> Drawn<L> {
    const NOTHING: Drawn<L> = Drawn {
        cards: Bitboard::EMPTY,
        number: 0,
    };

    fn outcome(self) -> Result<Outcome<L>, Full> {
        let number = L::Count::try_from_u64(self.number).ok_or(Full::here())?;
        Ok(Outcome::of_count(self.cards, number))
    }
}

/// Carry the cycled card for a cycling ability (see CR 702.29a).
///
/// The number recorded is that of every card `player` draws while the instruction is carried
/// out, those of a replacement among them: the modified event is what happens (see [CR 614.6]):
/// "If an event is replaced, it never happens. A modified event occurs instead". The cards
/// recorded are only those the instruction drew itself, unmodified, so that a later instruction
/// to reveal the drawn card cannot reveal one a replacement supplied.
///
/// [CR 614.6]: https://yawgatog.com/resources/magic-rules/#R6146
fn draw_instruction<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    cards: L::Count,
    cycled: Option<replacement::CycledDraw<L>>,
    record: Option<&mut Drawn<L>>,
) -> Result<(), Full> {
    let Some(record) = record else {
        return modified_draws(game, player, cards, cycled, None);
    };
    let before = game.sink.drawn_tally[player.index()];
    modified_draws(game, player, cards, cycled, Some(&mut record.cards))?;
    record.number += game.sink.drawn_tally[player.index()].wrapping_sub(before);
    Ok(())
}

/// [`draw_instruction`]'s draws, after any replacement of their number.
#[inline]
fn modified_draws<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    cards: L::Count,
    cycled: Option<replacement::CycledDraw<L>>,
    record: Option<&mut Bitboard<L::Slot>>,
) -> Result<(), Full> {
    let table_replacements = game.table.replaces_any();
    if table_replacements.replaces(ReplacementKind::DrawCount) {
        return replaced_count::draw_each(game, &[(player, cards)], cycled, record);
    }
    draw_cards(game, player, cards.to_u64(), cycled, record)
}

/// Draws a count that has already been offered to replacements of the whole instruction.
fn draw_cards<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    cards: u64,
    cycled: Option<replacement::CycledDraw<L>>,
    mut record: Option<&mut Bitboard<L::Slot>>,
) -> Result<(), Full> {
    let table_replacements = game.table.replaces_any();
    let dredge = game.table.can(Capability::Dredge);
    let remembers = game.table.can(Capability::DrawnMemo);
    let remembers_last = game.table.can(Capability::ReadsLastDrawn);
    let miracle = game.table.can(Capability::Miracle);
    let watched = game.table.can(Capability::WatchesDraws);
    let watches_top = game.table.looks_at_library_top();
    let turn = game.state.turn();
    let in_draw_step = turn.step() == TurnStep::Draw && game.state.is_active(player);
    // Whether a rule change limits the player's draws: it is in force for the whole
    // instruction, while the cards it counts change with each draw.
    rule_change::settle_for_draws(game.state, game.table, game.sink)?;
    let limited = rule_change::limits_draws(game.state, game.table, player);
    let replaceable = table_replacements.replaces(ReplacementKind::Draw);
    let mut left = most_draws(game.state, player, cards, replaceable || dredge);
    let from_bottom = table_replacements.replaces(ReplacementKind::DrawFromBottom);
    // Whether the times a player would draw are counted, for a replacement of the first of them.
    let firsts = replaceable && game.table.can(Capability::FirstDrawsEachTurn);
    loop {
        let mut drawn: u64 = 0;
        let mut replaced = None;
        // The count that holds the draw being made, if they are counted.
        let mut counted = None;
        // The optional replacements this draw declined, recorded as applied until it is done.
        let mut declined = 0;
        let mut dredged = false;
        while left > 0 {
            left -= 1;
            if limited {
                rule_change::settle_for_draws(game.state, game.table, game.sink)?;
                if rule_change::draws_allowed(game.state, game.table, player, L::Count::ONE)
                    .is_zero()
                {
                    continue;
                }
            }
            counted = firsts.then(|| replacement::would_draw_count(game.state, game.table, player));
            // A dredge mills and moves cards, events of their own after the cards drawn
            // before it, so the draws so far are settled first.
            if dredge && !replacement::dredges(game.state, game.table, player).is_empty() {
                settle_draws(game, player, std::mem::take(&mut drawn))?;
                if replacement::dredge(game, player)? {
                    dredged = true;
                    break;
                }
            }
            if game
                .state
                .replacing()
                .unwrap_or(table_replacements)
                .replaces(ReplacementKind::Draw)
                || (table_replacements.replaces(ReplacementKind::Draw)
                    && game.state.has_next_draws())
            {
                replaced = replacement::draw(game, player, cycled, &mut declined)?;
                if replaced.is_some() {
                    break;
                }
            }
            let card = take_card(game, player, watches_top, from_bottom)?;
            let s = &mut *game.state;
            if let Some(slot) = card {
                if let Some(cards) = record.as_deref_mut() {
                    cards.insert(slot);
                }
                drawn += 1;
                let tally = &mut game.sink.drawn_tally[player.index()];
                *tally = tally.wrapping_add(1);
                game.sink.note(Event::DrawCard { slot });
                if remembers {
                    s.remember_drawn(slot)?;
                }
                (remembers_last.then(|| s.remember_last_drawn(slot))).transpose()?;
                s.count(game.table, Count::CardsDrawn, player)?;
                if in_draw_step {
                    s.count(game.table, Count::DrewInDrawStep, player)?;
                }
                if watched {
                    super::watched_draws::as_drawn(game, player, slot)?;
                }
                if miracle {
                    crate::keywords::miracle::as_drawn(game, player, slot)?;
                }
            } else {
                left = 0;
            }
            count_would_draw(game, player, counted.take())?;
        }
        settle_draws(game, player, drawn)?;
        if dredged {
            count_would_draw(game, player, counted)?;
            continue;
        }
        let Some(replacement) = replaced else {
            return Ok(());
        };
        if apply_replacement(game, player, replacement, cycled, declined, counted)? {
            return Ok(());
        }
    }
}

/// Applies `replacement` for `player`'s draw and clears any `declined` optional replacements,
/// returning `true` when the instruction should stop: either the game ended, or the library is
/// empty, the player already attempted to draw from it, and no replacement or dredge card can do
/// anything other than draw for `player` again.
fn apply_replacement<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    replacement: DrawnInstead<L>,
    cycled: Option<replacement::CycledDraw<L>>,
    declined: u8,
    counted: Option<Count>,
) -> Result<bool, Full> {
    let dredge = game.table.can(Capability::Dredge);
    if game.state.library(player).is_empty()
        && game.state.player(player).drew_from_empty()
        && replacement::only_draws_for_empty(game.state, game.table, player, dredge)
    {
        for _ in 0..declined {
            game.sink.applied.pop();
        }
        count_would_draw(game, player, counted)?;
        return Ok(true);
    }
    let done = instead(game, player, replacement, cycled);
    for _ in 0..declined {
        game.sink.applied.pop();
    }
    done?;
    count_would_draw(game, player, counted)?;
    Ok(game.state.outcome().is_some())
}

/// The card `player` draws, moved to their hand: the top card of their library, or the bottom one
/// where an ability says so, which `from_bottom` says that the game may have
/// ([`replacement::takes_from_bottom`]). In a game where a player may look at the top card of a
/// library (`watches_top`), they see the one there before the draw.
#[inline]
fn take_card<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    watches_top: bool,
    from_bottom: bool,
) -> Result<Option<L::Slot>, Full> {
    let at_bottom = from_bottom && replacement::takes_from_bottom(game, player)?;
    let s = &mut *game.state;
    if watches_top {
        // The previous draw can change a permanent that counts cards in hand.
        rule_change::settle_for_draws(s, game.table, game.sink)?;
        crate::engine::library_top::reveal_top(s, game.table, game.sink, player);
    }
    if at_bottom {
        return s.draw_from_bottom(game.sink, player);
    }
    s.draw(game.sink, player)
}

/// How many of `cards` draws to make: all of them in a game where something may be `replaced`.
/// Elsewhere drawing past an empty library sets `drew_from_empty` on the first empty draw, and those
/// after it do nothing.
#[inline]
fn most_draws<L: Layout>(
    s: &crate::state::State<L>,
    player: Seat,
    cards: u64,
    replaced: bool,
) -> u64 {
    if replaced {
        return cards;
    }
    let library = u64::try_from(s.library(player).len()).unwrap_or(u64::MAX);
    cards.min(library.saturating_add(1))
}

/// Counts a draw `player` would have made in the count that holds it, if they are counted
/// ([`replacement::would_draw_count`]).
#[inline]
fn count_would_draw<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    counted: Option<Count>,
) -> Result<(), Full> {
    if let Some(count) = counted {
        game.state.count(game.table, count, player)?;
    }
    Ok(())
}

/// Report the uninterrupted draws before a replacement or the end of the instruction.
fn settle_draws<L: Layout>(game: &mut Game<'_, L>, player: Seat, drawn: u64) -> Result<(), Full> {
    if drawn > 0 {
        game.settle(Event::Draw {
            player,
            cards: L::Count::try_from_u64(drawn).expect("drawn cards fit in layout Count"),
        })?;
    }
    Ok(())
}

/// Does what `replacement` has happen instead of `player`'s draw. "You" and "each opponent" in
/// it are read for the permanent's controller (see CR 109.5).
///
/// A replacement whose body is instructions carries them out as a resolution would
/// ([`interpret::instead_of_drawing`]), with the drawing player as "that player". A draw they
/// make is a modified event, to which this replacement does not apply again, while the others
/// still may (see [CR 614.5]): "A replacement effect doesn't invoke itself repeatedly; it gets only
/// one opportunity to affect an event or any modified events that may replace that event." So
/// it is recorded as applied ([`Sink::applied`]) while they run. A question they ask, such as
/// which card to discard, stops a run that may pause and is answered when it runs again
/// ([`crate::asking`]). A run that cannot pause, which a replacement no step could foresee
/// meets, takes each question's first answer.
///
/// [CR 614.5]: https://yawgatog.com/resources/magic-rules/#R6145
fn instead<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    replacement: DrawnInstead<L>,
    cycled: Option<replacement::CycledDraw<L>>,
) -> Result<(), Full> {
    let replacement = match replacement {
        DrawnInstead::Static(replacement) => replacement,
        // Its one use is already spent, so a draw in its instructions never meets it again. One
        // that replaces each draw is recorded as applied while they run, as a permanent's is.
        DrawnInstead::Next(next) => {
            let before = game.sink.applied_draws.len();
            if next.instead.each_draw {
                game.sink.applied_draws.push(next.timestamp);
            }
            let done = next_instead(game, player, &next, cycled);
            game.sink.applied_draws.truncate(before);
            return done;
        }
    };
    let s = &*game.state;
    let named = |players| {
        let controller = replacement.controller;
        (s.players()).filter(move |who| s.is_for(&players, who, controller))
    };
    // The card table holds only draw replacements the engine can do.
    match card_replacement::instead_of_drawing(replacement.ability) {
        Ok(Instead::Win(players)) => {
            let cause = replacement.cause(s, game.table);
            ending::win_for(game, named(players), cause)?;
        }
        Ok(Instead::Lose(players)) => {
            let cause = replacement.cause(s, game.table);
            ending::lose_for(game, named(players), cause)?;
        }
        Ok(Instead::Instructions) => {
            game.sink.applied.push(replacement.applied())?;
            let done = static_instructions(game, player, replacement, cycled);
            game.sink.applied.pop();
            done?;
        }
        Err(_) => {}
    }
    Ok(())
}

/// Does what `next`, an effect that replaced `player`'s next draw or replaces each, has happen instead
/// ([`Effect::ReplaceNextDraw`]). "You" in it is the player who controlled the spell or ability
/// that made it (see CR 109.5).
#[cold]
#[inline(never)]
fn next_instead<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    next: &NextDrawAt<L>,
    cycled: Option<replacement::CycledDraw<L>>,
) -> Result<(), Full> {
    let of = next.instead;
    let Some(ability) = replacement::ability_of(game.table, next.source, of.face, of.ability)
    else {
        return Ok(());
    };
    let Some(effect) = ability.next_draw_at(of.part) else {
        return Ok(());
    };
    crate::coverage::hit(ability);
    // An instruction of a spell is no numbered ability of its card, and is said by the spell's.
    let number = of.ability.unwrap_or(FaceAbility::Own(AbilityIx::new(0)));
    let made = AbilityRef {
        source: of.by,
        card: next.source,
        face: of.face,
        ability: TriggeredAbility::of(number),
        controller: of.you.into(),
    };
    instructions(game, player, made, ability, effect, cycled, Some(&of))
}

/// Carries out the instructions of the static ability `replacement` in place of `player`'s draw
/// ([`instead`]).
fn static_instructions<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    replacement: DrawReplacement<L>,
    cycled: Option<replacement::CycledDraw<L>>,
) -> Result<(), Full> {
    let Behavior::Data(effect) = replacement.ability.body() else {
        return Ok(());
    };
    let s = &*game.state;
    let source = replacement.permanent.into();
    // An ability of a card under a merged permanent is that card's, as its triggered
    // abilities are, and one that another object grants is of that object's card.
    let (card, face, index) = replacement.card(s, game.table);
    let of = AbilityRef {
        source: Some(source),
        card,
        face,
        ability: TriggeredAbility::of(index),
        controller: replacement.controller.into(),
    };
    instructions(game, player, of, replacement.ability, effect, cycled, None)
}

/// Carries out `effect`, instructions of `ability`, which `of` names, in place of `player`'s draw or
/// of `player` losing the game. `next` is the effect of a resolved spell or ability that says so, whose
/// target and announced X they read.
pub(crate) fn instructions<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    of: AbilityRef<L, TriggeredAbility>,
    ability: &'static Ability,
    effect: &'static Effect,
    cycled: Option<replacement::CycledDraw<L>>,
    next: Option<&NextDraw<L>>,
) -> Result<(), Full> {
    let source = of.source;
    let info = cycled.map_or_else(TriggerInfo::default, |card| {
        TriggerInfo::new(Some(card.current), player, L::Count::ZERO)
    });
    let of = PendingTrigger {
        of,
        info,
        words: None,
        batch: Default::default(),
    };
    let answers: Option<&mut dyn Answers<L>> = if game.sink.asking.is_open() {
        None
    } else {
        // A resolution borrows its answer source for as long as the game: `FirstAnswer` has no
        // size, so leaking one allocates nothing.
        Some(Box::leak(Box::new(FirstAnswer)))
    };
    let mut resolution = Resolution::of_trigger(&of, ability).answered_by(answers);
    resolution.cycled = cycled;
    if let Some(next) = next {
        resolution.entry.x = next.x();
    }
    if let Some(target) = next.and_then(NextDraw::target) {
        target_again(game, &mut resolution, target)?;
    }
    if let Some(source) = source {
        game.sink.enter_source(|| source);
    }
    let flow = interpret::instead_of_drawing(game, &mut resolution, player, effect);
    if source.is_some() {
        game.sink.leave();
    }
    match flow {
        Ok(()) => Ok(()),
        Err(Stop::EndTurn | Stop::EndCombatPhase | Stop::RestartGame) => {
            unreachable!("a replacement cannot end the turn or combat or restart the game")
        }
        Err(Stop::Full(full)) => Err(full),
        // A question the record could not answer stops the run, to be asked; with no question
        // the game is over.
        Err(Stop::Pause) => match resolution.question.take() {
            Some(question) => Err(game.sink.asking.stop(question)),
            None => Ok(()),
        },
    }
}

/// Gives `resolution` the target of the spell or ability that made the replacement, which its
/// instructions name. A permanent that has left the battlefield since is a new object if it
/// returns (see CR 400.7), and a player may have left the game: neither is acted on.
#[cold]
#[inline(never)]
fn target_again<L: Layout>(
    game: &Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    target: Affects<L>,
) -> Result<(), Full> {
    let s = &*game.state;
    let spec = SpecIx::new(0);
    let (target, there) = match (target, target.as_object()) {
        (Affects::Player(player), _) => {
            (Target::player(spec, player), s.players().contains(player))
        }
        (_, Some(object)) => (Target::object(spec, object), s.is_current(object)),
        (_, None) => return Ok(()),
    };
    resolution.entry.targets.push(target)?;
    if there {
        resolution.legal.insert(TargetPlace::FIRST);
    }
    Ok(())
}

/// The answer source of instructions run where nothing can pause ([`instructions`]): each
/// question's first answer.
struct FirstAnswer;

impl<L: Layout> Answers<L> for FirstAnswer {
    fn inline(&self) -> bool {
        true
    }

    fn answer(&mut self, _: Observation<'_, L>, _: &Decision<L>) -> Option<Choice> {
        Some(Choice(0))
    }
}

/// Whether `ability` has its controller win the game rather than draw a card, whatever its
/// condition: what a player may count on once that condition holds.
pub fn wins_instead_of_drawing(ability: &Ability) -> bool {
    card_replacement::replaces_draws(ability)
        && matches!(
            card_replacement::instead_of_drawing(ability),
            Ok(Instead::Win(Players::You))
        )
}

/// [`Effect::Draw`](vellum_card::Effect::Draw): "[Player] draws [count] cards" ([CR 121.1]): "A
/// player draws a card by putting the top card of their library into their hand." The outcome is
/// the cards drawn.
///
/// Several players draw in turn order ([CR 121.2c]): "the active player performs all of their
/// draws first, then each other player in turn order does the same." In a format whose players
/// are dealt one card at a time
/// ([`SimultaneousDraws::OneAtATimeFromActivePlayer`]) they draw alternately instead, one card
/// each, starting with the first of them in turn order ([`alternately`]).
///
/// [CR 121.1]: https://yawgatog.com/resources/magic-rules/#R1211
/// [CR 121.2c]: https://yawgatog.com/resources/magic-rules/#R1212c
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    count: Amount,
) -> Result<Outcome<L>, Full> {
    let count = run.scene().amount(count)?;
    let mut drawn = Drawn::NOTHING;
    let drawers = run.in_turn_order(players);
    if run.game().table.format().simultaneous_draws() != SimultaneousDraws::Together
        && drawers.clone().nth(1).is_some()
    {
        return alternately(run, &drawers, count);
    }
    let replaces = run.game().table.replaces_any();
    let cycled = if replaces.replaces_any([ReplacementKind::Draw, ReplacementKind::DrawCount]) {
        let (game, resolving) = run.resolving();
        // A draw made in place of a cycling draw, as "draw two cards instead" makes, is
        // still the cycling ability's (see CR 614.6).
        let cycled =
            (resolving.cycled).or_else(|| cycling_source(game.state, game.table, &resolving.entry));
        if replaces.replaces(ReplacementKind::DrawCount) {
            return replaced_count::instruction(game, drawers, count, cycled);
        }
        cycled
    } else {
        None
    };
    for player in drawers {
        let game = run.game();
        draw_instruction(game, player, count, cycled, Some(&mut drawn))?;
        // See CR 104.1: "A game ends immediately when a player wins".
        if game.state.outcome().is_some() {
            break;
        }
    }
    drawn.outcome()
}

/// [`Effect::DrawUpTo`](vellum_card::Effect::DrawUpTo): "you draw up to four cards". Each of
/// the players in turn order chooses a number from none to `max` as the instruction is followed
/// (see CR 608.2d) and draws that many, as [`instruction`] does (see [CR 121.2]): "Cards may
/// only be drawn one at a time." The most is offered first.
///
/// [CR 121.2]: https://yawgatog.com/resources/magic-rules/#R1212
#[cold]
#[inline(never)]
pub(crate) fn up_to_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    max: u8,
) -> Result<Outcome<L>, Stop> {
    let mut drawn = Drawn::NOTHING;
    for player in run.in_turn_order(players) {
        let (game, resolution) = run.resolving();
        let numbers = (0..=max).rev().map(L::Count::from);
        let prompt = Prompt::new(Purpose::ChooseNumber);
        let count = choices::number(game, resolution, player, numbers, prompt)?;
        draw_instruction(run.game(), player, count, None, Some(&mut drawn))?;
        // See CR 104.1: "A game ends immediately when a player wins".
        if run.state().outcome().is_some() {
            break;
        }
    }
    Ok(drawn.outcome()?)
}

/// The card whose cycling ability is resolving, if `entry` is one (see CR 702.29a).
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the activated ability by the card and face its stack entry recorded"
)]
fn cycling_source<L: Layout>(
    s: &crate::state::State<L>,
    t: &crate::table::GameTable,
    entry: &crate::state::StackEntry<L>,
) -> Option<replacement::CycledDraw<L>> {
    let crate::state::StackItem::Activated { of, .. } = &entry.item else {
        return None;
    };
    let source = of.source?;
    let face = t.def(of.card).face(of.face);
    face.ability(of.ability)
        .is_cycling()
        .then(|| replacement::CycledDraw {
            original: source,
            current: s.object_ref(source.slot),
            is_land: face.types.contains(vellum_card::Types::LAND),
        })
}

/// `drawers`, two or more players in turn order, each draw `count` cards one at a time in turn,
/// by the shared-deck format's rule: "Whenever multiple players are drawing cards
/// simultaneously, they are dealt one at a time, starting with the active player". Each card
/// is a draw of its own, so a per-card replacement or trigger sees one card at a time.
/// Each player's instruction is rewritten before any cards are dealt
/// ([`replaced_count`]). The outcome is the cards drawn. Out of line: only that format
/// reaches it.
#[cold]
#[inline(never)]
fn alternately<L: Layout>(
    run: &mut Run<'_, '_, L>,
    drawers: &(impl Iterator<Item = Seat> + Clone),
    count: L::Count,
) -> Result<Outcome<L>, Full> {
    if run
        .game()
        .table
        .replaces_any()
        .replaces(ReplacementKind::DrawCount)
    {
        return replaced_count::instruction(run.game(), drawers.clone(), count, None);
    }
    let mut drawn = Drawn::NOTHING;
    let mut rounds = count.to_u64();
    if !run
        .game()
        .table
        .replaces_any()
        .replaces(ReplacementKind::Draw)
        && !run.game().table.can(Capability::Dredge)
    {
        let max_lib = drawers
            .clone()
            .map(|p| u64::try_from(run.state().library(p).len()).unwrap_or(u64::MAX))
            .max()
            .unwrap_or(0);
        rounds = rounds.min(max_lib.saturating_add(1));
    }
    for _ in 0..rounds {
        for player in drawers.clone() {
            let game = run.game();
            let before = game.sink.drawn_tally[player.index()];
            draw_cards(game, player, 1, None, Some(&mut drawn.cards))?;
            drawn.number += game.sink.drawn_tally[player.index()].wrapping_sub(before);
            if game.state.outcome().is_some() {
                return drawn.outcome();
            }
        }
    }
    drawn.outcome()
}
