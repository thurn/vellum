//! Instructions carried out instead of a player losing the game
//! ([`vellum_card::Replacement::IF_YOU_WOULD_LOSE`]): "If you would lose the game, instead shuffle
//! your hand, your graveyard, and all permanents you own into your library, then draw seven cards
//! and your life total becomes 20."
//!
//! And those of an effect that waits for a player's next loss ([`vellum_card::NextTime::LoseGame`]):
//! "The next time you would lose the game this turn, instead draw seven cards and your life total
//! becomes 1."
//!
//! Implements: none. Carries out a replacement that [`super::losses`] finds (see CR 614.1a).

use vellum_card::{AbilityIx, Behavior, Effect, FaceAbility, Replaced, Rewrite};

use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::card::Ability;
use crate::continuous::layers;
use crate::decision::{OPTIONS, Opt};
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue};
use crate::replacement::event::{ReplacementKind, Sink};
use crate::replacement::{self, ability_card};
use crate::state::{
    AbilityRef, Continuous, NextDraw, NextDrawAt, NextDrawReads, State, TriggeredAbility,
};
use crate::table::GameTable;

use super::losses::{choose, reasons, sources};

/// The instructions of an ability, which outlast the permanent they were read from.
#[derive(Clone, Copy)]
pub(super) struct Instead<L: Layout> {
    of: AbilityRef<L, TriggeredAbility>,
    ability: &'static Ability,
    effect: &'static Effect,
}

/// What the permanent in `slot` has its controller do instead of losing the game, if that is
/// instructions of its ability.
pub(super) fn of<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> Option<Instead<L>> {
    let kind = ReplacementKind::LosingGame;
    let mut found = replacement::replacements(s, t, kind, |p, _, r| {
        (p == slot
            && matches!(
                (r.replaces, r.rewrite),
                (Replaced::LosingGame(_), Rewrite::Instead)
            ))
        .then_some(())
    });
    let (_, ability, a, ()) = found.next()?;
    let Behavior::Data(effect) = a.body() else {
        return None;
    };
    let (card, face, index) = ability_card(s, t, slot, ability);
    Some(Instead {
        of: AbilityRef {
            source: Some(s.object_ref(slot)),
            card,
            face,
            ability: TriggeredAbility::own(index),
            controller: s.controller(slot).into(),
        },
        ability: a,
        effect,
    })
}

/// What replaces a player's loss of the game.
pub(super) enum By<L: Layout> {
    /// An ability of the permanent in this slot.
    Permanent(L::Slot),
    /// These instructions of an effect that waited for the player's next loss, which is used up.
    Effect(Instead<L>),
}

/// What replaces `player`'s loss now, if anything does: a permanent they control ([`sources`]) or an
/// effect of a resolved spell or ability ([`State::next_losses`]), which this uses up. Where several
/// would do different things the player chooses one (see [CR 616.1]): "the affected player chooses
/// one to apply". Two effects of one instruction are alike, and the first to have begun applies. Each
/// effect is offered as the card it came from. One whose card is in no public zone, as the copy of a
/// spell leaves none, has nothing to be shown as, so it applies only when nothing else does.
///
/// [CR 616.1]: https://yawgatog.com/resources/magic-rules/#R6161
pub(super) fn which<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
) -> Result<Option<By<L>>, Full> {
    let mut options = sources(game.state, game.table, player)?;
    if !game.state.has_next_losses() {
        return Ok(choose(game, player, options)?.map(By::Permanent));
    }
    let mut waiting: Vec<(Option<L::Slot>, NextDrawAt<L>)> = Vec::new();
    for next in game.state.next_losses(player) {
        let same = |of: &NextDrawAt<L>| {
            let i = of.instead;
            (of.source, i.you, i.face, i.ability, i.part)
        };
        if waiting.iter().any(|(_, other)| same(other) == same(&next)) {
            continue;
        }
        let you = Some(next.instead.you);
        let shown = replacement::shown_of(game.state, game.table, next.source, you)?
            .filter(|&slot| !options.as_slice().contains(&Opt::Object(slot)));
        if let Some(slot) = shown {
            options.push(Opt::Object(slot))?;
        }
        waiting.push((shown, next));
    }
    let chosen = choose(game, player, options)?;
    let found = match chosen {
        Some(slot) => waiting.iter().find(|(shown, _)| *shown == Some(slot)),
        None => waiting.first(),
    };
    let Some((_, next)) = found else {
        return Ok(chosen.map(By::Permanent));
    };
    game.state.use_up_next_loss(player, next);
    let of = next.instead;
    let instead = replacement::ability_of(game.table, next.source, of.face, of.ability)
        .and_then(|ability| Some((ability, ability.next_loss_at(of.part)?)));
    let (ability, effect) = instead.expect("the instruction is in the ability it came from");
    crate::coverage::hit(ability);
    // An instruction of a spell is no numbered ability of its card, and is said by the spell's.
    let number = of.ability.unwrap_or(FaceAbility::Own(AbilityIx::new(0)));
    Ok(Some(By::Effect(Instead {
        of: AbilityRef {
            source: of.by,
            card: next.source,
            face: of.face,
            ability: TriggeredAbility::of(number),
            controller: of.you.into(),
        },
        ability,
        effect,
    })))
}

/// [`vellum_card::NextTime::LoseGame`]: starts an effect that has the controller of the resolving
/// spell or ability carry out `instead` in place of their next loss this turn. They stay "you" in it,
/// whatever becomes of its source.
#[cold]
#[inline(never)]
pub(crate) fn next_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    instead: &'static Effect,
) -> Result<Outcome<L>, Full> {
    let entry = &run.resolution().entry;
    let (by, you, x) = (entry.object(), entry.controller(), entry.x);
    let (card, face, ability) = run.resolution().text();
    let part = replacement::ability_of(run.game().table, card, face, ability)
        .and_then(|ability| ability.next_loss_part(instead))
        .expect("the instruction is in the ability it came from");
    let next = NextDraw {
        by,
        you,
        face,
        ability,
        part,
        each_draw: false,
        reads: NextDrawReads::X(x),
    };
    let duration = crate::continuous::lasting(vellum_card::Duration::EndOfTurn, you);
    let (game, resolution) = run.resolving();
    crate::continuous::start(game, resolution, Continuous::NextLoss(you, next), duration)?;
    Outcome::of(Bitboard::EMPTY, 1)
}

/// The permanents `player` owns that would be put into a graveyard by the check that finds their
/// loss, `doomed` as dying and as sacrificed, and that their controllers let go there rather than be
/// moved by the instructions ([CR 704.3]): the check "performs all applicable state-based actions
/// simultaneously as a single event", in which each can go to one place only. Those that the
/// instructions move are taken out of `doomed`. A creature whose destruction is replaced goes to no
/// graveyard, so nothing is asked about it.
///
/// [CR 704.3]: https://yawgatog.com/resources/magic-rules/#R7043
pub(super) fn dying_too<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    (dying, sacrifices): (&mut Bitboard<L::Slot>, &mut Bitboard<L::Slot>),
) -> Result<Bitboard<L::Slot>, Full> {
    let mut left = Bitboard::EMPTY;
    let lethal = super::replaced::lethal(s, t);
    let owned = (*dying | *sacrifices).filter(|slot| s.object(slot).owner() == Some(player));
    let owned: Vec<L::Slot> = (s.in_game_order(t, owned)?.iter()).copied().collect();
    for slot in owned {
        if lethal.contains(slot) && replacement::saves_from_damage(s, t, slot)? {
            continue;
        }
        let mut options = L::Queue::<Opt<L>, OPTIONS>::default();
        options.push(Opt::Object(slot))?;
        options.push(Opt::Done)?;
        let controller = s.controller(slot);
        if choose(&mut Game::new(s, t, sink), controller, options)?.is_some() {
            dying.remove(slot);
            sacrifices.remove(slot);
        } else {
            left.insert(slot);
        }
    }
    Ok(left)
}

/// Has `player` carry out `instead` as a resolution carries out instructions, leaving the objects of
/// `left_behind` where they are.
pub(super) fn carry_out<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    instead: Instead<L>,
    left_behind: Bitboard<L::Slot>,
) -> Result<(), Full> {
    let Instead {
        of,
        ability,
        effect,
    } = instead;
    let outer = std::mem::replace(&mut game.sink.left_behind, left_behind);
    let done = crate::zones::drawing::instructions(game, player, of, ability, effect, None, None);
    game.sink.left_behind = outer;
    done
}

/// How many state-based checks in a row must have performed something before a loss that is replaced
/// again is a loop: enough for an effect that ends between two checks to have ended.
const CHECKS_OF_A_LOOP: u8 = 4;

/// Whether the losses of `saved` are being replaced over and over: one of them would still lose the
/// game and still controls a permanent that has them carry out instructions instead. A player who
/// controls but does not own the permanent keeps it, and has ten poison counters or too few cards to
/// draw however often they do as it says. No player can act between two checks, so the actions are
/// mandatory (see [CR 104.4b]): "If a game that's not using the limited range of influence option
/// (including a two-player game) somehow enters a “loop” of mandatory actions, repeating a sequence
/// of events with no way to stop, the game is a draw."
///
/// [CR 104.4b]: https://yawgatog.com/resources/magic-rules/#R1044b
pub(super) fn repeats<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    saved: PlayerSet,
) -> Result<bool, Full> {
    if s.state_based_checks() < CHECKS_OF_A_LOOP {
        return Ok(false);
    }
    layers::refresh(s, t, sink)?;
    let causes = reasons(s, t);
    for player in saved.in_seat_order() {
        // The loss may be that of a teammate they lose with.
        let loses = |of: Seat| causes[of.index()].is_some() && s.lose_together(of).contains(player);
        if !s.players().any(loses) {
            continue;
        }
        // An effect that waits for the next loss is used up by it.
        if s.next_losses(player).next().is_some() {
            continue;
        }
        // Another replacement of the loss, such as one that restores their life total, may be chosen
        // the next time and end the loop.
        let options = sources(s, t, player)?;
        if !options.is_empty()
            && (options.iter())
                .all(|option| matches!(*option, Opt::Object(slot) if of(s, t, slot).is_some()))
        {
            return Ok(true);
        }
    }
    Ok(false)
}
