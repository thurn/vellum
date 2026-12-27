//! Shuffle ([CR 701.24](https://yawgatog.com/resources/magic-rules/#R70124)).
//!
//! Implements: CR 701.24

use vellum_card::{Act, Objects, Players};

use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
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
