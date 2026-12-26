//! Dungeons: venturing, triggering room abilities, and completing dungeons.
//!
//! A dungeon is a card outside the game that its owner brings into the command zone as they
//! first venture. The kernel's `PlayerMarks` store holds where each player is: the dungeon
//! they have in the command zone, by its number among the game table's dungeon cards
//! (`GameTable::dungeon`), the room their venture marker is on, and how many dungeons they
//! have completed. No object stands for a dungeon. A room's ability is fired as a
//! designation's is, with the dungeon's card as the ability's card and no source object.
//!
//! All of it runs only in a game whose table has [`Capability::Dungeons`].
//!
//! Implements: CR 309.2a, CR 309.4a, CR 309.4c, CR 309.5a, CR 309.5b, CR 309.6, CR 309.7, CR 701.49

use vellum_card::{Act, Governed, Players, Prompt, Purpose, Room, Span, Subtype};
use vellum_kernel::{Number as _, UnsignedNumber as _};

use crate::PlayerSet;
use crate::card::{AbilityIx, FaceIx, Stop};
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::replacement::event::{EventKind, Sink};
use crate::stack::trigger;
use crate::state::{
    AbilityRef, Count, PendingTrigger, RuleKind, State, TriggerInfo, TriggeredAbility,
};
use crate::table::{Capability, GameTable};

/// The rooms of the dungeon card `card`, in printed order, the topmost first: each the index
/// of its ability on the card's face, and the room.
#[allow(
    clippy::disallowed_methods,
    reason = "a dungeon card in the command zone is its printed face: nothing changes it"
)]
pub(crate) fn rooms(
    t: &GameTable,
    card: impl vellum_kernel::ids::CardId,
) -> impl Iterator<Item = (AbilityIx, &'static Room)> {
    (0u8..)
        .zip(t.def(card).face(FaceIx::FRONT).abilities)
        .filter_map(|(index, ability)| Some((AbilityIx::new(index), ability.room_of()?)))
}

/// The room at place `room` among the rooms of `card`.
fn room_at(
    t: &GameTable,
    card: impl vellum_kernel::ids::CardId,
    room: u8,
) -> Option<(AbilityIx, &'static Room)> {
    rooms(t, card).nth(usize::from(room))
}

/// The place among the rooms of `card` of the room named `name`.
fn place_of(t: &GameTable, card: impl vellum_kernel::ids::CardId, name: &str) -> Option<u8> {
    let at = rooms(t, card).position(|(_, room)| room.name == name)?;
    u8::try_from(at).ok()
}

/// Each of `players`, in turn order, ventures into the dungeon. A specified quality
/// limits which dungeon they may bring in ([CR 701.49d]): "If a player is
/// instructed to “venture into [quality]” while they don't own a dungeon card in the command
/// zone, they choose a dungeon card they own from outside the game with the indicated quality
/// and put it into the command zone. ... If they already own a dungeon card in the command
/// zone, they follow the normal procedure for venturing into the dungeon outlined in
/// 701.49b–c." A venture is no object the instructions after can name, so the outcome is
/// nothing.
///
/// [CR 701.49d]: https://yawgatog.com/resources/magic-rules/#R70149d
pub(crate) fn venture_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    quality: Option<Subtype>,
) -> Result<Outcome<L>, Stop> {
    if !run.game().table.can(Capability::Dungeons) {
        return Ok(Outcome::NOTHING);
    }
    for player in run.in_turn_order(players) {
        let game = run.game();
        if may_venture(game.state, game.table, player)? {
            game.state.count(game.table, Count::Ventures, player)?;
            venture(run, player, quality)?;
        }
    }
    Ok(Outcome::NOTHING)
}

/// Whether `player` may venture into the dungeon now. A rule change in force for them may say
/// they can't do so more than a number of times each turn ([`Governed::VentureCap`]): once they
/// have, an instruction to venture does nothing (see [CR 101.2]): "When a rule or effect allows or
/// directs something to happen, and another effect states that it can't happen, the “can't” effect
/// takes precedence." The venture may follow an instruction of the same resolution that left the
/// layer results stale, so they are brought up to date first. One test in a game with no such card.
///
/// [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
fn may_venture<L: Layout>(s: &mut State<L>, t: &GameTable, player: Seat) -> Result<bool, Full> {
    let caps = t.rules_of(RuleKind::VentureCap);
    if caps.is_empty() {
        return Ok(true);
    }
    crate::continuous::layers::rederive(s, t)?;
    let ventured = s.counted(t, Count::Ventures, Span::ThisTurn, player);
    let ventured = ventured.to_u32_saturating();
    Ok(!s.rules_for(player).common(caps).iter().any(
        |id| matches!(t.rule(id).what, Governed::VentureCap(limit) if ventured >= u32::from(limit)),
    ))
}

/// `player` ventures into the dungeon, with an optional subtype restriction.
///
/// With no dungeon in the command zone, they bring one in ([CR 701.49a]): "they choose a
/// dungeon card they own from outside the game and put it into the command zone. They put
/// their venture marker on the topmost room."
///
/// On any room but the bottommost, they move on ([CR 701.49b]): "they choose an adjacent
/// room, following the direction of an arrow pointing away from their current room. If there
/// are multiple arrows pointing away from the room the player's venture marker is in, they
/// choose one of them to follow."
///
/// On the bottommost room, they complete the dungeon and begin another ([CR 701.49c]): "they
/// remove that dungeon card from the game. Doing so causes the player to complete that
/// dungeon (see rule 309.7). They then choose an appropriate dungeon card they own from
/// outside the game, put it into the command zone, and put their venture marker on the
/// topmost room of that dungeon." So do the rules of dungeons ([CR 309.5b]): "they remove
/// that dungeon card from the game. They then choose a dungeon card they own from outside the
/// game and put it into the command zone. They put their venture marker on the topmost room."
///
/// [CR 309.5b]: https://yawgatog.com/resources/magic-rules/#R3095b
/// [CR 701.49a]: https://yawgatog.com/resources/magic-rules/#R70149a
/// [CR 701.49b]: https://yawgatog.com/resources/magic-rules/#R70149b
/// [CR 701.49c]: https://yawgatog.com/resources/magic-rules/#R70149c
#[cold]
#[inline(never)]
fn venture<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    quality: Option<Subtype>,
) -> Result<(), Stop> {
    let game = run.game();
    let place = game.state.dungeon_place(player);
    let current = game.table.dungeon::<L::Card>(place.dungeon());
    let Some((card, _)) = current else {
        return enter(run, player, quality);
    };
    let Some((_, room)) = room_at(game.table, card, place.room()) else {
        return Ok(());
    };
    if room.is_bottommost() {
        complete(game.state, game.table, game.sink, player)?;
        return enter(run, player, quality);
    }
    let mut next = room
        .leads_to
        .iter()
        .filter_map(|name| place_of(game.table, card, name));
    let into = match (next.next(), next.next()) {
        (Some(only), None) => only,
        (Some(_), Some(_)) => {
            let options = room
                .leads_to
                .iter()
                .filter_map(|name| place_of(game.table, card, name));
            let (game, resolution) = run.resolving();
            choices::number_among(
                game,
                resolution,
                player,
                options,
                Prompt::new(Purpose::Room),
            )?
        }
        (None, _) => return Ok(()),
    };
    Ok(move_into(run.game(), player, card, into)?)
}

/// `player` brings an eligible dungeon into the command zone with the venture marker on
/// its topmost room, whose ability triggers. If the table has no eligible dungeon, nothing happens.
///
/// [CR 309.2a](https://yawgatog.com/resources/magic-rules/#R3092a): "If a player ventures
/// into the dungeon while they don't own a dungeon card in the command zone, they choose a
/// dungeon card they own from outside the game and put it into the command zone."
///
/// [CR 309.4a](https://yawgatog.com/resources/magic-rules/#R3094a): "As a player puts a
/// dungeon they own into the command zone, they put their venture marker on the topmost
/// room."
fn enter<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    quality: Option<Subtype>,
) -> Result<(), Stop> {
    let (game, resolution) = run.resolving();
    let number = if let Some(quality) = quality {
        let Some(number) = game.table.dungeon_of(quality) else {
            return Ok(());
        };
        number
    } else {
        let mut eligible = game.table.venture_dungeons();
        match (eligible.next(), eligible.next()) {
            (None, _) => return Ok(()),
            (Some(only), None) => only,
            (Some(first), Some(second)) => choices::number_among(
                game,
                resolution,
                player,
                [first, second].into_iter().chain(eligible),
                Prompt::new(Purpose::Dungeon),
            )?,
        }
    };
    let Some((card, _)) = game.table.dungeon::<L::Card>(number) else {
        return Ok(());
    };
    game.state.enter_dungeon(player, number);
    Ok(room_triggers(game, player, card, 0)?)
}

/// `player` moves their venture marker into the room at place `room` of their dungeon
/// `card`, whose ability triggers ([CR 309.5a]): "they move their venture marker from the
/// room it is on to the next room, following the direction of an arrow pointing away from
/// the room their venture marker is on."
///
/// [CR 309.5a]: https://yawgatog.com/resources/magic-rules/#R3095a
fn move_into<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    card: L::Card,
    room: u8,
) -> Result<(), Full> {
    game.state.move_venture_marker(player, room);
    room_triggers(game, player, card, room)
}

/// The ability of the room at place `room` of `player`'s dungeon `card` triggers, with no
/// source, controlled by `player`, who owns the dungeon
/// ([CR 309.4c](https://yawgatog.com/resources/magic-rules/#R3094c)): "The full text of each
/// room ability is “When you move your venture marker into this room, [effect.]” As long as a
/// dungeon card is in the command zone, its abilities may trigger. Each room ability is
/// controlled by the player who owns the dungeon card that is that ability's source." It
/// waits, as every triggered ability does, for the next time a player would receive priority. An
/// effect may have it trigger more than once ([`trigger::queue_room`]).
fn room_triggers<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    card: L::Card,
    room: u8,
) -> Result<(), Full> {
    let Some((ability, _)) = room_at(game.table, card, room) else {
        return Ok(());
    };
    let pending = PendingTrigger {
        of: AbilityRef {
            source: None,
            card,
            face: FaceIx::FRONT,
            ability: TriggeredAbility::own(ability),
            controller: player.into(),
        },
        info: TriggerInfo::new(None, player, L::Count::ZERO),
        words: None,
        batch: Default::default(),
    };
    trigger::queue_room(game.state, game.table, pending)
}

/// `player` completes their dungeon as it leaves the game, and the abilities that trigger on that do
/// ([`Act::CompletesDungeon`]).
///
/// [CR 309.7](https://yawgatog.com/resources/magic-rules/#R3097): "A player completes a
/// dungeon as that dungeon card is removed from the game."
fn complete<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
) -> Result<(), Full> {
    s.complete_dungeon(player)?;
    // Completing a dungeon marks the layer results stale for static abilities that count
    // completed dungeons; refresh before another instruction or trigger reads characteristics.
    crate::continuous::layers::refresh(s, t, sink)?;
    if t.listens_anywhere().hears(EventKind::Acted) {
        trigger::player_acted(s, t, player, Act::CompletesDungeon)?;
    }
    Ok(())
}

/// Whether `of` is the ability of a room of `player`'s dungeon `card`.
fn of_dungeon<L: Layout>(
    of: &AbilityRef<L, TriggeredAbility>,
    player: Seat,
    card: L::Card,
) -> bool {
    of.source.is_none() && of.card == card && of.controller.seat() == player
}

/// The state-based action of dungeons: each player whose venture marker is on the bottommost
/// room of their dungeon, with no ability of that dungeon waiting to be put on the stack or
/// on it, removes the dungeon and completes it. Returns whether anyone did.
///
/// State-based actions are performed at once, and an ability that triggers on the completion looks
/// at the game after all of them (see CR 603.2): a permanent put into the graveyard in the same check
/// doesn't trigger, and a card in the graveyard that was put there in it does. So
/// [`crate::sba::check`] calls this only when nothing else is left to do.
///
/// [CR 309.6](https://yawgatog.com/resources/magic-rules/#R3096): "If a player's venture
/// marker is on the bottommost room of a dungeon card, and that dungeon card isn't the source
/// of a room ability that has triggered but not yet left the stack, the dungeon card's owner
/// removes it from the game."
///
/// [CR 309.7](https://yawgatog.com/resources/magic-rules/#R3097): "A player completes a
/// dungeon as that dungeon card is removed from the game."
#[cold]
#[inline(never)]
pub(crate) fn complete_finished<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<bool, Full> {
    let mut any = false;
    for player in s.players().in_seat_order() {
        let place = s.dungeon_place(player);
        let Some((card, _)) = t.dungeon::<L::Card>(place.dungeon()) else {
            continue;
        };
        let bottommost =
            room_at(t, card, place.room()).is_none_or(|(_, room)| room.is_bottommost());
        if bottommost && !trigger::waiting_or_on_stack(s, |of| of_dungeon(of, player, card)) {
            complete(s, t, sink, player)?;
            any = true;
        }
    }
    Ok(any)
}

/// Whether there is a player among `players` and every one has completed a dungeon (see
/// CR 309.7).
pub(crate) fn completed<L: Layout>(s: &State<L>, players: PlayerSet) -> bool {
    let mut each = players.in_seat_order().peekable();
    each.peek().is_some() && each.all(|p| s.dungeon_place(p).completed() > 0)
}
