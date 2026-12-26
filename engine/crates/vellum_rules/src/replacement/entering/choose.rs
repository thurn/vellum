//! A player a permanent chooses as it enters ([`vellum_card::Rewrite::Choose`] of
//! [`ChosenKind::Player`] or [`ChosenKind::Opponent`]), as Stuffy Doll's "As this creature
//! enters, choose a player." and Nyxathid's "choose an opponent." The choice is one pick among
//! the players offered ([`catalog::player_decision`]), made before the permanent enters (see
//! CR 614.12a). In a two-player game an opponent is the one player offered, so nobody is asked.
//! Looking at an opponent's hand as the permanent enters ([`vellum_card::Rewrite::LookAtHand`])
//! chooses the opponent the same way.
//! A permanent another chooses as it enters ([`vellum_card::Rewrite::ChoosePermanent`]) is one pick
//! among those on the battlefield, and remembers which chose it. One of its controller's own that it
//! puts a counter on ([`vellum_card::Rewrite::PutCounterOnControlled`]) is chosen the same way.
//! An anchor word of the entering face ([`ChosenKind::Anchor`]) is one option of a mode.
//!
//! Implements: none. Asks the choice the parent module's rule makes.

use vellum_card::{ChosenKind, Face, Filter, Prompt, Purpose, Rewrite, Words};
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::memos::{LinkKind, Memo};

use super::super::answer;
use crate::bitboard::Bitboard;
use crate::continuous::layers;
use crate::decision::{Candidates, Decision, DecisionKind, OPTIONS, Opt};
use crate::filter::Evaluate as _;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::catalog;
use crate::layout::{Layout, Queue as _};
use crate::replacement::event::Sink;
use crate::state::{State, Zone, ZoneKey};
use crate::table::{Capability, GameTable};
use crate::zones::counters::{self, Putter};

/// The player of `kind` that `chooser` chooses for the permanent in `slot` as it enters or
/// transforms,
/// asked through the record of answers, or `None` where no player can be chosen.
///
/// Out of line: only a game with a card that chooses a player comes here.
#[cold]
#[inline(never)]
pub(crate) fn player<L: Layout>(
    s: &State<L>,
    sink: &mut Sink<L>,
    slot: L::Slot,
    chooser: Seat,
    kind: ChosenKind,
) -> Result<Option<ChosenValue<L>>, Full> {
    let Some(d) = catalog::player_decision(s, chooser, kind, Bitboard::single(slot))? else {
        return Ok(None);
    };
    let chosen = d.candidates.option(answer(s, sink, &d)?);
    Ok(Some(catalog::player_value(chosen)))
}

/// The anchor word of `face`, the face the permanent in `slot` enters with, that `player`
/// chooses for it ([`Purpose::Anchor`]): Hollowmurk Siege's "choose Sultai or Abzan". A copy
/// chooses among the words of the face it copies.
#[cold]
#[inline(never)]
pub(super) fn anchor<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    player: Seat,
    face: &Face,
) -> Result<ChosenValue<L>, Full> {
    let mut options: L::Queue<Opt<L>, OPTIONS> = Default::default();
    for n in t.anchors_of(face) {
        options.push(Opt::Number(L::Count::from(n)))?;
    }
    let prompt = Prompt::new(Purpose::Anchor);
    let d = Decision::options(player, DecisionKind::Mode, options, prompt)
        .about(Bitboard::single(slot));
    let chosen = d.candidates.option(answer(s, sink, &d)?);
    Ok(catalog::value(ChosenKind::Anchor, chosen))
}

/// Has `player`, who will control the permanent in `slot`, choose one of the permanents `among`
/// accepts as it enters ([`vellum_card::Rewrite::ChoosePermanent`]), and keeps it until the
/// permanent has entered ([`remember_permanents`]). The choice comes before any permanent of the
/// batch moves, so none that enters at the same time is offered. It is no target, so hexproof and
/// protection do not stop it. With nothing to choose nothing is asked. A choice made again, as
/// when the move paused to ask, takes the earlier one's place.
#[cold]
#[inline(never)]
pub(super) fn permanent<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    player: Seat,
    (among, optional): (&Filter, bool),
) -> Result<(), Full> {
    // The battlefield's list has no phased-out permanent (see CR 702.26b).
    let here = s.battlefield().iter().copied().collect();
    pick(s, t, sink, slot, player, here, (among, optional))
}

/// Has `player`, who will control the permanent in `slot`, choose one of the permanents they
/// control that `among` accepts, to put a counter on as it enters
/// ([`vellum_card::Rewrite::PutCounterOnControlled`]). [`remember_permanents`] puts it there once
/// the permanent has entered. Everything else is as [`permanent`] says.
#[cold]
#[inline(never)]
pub(super) fn controlled<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    player: Seat,
    among: &Filter,
) -> Result<(), Full> {
    let here = (s.battlefield().iter().copied())
        .filter(|&p| s.controller(p) == player)
        .collect();
    pick(s, t, sink, slot, player, here, (among, false))
}

/// The choice of [`permanent`] and [`controlled`], among the permanents `here`.
fn pick<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    player: Seat,
    here: Bitboard<L::Slot>,
    (among, optional): (&Filter, bool),
) -> Result<(), Full> {
    sink.chosen_permanents.retain(|&(by, _)| by != slot);
    let here = here.filter(|p| p != slot);
    let offered = crate::engine::collapse(s, among.select(s, t, here, player, &Words::NONE));
    if offered.is_empty() {
        return Ok(());
    }
    let prompt = Prompt::new(Purpose::Choose).most(1);
    let about = Bitboard::single(slot);
    let selected = if optional {
        let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
        options.push(Opt::Done)?;
        Candidates::<L>::extend_options(&mut options, offered, |out, p| out.push(Opt::Object(p)))?;
        let d = Decision::options(player, DecisionKind::ChooseUpTo, options, prompt).about(about);
        let Some(Opt::Object(chosen)) = d.candidates.option(answer(s, sink, &d)?) else {
            return Ok(());
        };
        Some(chosen)
    } else {
        let d = Decision::objects(player, DecisionKind::ChooseObject, offered, prompt).about(about);
        d.candidates.object(answer(s, sink, &d)?)
    };
    if let Some(chosen) = selected {
        let chosen = crate::zones::tokens::stack::split_one(s, sink, chosen)?;
        sink.chosen_permanents.push((slot, chosen));
    }
    Ok(())
}

/// Carries out what the batch that has just moved chose permanents for. Each remembers which chose
/// it, for that one's other abilities (see [CR 607.2d]): "The second ability refers only to a choice
/// made as a result of the first ability." An attachment whose other ability makes what it is
/// attached to a copy of the one chosen keeps that one's copiable values
/// ([`State::keep_entry_choice`]), read now, before its own copy effect applies. One chosen for a
/// counter gets the counter and remembers nothing. One that has left the battlefield since is no
/// longer there to choose, as one the entering permanent devoured.
///
/// [CR 607.2d]: https://yawgatog.com/resources/magic-rules/#R6072d
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face the permanent entered with (see CR 614.12)"
)]
pub(in crate::replacement) fn remember_permanents<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    for (chooser, chosen) in std::mem::take(&mut sink.chosen_permanents) {
        let (Some(by), Some(permanent)) = (s.permanent_at(chooser), s.permanent_at(chosen)) else {
            continue;
        };
        let face = s.definition(chooser).face(t);
        let counter = (face.abilities.iter()).find_map(|ability| {
            if let Rewrite::PutCounterOnControlled { kind, .. } = ability.replacement()?.rewrite {
                Some(kind)
            } else {
                None
            }
        });
        if let Some(kind) = counter {
            // What replaces or forbids the counter is read from the layer results.
            layers::refresh(s, t, sink)?;
            let putter = Putter::effect(s.controller(chooser));
            sink.enter_source(|| s.object_ref(chooser));
            let one = L::Count::from(1);
            let put = counters::add(&mut Game::new(s, t, sink), permanent, kind, one, putter);
            sink.leave();
            put?;
            continue;
        }
        let memo = Memo::linked(LinkKind::ChosenAsEntered, s.object_ref(chooser));
        s.remember(chosen, memo)?;
        if t.can(Capability::CopiesEntryChoice) && layers::copies_choice(face) {
            // A face-down permanent gives its blank values, never its hidden card (see CR 707.2).
            let values = s.copiable(chosen).recorded(t);
            let x = crate::zones::tokens::sized_x(t, values, s.x_of(chosen));
            s.keep_entry_choice(by, values)?;
            if !vellum_kernel::Number::is_zero(x) {
                s.take_x(chooser, x)?;
            }
        }
    }
    Ok(())
}

/// Has `player`, who will control the permanent in `slot`, look at the hand of an opponent they
/// choose as it enters ([`vellum_card::Rewrite::LookAtHand`]). The look is made in the run that
/// enters the permanent, so a choice that follows in the same run is asked with the hand known.
/// A player with no opponent looks
/// at nothing.
#[cold]
#[inline(never)]
pub(super) fn look_at_hand<L: Layout>(
    s: &mut State<L>,
    sink: &mut Sink<L>,
    slot: L::Slot,
    player: Seat,
) -> Result<(), Full> {
    let chosen = self::player(s, sink, slot, player, ChosenKind::Opponent)?;
    if let Some(ChosenValue::Player(opponent)) = chosen {
        let hand = s.zone(ZoneKey::Of(opponent, Zone::Hand));
        s.look_and_record(sink, player, hand);
        sink.looked = Some((slot, opponent));
    }
    Ok(())
}
