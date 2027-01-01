//! Day and night ([CR 732.1]): "Day and night are designations that the game itself can
//! have. The game starts with neither designation." The kernel keeps the designation among
//! the player marks (`State::day_night`), and this module changes it as each turn begins
//! ([`due`], [`becomes`]), makes it day or night once a permanent with daybound or nightbound
//! is on the battlefield, and transforms the permanents whose face does not match it
//! ([`settle`]). All of it runs only in a game whose table has `Capability::DayNight`.
//!
//! Implements: CR 502.2, CR 702.145, CR 732, CR 732.1a
//!
//! [CR 732.1]: https://yawgatog.com/resources/magic-rules/#R7321

use vellum_card::definition::Shape;
use vellum_card::{Act, TimeOfDay};
use vellum_kernel::{DayNight, Number as _};

use crate::actions::transform::cant_transform;
use crate::bitboard::Bitboard;
use crate::card::FaceIx;
use crate::continuous::layers;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::layout::Queue as _;
use crate::replacement::event::{Entry, EventKind, Sink};
use crate::state::{Count, State};
use crate::table::{Capability, GameTable};

/// What the next turn's untap step makes it ([CR 502.2]): "if it's day and the previous
/// turn's active player didn't cast any spells during that turn, it becomes night. If it's
/// night and the previous turn's active player cast two or more spells during that turn, it
/// becomes day." Read before the next turn begins, while the count of the turn that is ending
/// is kept. `None` when nothing changes, and always while it is neither.
///
/// Where teams share their turns, the player of the active team who cast the most spells decides
/// ([CR 502.2a]): "If it’s day and no player on the previous turn’s active team cast a spell during
/// that turn, it becomes night. If it’s night and any player on the previous turn’s active team cast
/// two or more spells during the previous turn, it becomes day."
///
/// [CR 502.2]: https://yawgatog.com/resources/magic-rules/#R5022
/// [CR 502.2a]: https://yawgatog.com/resources/magic-rules/#R5022a
pub(crate) fn due<L: Layout>(s: &State<L>, t: &GameTable) -> Option<DayNight> {
    let cast = (s.turn_team(s.turn().active()).in_seat_order())
        .map(|player| {
            s.counted(t, Count::SpellsCast, vellum_card::Span::ThisTurn, player)
                .to_i64()
        })
        .max()
        .unwrap_or(0);
    match s.day_night() {
        DayNight::Day if cast == 0 => Some(DayNight::Night),
        DayNight::Night if cast >= 2 => Some(DayNight::Day),
        DayNight::Day | DayNight::Night | DayNight::Neither => None,
    }
}

/// It becomes `to`, and each permanent whose daybound or nightbound face no longer matches
/// transforms ([CR 702.145b]): daybound means "As it becomes night, if this permanent is front
/// face up, transform it," and nightbound ([CR 702.145e]) "As it becomes day, if this
/// permanent is back face up, transform it". The untap step that begins a turn calls it with
/// what [`due`] returned, and a skipped one doesn't, as does an effect that says "it becomes night".
///
/// The untap step phases permanents before the designation changes (see CR 502.1), but no
/// player receives priority in between (see CR 502.4), so changing it first and transforming
/// a permanent that phases in at the next check ([`settle`]) comes to the same. A permanent
/// phased out is on no battlefield list, so it is not transformed until it phases in. No card
/// has the keyword phasing, so no permanent phases out in the untap step.
///
/// Once the permanents have transformed, the abilities that trigger "whenever day becomes
/// night or night becomes day" trigger, only for a change from one to the other
/// ([CR 732.1a]): "The phrases 'day becomes night' and 'night becomes day' refer to the game
/// losing the first designation and gaining the second one." So it becoming day or night for
/// the first time, or "it becomes day" while it is day, triggers nothing.
///
/// [CR 702.145b]: https://yawgatog.com/resources/magic-rules/#R702145b
/// [CR 702.145e]: https://yawgatog.com/resources/magic-rules/#R702145e
/// [CR 732.1a]: https://yawgatog.com/resources/magic-rules/#R7321a
#[cold]
#[inline(never)]
pub(crate) fn becomes<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    to: DayNight,
) -> Result<(), Full> {
    let from = s.day_night();
    s.set_day_night(t, to);
    transform_mismatched(s, t, sink)?;
    if from != DayNight::Neither && from != to && t.listens_anywhere().hears(EventKind::Acted) {
        let active = s.turn().active();
        crate::stack::trigger::player_acted(s, t, active, Act::DayNightChanges)?;
    }
    Ok(())
}

/// "If it's neither day nor night, it becomes day as this creature enters"
/// ([`vellum_card::Rewrite::BecomesDay`]): the game becomes `time` as the permanent arrives,
/// if it is neither. It is never neither
/// again once it is day or night (see CR 732.2), and becoming day for the first time is no
/// change that "whenever day becomes night or night becomes day" sees (CR 732.1a). A
/// permanent whose face no longer matches transforms at the next check ([`settle`]).
#[cold]
#[inline(never)]
pub(crate) fn entered_making<L: Layout>(s: &mut State<L>, t: &GameTable, time: TimeOfDay) {
    if s.day_night() == DayNight::Neither {
        s.set_day_night(t, of_time(time));
    }
}

/// [`Effect::ItBecomes`](vellum_card::Effect::ItBecomes): "it becomes night" or "it becomes
/// day" ([`becomes`]). The outcome is nothing the next instruction reads.
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    time: TimeOfDay,
) -> Result<Outcome<L>, Full> {
    let game = run.game();
    becomes(game.state, game.table, game.sink, of_time(time))?;
    Ok(Outcome::NOTHING)
}

/// The kernel's designation for the vocabulary's [`TimeOfDay`].
pub(crate) const fn of_time(time: TimeOfDay) -> DayNight {
    match time {
        TimeOfDay::Neither => DayNight::Neither,
        TimeOfDay::Day => DayNight::Day,
        TimeOfDay::Night => DayNight::Night,
    }
}

/// Makes it day or night once a permanent with daybound or nightbound is on the battlefield,
/// then transforms each permanent whose face does not match. Checked wherever state-based
/// actions are, though it is none: it happens "immediately".
///
/// The rules say ([CR 702.145d]): "Any time a player controls a permanent with daybound, if
/// it's neither day nor night, it becomes day." [CR 702.145g]: "Any time a player controls a
/// permanent with nightbound, if it's neither day nor night and there are no permanents with
/// daybound on the battlefield, it becomes night." [CR 702.145c]: "Any time a player controls a
/// permanent that is front face up with daybound and it's night, that player transforms that
/// permanent. This happens immediately and isn't a state-based action." [CR 702.145f]: "Any
/// time a player controls a permanent that is back face up with nightbound and it's day, that
/// player transforms that permanent. This happens immediately and isn't a state-based action."
///
/// [CR 702.145c]: https://yawgatog.com/resources/magic-rules/#R702145c
/// [CR 702.145d]: https://yawgatog.com/resources/magic-rules/#R702145d
/// [CR 702.145f]: https://yawgatog.com/resources/magic-rules/#R702145f
/// [CR 702.145g]: https://yawgatog.com/resources/magic-rules/#R702145g
#[cold]
#[inline(never)]
pub(crate) fn settle<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    if s.abilities_may_be_lost() {
        layers::refresh(s, t, sink)?;
    }
    if s.day_night() == DayNight::Neither {
        match first_designation(s, t) {
            DayNight::Neither => return Ok(()),
            first @ (DayNight::Day | DayNight::Night) => s.set_day_night(t, first),
        }
    }
    transform_mismatched(s, t, sink)
}

/// What it becomes while it is neither day nor night (CR 702.145d, CR 702.145g): day with a
/// permanent with daybound on the battlefield, night with only one with nightbound, and
/// otherwise neither.
fn first_designation<L: Layout>(s: &State<L>, t: &GameTable) -> DayNight {
    let (mut daybound, mut nightbound) = (false, false);
    for &slot in s.battlefield() {
        let (day, night) = bound(s, t, slot);
        daybound |= day;
        nightbound |= night;
    }
    if daybound {
        DayNight::Day
    } else if nightbound {
        DayNight::Night
    } else {
        DayNight::Neither
    }
}

/// Whether [`settle`] may turn over a permanent that asks its controller something as it
/// transforms, as an Aura does that attaches to a player they choose (see CR 701.27i). That check
/// must run where a question can pause it ([`crate::turn::paused_step::replacing_loss`]). Two tests
/// of the table in a game with no such card.
#[inline]
pub(crate) fn may_ask<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<bool, Full> {
    if !t.can(Capability::ActsAsTransforms) || !t.can(Capability::DayNight) {
        return Ok(false);
    }
    turns_any(s, t, sink)
}

/// Whether [`settle`] would transform a permanent now.
#[cold]
#[inline(never)]
fn turns_any<L: Layout>(s: &mut State<L>, t: &GameTable, sink: &mut Sink<L>) -> Result<bool, Full> {
    if s.abilities_may_be_lost() {
        layers::refresh(s, t, sink)?;
    }
    let now = match s.day_night() {
        DayNight::Neither => first_designation(s, t),
        now @ (DayNight::Day | DayNight::Night) => now,
    };
    Ok((s.battlefield().iter())
        .any(|&slot| mismatches(s, t, slot, now) && !cant_transform(s, t, slot)))
}

/// Whether the face up of the permanent in `slot` has daybound and nightbound: one test of
/// the facts the table keeps for each face.
#[inline]
fn bound<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> (bool, bool) {
    let (card, face) = s.definition(slot).record(t);
    let facts = t.facts(card, face);
    let (day, night) = (facts.daybound(), facts.nightbound());
    // A permanent an effect has stripped of its abilities has neither.
    if (day || night) && s.abilities_may_be_lost() {
        let has = |is: fn(&crate::card::Ability) -> bool| s.abilities(t, slot).any(|(_, a)| is(a));
        return (
            day && has(crate::card::Ability::is_daybound),
            night && has(crate::card::Ability::is_nightbound),
        );
    }
    (day, night)
}

/// Whether the permanent in `slot` is front face up with daybound at night, or back face up with
/// nightbound in the day. The face is the card's own, which under a copy effect is not the face it
/// shows: a back face that copies a daybound creature does not transform as it becomes night.
fn mismatches<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot, now: DayNight) -> bool {
    let face = s.own_face(slot);
    let (day, night) = bound(s, t, slot);
    (now == DayNight::Night && day && face == FaceIx::FRONT)
        || (now == DayNight::Day && night && face == FaceIx::BACK)
}

/// Transforms each permanent that is front face up with daybound at night, or back face up
/// with nightbound in the day (CR 702.145c, CR 702.145f), then raises their transform events.
/// One that something keeps from transforming stays as it is (see CR 101.2).
fn transform_mismatched<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    let now = s.day_night();
    let mut mismatched = Bitboard::EMPTY;
    for &slot in s.battlefield() {
        if mismatches(s, t, slot, now) && !cant_transform(s, t, slot) {
            // Coverage reads granted abilities. Record them before the first
            // transformation makes the layer results stale for the whole battlefield.
            exercised(s, t, slot);
            mismatched.insert(slot);
        }
    }
    if mismatched.is_empty() {
        return Ok(());
    }
    let mut transformed = Bitboard::EMPTY;
    let mut each = s.permanents_in(mismatched);
    while let Some(permanent) = s.next_permanent(&mut each) {
        if crate::actions::transform::bound_transform(s, t, permanent) {
            transformed.insert(permanent.slot());
        }
    }
    if transformed.is_empty() {
        return Ok(());
    }
    layers::refresh(s, t, sink)?;
    crate::game::designations::check_permanents(s, t, sink)?;
    if t.can(Capability::ActsAsTransforms) {
        // Choices are made in turn order, from the active player (see CR 101.4).
        let turned = s.in_game_order(t, transformed)?;
        for player in s.players_in_turn_order(s.players()) {
            for &slot in turned.iter() {
                if s.controller(slot) == player {
                    crate::actions::transform::attach_turned(s, t, sink, slot)?;
                }
            }
        }
    }
    let mut each = s.permanents_in(transformed);
    while let Some(permanent) = s.next_permanent(&mut each) {
        debug_assert!(
            !mismatches(s, t, permanent.slot(), now),
            "a permanent that turned to match the day or night would turn again at once"
        );
        crate::actions::transform::transformed(s, t, permanent.slot())?;
    }
    Ok(())
}

/// Records the daybound or nightbound ability of the permanent in `slot`, which is about to
/// transform it, as exercised (`vellum_kernel::coverage`). Builds without debug assertions
/// record nothing, so they skip the walk.
fn exercised<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) {
    if cfg!(debug_assertions) {
        for (_, ability) in s.abilities(t, slot) {
            if ability.is_daybound() || ability.is_nightbound() {
                crate::coverage::hit(ability);
            }
        }
    }
}

/// Puts a double-faced card with daybound onto the battlefield transformed while it is night
/// ([CR 702.145b]): "If it is night and this permanent is represented by a double-faced card,
/// it enters transformed". A card that enters face down, or as a copy of something else, or
/// is no transforming double-faced card, enters as it would.
///
/// [CR 702.145b]: https://yawgatog.com/resources/magic-rules/#R702145b
#[cold]
#[inline(never)]
pub(crate) fn entering<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    entry: &mut Entry<L>,
    copied: bool,
) {
    // A permanent entering with no abilities has no daybound.
    if s.day_night() != DayNight::Night
        || entry.face != FaceIx::FRONT
        || copied
        || entry.changed.is_some_and(|change| {
            change
                .modifications
                .contains(&vellum_card::Modification::LoseAllAbilities)
        })
    {
        return;
    }
    let card = s.card_really_is(slot);
    if t.def(card).shape == Shape::Transforming && t.facts(card, FaceIx::FRONT).daybound() {
        entry.face = FaceIx::BACK;
    }
}
