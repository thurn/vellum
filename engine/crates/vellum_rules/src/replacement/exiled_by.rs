//! A permanent exiled instead of dying by an ability that then does something more
//! ([`Rewrite::ExileLinked`]): "If a nontoken creature an opponent controls would die, instead
//! exile it and you gain 2 life."
//!
//! A permanent that exiles cards instead of them being put into a graveyard, and has an ability
//! about the cards "exiled with" it, only links them ([`ReplacementKind::ExileLink`]). One that is
//! exiled instead and gives an extra turn ([`Rewrite::ExileAndTakeTurn`]) links nothing.
//!
//! Implements: none. Finishes the moves its parent module replaces.
//!
//! [`Rewrite::ExileAndTakeTurn`]: vellum_card::Rewrite::ExileAndTakeTurn
//! [`Rewrite::ExileLinked`]: vellum_card::Rewrite::ExileLinked
//! [`ReplacementKind::ExileLink`]: vellum_kernel::event::ReplacementKind::ExileLink

use vellum_card::{AbilityIx, Node, ObjectAbility, Objects, Rewrite};
use vellum_kernel::event::ExiledBy;
use vellum_kernel::memos::LinkKind;

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::fixed::Full;
use crate::game::Game;
use crate::interpret;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::resolution::Resolution;
use crate::state::{
    AbilityRef, Continuous, Duration, PendingTrigger, State, TriggerInfo, TriggeredAbility, Zone,
};
use crate::table::GameTable;

/// Notes that `ability` of `permanent` exiles the permanent in `exiled`, before anything of the
/// batch moves: `permanent` may leave with it (The Darkness Crystal's ruling: "those creature
/// cards will be exiled and you'll gain 2 life for each of them").
#[cold]
#[inline(never)]
pub(super) fn note<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    exiled: L::Slot,
    permanent: L::Slot,
    ability: ObjectAbility,
) {
    let (card, face, ability) = super::ability_card(s, t, permanent, ability);
    sink.exiled_by.push(ExiledBy {
        exiled: s.object_ref(exiled),
        tokens: s.multiplicity(exiled),
        source: s.object_ref(permanent),
        card,
        face,
        ability,
        controller: s.controller(permanent),
    });
}

/// Keeps what each permanent of the batch exiled this way is now, before anything moves, where the
/// rest of the ability reads it: "put a number of +1/+1 counters equal to that creature's power on
/// this creature" (see [CR 608.2h]). The effect uses its power as it last existed on the battlefield.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
#[cold]
#[inline(never)]
pub(super) fn keep<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    exiled_by: &[ExiledBy<L>],
) -> Result<(), Full> {
    for by in exiled_by {
        if reads_the_exiled(t, by)
            && let Some(permanent) = s.permanent(by.exiled)
        {
            s.record_last_known(permanent)?;
        }
    }
    Ok(())
}

/// Whether what the ability of `by` does names the permanent it exiled ([`Objects::Carried`]).
#[allow(
    clippy::disallowed_methods,
    reason = "the ability is one printed on the face it was read from"
)]
fn reads_the_exiled<L: Layout>(t: &GameTable, by: &ExiledBy<L>) -> bool {
    let ability = TriggeredAbility::own(by.ability).of_face(t.def(by.card).face(by.face));
    let mut reads = false;
    ability.walk(&mut |node| reads |= matches!(node, Node::Objects(Objects::Carried)));
    reads
}

/// Once the batch has moved, links each card exiled this way to the permanent whose ability
/// exiled it, and does the rest of the ability, in the order the cards moved. The extra turns
/// that some of them give are added last ([`take_turns`]).
#[cold]
#[inline(never)]
pub(super) fn finish<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    // What the rest does may move something else, which starts with none of these.
    let exiled_by = std::mem::take(&mut sink.exiled_by);
    let mut turns = false;
    for by in &exiled_by {
        if s.object(by.exiled.slot).zone() != Zone::Exile {
            continue;
        }
        match rewrite_of(t, by) {
            Some(Rewrite::ExileAndTakeTurn) => {
                turns = true;
                continue;
            }
            Some(Rewrite::ExileThenTrigger(then)) => {
                when_you_do(s, t, by, then)?;
                continue;
            }
            _ => {}
        }
        let mut game = Game::new(&mut *s, t, &mut *sink);
        let exiled: Bitboard<L::Slot> = std::iter::once(by.exiled.slot).collect();
        crate::objects::linked::link(&mut game, exiled, by.source, LinkKind::ExiledWith)?;
        let of = AbilityRef {
            source: Some(by.source),
            card: by.card,
            face: by.face,
            ability: TriggeredAbility::own(by.ability),
            controller: by.controller.into(),
        };
        // "That creature's power": the permanent as it was (see CR 608.2h).
        let info = TriggerInfo::new(Some(by.exiled), by.controller, L::Count::default());
        for _ in 0..by.tokens {
            carry_out(&mut game, of, info)?;
        }
    }
    if turns {
        take_turns(s, t, &exiled_by)?;
    }
    Ok(())
}

/// Has the reflexive ability `then` trigger for the card exiled this way (see [CR 603.12]). Its
/// event is about that card.
///
/// [CR 603.12]: https://yawgatog.com/resources/magic-rules/#R60312
fn when_you_do<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    by: &ExiledBy<L>,
    then: AbilityIx,
) -> Result<(), Full> {
    let pending = PendingTrigger {
        of: AbilityRef {
            source: Some(by.source),
            card: by.card,
            face: by.face,
            ability: TriggeredAbility::own(then),
            controller: by.controller.into(),
        },
        info: TriggerInfo::new(
            Some(s.object_ref(by.exiled.slot)),
            by.controller,
            L::Count::default(),
        ),
        words: None,
        batch: Default::default(),
    };
    crate::stack::trigger::enqueue_reflexive(s, t, pending)
}

/// What the ability that exiled this permanent does with it.
#[allow(
    clippy::disallowed_methods,
    reason = "the ability is one printed on the face it was read from, whose permanent has left"
)]
fn rewrite_of<L: Layout>(t: &GameTable, by: &ExiledBy<L>) -> Option<Rewrite> {
    let face = t.def(by.card).face(by.face);
    (TriggeredAbility::own(by.ability)
        .of_face(face)
        .replacement())
    .map(|r| r.rewrite)
}

/// Whether the ability that exiled this permanent gives its controller an extra turn.
fn gives_turn<L: Layout>(t: &GameTable, by: &ExiledBy<L>) -> bool {
    rewrite_of(t, by) == Some(Rewrite::ExileAndTakeTurn)
}

/// Adds an extra turn after this one for each permanent exiled by an ability that gives one, to
/// the player who last controlled it. Permanents of several players may go at once (see CR 500.7:
/// "If multiple players are given extra turns, the extra turns are added one at a time, in APNAP
/// order").
fn take_turns<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    exiled_by: &[ExiledBy<L>],
) -> Result<(), Full> {
    for player in s.players_in_turn_order(s.players()) {
        for by in exiled_by {
            if by.controller == player
                && s.object(by.exiled.slot).zone() == Zone::Exile
                && gives_turn(t, by)
            {
                // It lasts until its turn begins or is skipped.
                let turn = Continuous::ExtraTurn(player, None, None);
                s.start_effect(by.card, turn, Duration::Indefinite)?;
            }
        }
    }
    Ok(())
}

/// Does the body of the replacement ability `of`, an instruction that asks nothing, for what `info`
/// names.
#[allow(
    clippy::disallowed_methods,
    reason = "the ability is one printed on the face it was read from, whose permanent may have left"
)]
pub(super) fn carry_out<L: Layout>(
    game: &mut Game<'_, L>,
    of: AbilityRef<L, TriggeredAbility>,
    info: TriggerInfo<L>,
) -> Result<(), Full> {
    let ability = of.ability.of_face(game.table.def(of.card).face(of.face));
    let of = PendingTrigger {
        of,
        info,
        words: None,
        batch: Default::default(),
    };
    let mut resolution = Resolution::of_trigger(&of, ability);
    game.sink
        .enter_source(|| of.of.source.expect("a permanent has the ability"));
    let flow = interpret::resolve_apart(game, &mut resolution);
    game.sink.leave();
    match flow {
        // Only a finished game stops an instruction that asks nothing.
        Ok(()) | Err(Stop::Pause) => Ok(()),
        Err(Stop::Full(full)) => Err(full),
        Err(Stop::EndTurn | Stop::EndCombatPhase | Stop::RestartGame) => {
            unreachable!("the card table refuses such an instruction after a replacement")
        }
    }
}
