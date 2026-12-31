//! Shuffle ([CR 701.24](https://yawgatog.com/resources/magic-rules/#R70124)).
//!
//! Implements: CR 701.24

use vellum_card::{Act, Objects, Players};
use vellum_kernel::Number as _;

use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, PerPlayer, Queue, Table};
use crate::replacement::event::{Event, EventKind, Reason, Sink};
use crate::state::{State, Zone};
use crate::table::GameTable;
use crate::zones;

/// Shuffles a player's library
/// ([CR 701.24a](https://yawgatog.com/resources/magic-rules/#R70124a)): "To shuffle a
/// library or a face-down pile of cards, randomize the cards within it so that no player
/// knows their order." The order comes from the game's stream for shuffles
/// ([`crate::chance`]).
pub fn shuffle<L: Layout>(game: &mut Game<'_, L>, player: Seat) -> Result<(), Full> {
    game.state.shuffle_library(player)?;
    shuffled(game.state, game.table, game.sink, player)
}

/// Says that `player`'s library has been shuffled: as an event, and as the act that "whenever an
/// opponent shuffles their library" listens for.
pub(crate) fn shuffled<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
) -> Result<(), Full> {
    sink.note(Event::LibraryShuffled { player });
    if t.listens_anywhere().hears(EventKind::Acted) {
        crate::stack::trigger::player_acted(s, t, player, Act::ShuffleLibrary)?;
        // A spell or ability that the player controls caused it, not another player's.
        if sink.resolving_for == Some(player) {
            crate::stack::trigger::player_acted(s, t, player, Act::ShuffleLibraryByOwnEffect)?;
        }
    }
    Ok(())
}

/// [`Effect::Shuffle`](vellum_card::Effect::Shuffle): "[Player] shuffles their library"
/// ([`shuffle`]). The outcome counts the libraries shuffled, including an empty library
/// ([CR 701.24e]): "If an effect causes a player to shuffle a library containing zero or
/// one cards, abilities that trigger when a library is shuffled will still trigger."
///
/// [CR 701.24e]: https://yawgatog.com/resources/magic-rules/#R70124e
#[cold]
#[inline(never)]
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
) -> Result<Outcome<L>, Full> {
    let who = run.scene().players(players);
    let shuffled = shuffle_for_players(run, who)?;
    Outcome::of(Bitboard::EMPTY, shuffled)
}

/// [`Effect::ShuffleInto`](vellum_card::Effect::ShuffleInto): "[Player] shuffles [cards] into
/// their library." The cards go to their owners' libraries together
/// (see [CR 400.3](https://yawgatog.com/resources/magic-rules/#R4003)), and then each of the
/// players shuffles, in turn order
/// (see [CR 101.4](https://yawgatog.com/resources/magic-rules/#R1014)), whether or not any card
/// was theirs
/// ([CR 701.24d](https://yawgatog.com/resources/magic-rules/#R70124d)): "If an effect would
/// cause a player to shuffle a set of objects into a library, that library is shuffled even
/// if there are no objects in that set." The outcome is the cards that are in a library.
///
/// Players who share a library ([`crate::state::State::zone_owners`]) shuffle it once, by the
/// first of them in turn order: shuffling it again would randomize what is already random.
pub(crate) fn into_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    cards: Objects,
) -> Result<Outcome<L>, Full> {
    // A target player who is no longer legal shuffles nothing: the part of the effect for
    // which the target is illegal does nothing (see CR 608.2b).
    if matches!(players, Players::Target(_)) && run.scene().players(players).is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let objects = cards;
    let cards = run.elsewhere_than(objects, Zone::Library);
    // A card that leaves a shared graveyard is taken by the player who shuffles it in, or by
    // the controller of the spell or ability when several players do.
    // The players are read once, before the cards move: "its owner" of the card being shuffled
    // in can't be read after it has moved (see CR 400.7): "An object that moves from one zone to
    // another becomes a new object with no memory of, or relation to, its previous existence."
    let who = if let Players::OwnerOf(objects) = players {
        run.scene().owners_to_shuffle(objects)
    } else {
        run.scene().players(players)
    };
    let taker = (who.sole()).unwrap_or_else(|| run.taker());
    // "Its mana value" and "that player" of a target that was shuffled in are read by a later
    // instruction as they last were on the battlefield (see CR 608.2h).
    if matches!(objects, Objects::Target(_)) {
        run.remember(cards)?;
    }
    let from_battlefield = cards & run.state().in_zone(Zone::Battlefield);
    zones::move_all_by(run.game(), taker, cards, Zone::Library, Reason::Effect)?;
    shuffle_for_players(run, who)?;
    // A permanent that left the battlefield counts even if a replacement effect sent it to
    // another zone (such as a commander to the command zone) or if it was a token.
    let moved = run.state().in_zone(Zone::Library) & cards;
    let left_bf = from_battlefield.filter(|slot| {
        !matches!(
            run.state().object(slot).zone(),
            Zone::Battlefield | Zone::Merged
        )
    });
    Ok(Outcome::acted_on(run.state(), moved | left_bf))
}

/// [`Effect::ShuffleTogether`](vellum_card::Effect::ShuffleTogether): "Shuffle the sets into
/// their owners' libraries together and remember each owner's count."
///
/// The cards and permanents move to their owners' libraries simultaneously (see [CR 400.3],
/// see [CR 608.2c]), and each player shuffles in turn order (see [CR 101.4], [CR 701.24a],
/// [CR 701.24d]). Each owner's count is the number of objects they owned (including tokens,
/// which cease to exist before the shuffle so none can be drawn; see [CR 704.5d]) that
/// actually moved into a library: one redirected elsewhere by a replacement effect does not
/// count (see [CR 400.7]). Players who share a library shuffle it once.
///
/// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
/// [CR 400.3]: https://yawgatog.com/resources/magic-rules/#R4003
/// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
/// [CR 608.2c]: https://yawgatog.com/resources/magic-rules/#R6082c
/// [CR 701.24a]: https://yawgatog.com/resources/magic-rules/#R70124a
/// [CR 701.24d]: https://yawgatog.com/resources/magic-rules/#R70124d
/// [CR 704.5d]: https://yawgatog.com/resources/magic-rules/#R7045d
#[cold]
#[inline(never)]
pub(crate) fn together_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    cards: Objects,
) -> Result<Outcome<L>, Full> {
    if matches!(players, Players::Target(_)) && run.scene().players(players).is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let who = run.scene().players(players);
    let candidates = run.elsewhere_than(cards, Zone::Library);
    let candidates = candidates & !run.game().sink.left_behind;
    let mut moving = Bitboard::EMPTY;
    let mut entries: Vec<(L::Slot, Seat, L::Count)> = Vec::new();
    {
        let table = run.game().table;
        let s = run.state();
        for &slot in s.in_game_order(table, candidates)?.iter() {
            let Some(owner) = s
                .object(slot)
                .owner()
                .or_else(|| s.controller_or_owner(slot))
                // A card in a graveyard that players share is the one player's who shuffles it in.
                .or_else(|| who.sole())
            else {
                continue;
            };
            if !who.contains(owner) {
                continue;
            }
            let each = usize::try_from(s.multiplicity(slot)).map_err(|_| Full::here())?;
            let count = L::Count::try_from_usize(each).ok_or(Full::here())?;
            moving.insert(slot);
            entries.push((slot, owner, count));
        }
    }
    let taker = (who.sole()).unwrap_or_else(|| run.taker());
    if !moving.is_empty() {
        zones::move_all_by(run.game(), taker, moving, Zone::Library, Reason::Effect)?;
    }
    let mut counts: PerPlayer<L, L::Count> = Table::filled(L::Count::ZERO);
    let mut tokens_in_library = Bitboard::EMPTY;
    let mut total = L::Count::ZERO;
    {
        let s = run.state();
        for &(slot, owner, count) in &entries {
            if s.object(slot).zone() == Zone::Library {
                counts[owner.index()] = counts[owner.index()]
                    .checked_add(count)
                    .ok_or(Full::here())?;
                total = total.checked_add(count).ok_or(Full::here())?;
                if s.object(slot).is_token() {
                    tokens_in_library.insert(slot);
                }
            }
        }
    }
    if !tokens_in_library.is_empty() {
        run.game().state.reclaim_tokens(tokens_in_library)?;
    }
    run.set_shuffled_for(counts);
    shuffle_for_players(run, who)?;
    let moved = run.state().in_zone(Zone::Library) & moving;
    Ok(Outcome::of_count(moved, total))
}

#[inline]
pub(crate) fn shuffle_for_players<L: Layout>(
    run: &mut Run<'_, '_, L>,
    who: PlayerSet,
) -> Result<u32, Full> {
    let libraries = run.state().zone_owners(Zone::Library).count();
    let libraries = usize::try_from(libraries).unwrap_or(usize::MAX);
    let mut shuffled = 0;
    for player in run.state().players_in_turn_order(who).take(libraries) {
        shuffle(run.game(), player)?;
        shuffled += 1;
    }
    Ok(shuffled)
}
