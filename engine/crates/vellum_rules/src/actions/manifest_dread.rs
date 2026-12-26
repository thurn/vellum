//! Manifest dread ([CR 701.62](https://yawgatog.com/resources/magic-rules/#R70162)).
//!
//! Implements: CR 701.62

use vellum_card::{Players, prompt};

use super::manifest::{allowed, manifest};
use crate::bitboard::Bitboard;
use crate::card::{Act, FaceIx, Prompt, Purpose, Stop};
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::choices;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue};
use crate::replacement::event::{EventKind, Reason};
use crate::resolution::Resolution;
use crate::stack::trigger;
use crate::state::{LinkKind, Memo, Zone};
use crate::{zones, zones::library};

/// `player` manifests dread
/// ([CR 701.62a](https://yawgatog.com/resources/magic-rules/#R70162a)): "'Manifest dread'
/// means 'Look at the top two cards of your library. Manifest one of them, then put the
/// cards you looked at that were not manifested this way into your graveyard.'" With one
/// card in the library, that one is manifested; with none, nothing happens. Returns the card
/// chosen to manifest, if any.
///
/// Then its triggers are looked for ([CR 701.62b]): "An ability that triggers whenever a player
/// manifests dread triggers after the process described in rule 701.62a is complete, even if
/// some or all of those actions were impossible." So an empty library triggers it too.
///
/// [CR 701.62b]: https://yawgatog.com/resources/magic-rules/#R70162b
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
pub fn manifest_dread<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
) -> Result<Option<L::Slot>, Stop> {
    let top = library::top(game.state, player, 2);
    if top.is_empty() {
        raise(game, player, top)?;
        return Ok(None);
    }
    zones::look_at(game, player, top);
    let prompt = Prompt::new(Purpose::ManifestDread)
        .count(2)
        .most(1)
        .places(prompt::Place::Battlefield, prompt::Place::Graveyard);
    // See CR 608.2d: "The player can’t choose an option that’s illegal or impossible".
    // A prohibited entry leaves both looked-at cards eligible for the graveyard.
    let legal = allowed(game, top, player, FaceIx::DOWN)?;
    let chosen = if legal.is_empty() {
        None
    } else {
        let card = choices::pick(game, resolution, player, legal, prompt)?;
        manifest(
            game,
            card,
            player,
            vellum_card::FaceDownWay::Manifest,
            false,
        )?;
        Some(card)
    };
    let rest = top.filter(|slot| game.state.object(slot).zone() == Zone::Library);
    zones::move_all_by(game, player, rest, Zone::Graveyard, Reason::Effect)?;
    raise(game, player, rest)?;
    Ok(chosen)
}

/// Matches `player` having manifested dread against the act triggers of the game. The trigger
/// records the card of `rest` that is in the graveyard. Both are there when neither could be
/// manifested, and then the second is linked to the first ([`LinkKind::Buried`]), because a
/// trigger has room for one object. A card that a replacement effect sent elsewhere was not put
/// into the graveyard this way. One test in a game with no card that listens for acts.
fn raise<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    rest: Bitboard<L::Slot>,
) -> Result<(), Full> {
    let (s, t) = (&mut *game.state, game.table);
    if !t.listens_anywhere().hears(EventKind::Acted) {
        return Ok(());
    }
    let buried = rest.filter(|slot| s.object(slot).zone() == Zone::Graveyard);
    let buried = s.in_game_order(t, buried)?;
    let first = buried.iter().next().map(|&slot| s.object_ref(slot));
    if let Some(first) = first {
        for &slot in buried.iter().skip(1) {
            s.remember(slot, Memo::linked(LinkKind::Buried, first))?;
        }
    }
    trigger::player_acted_on(s, t, player, Act::ManifestsDread, first)
}

/// [`Effect::ManifestDread`](vellum_card::Effect::ManifestDread): "[Player] manifests dread"
/// (CR 701.62a), each in turn order. The outcome is the permanents manifested.
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
) -> Result<Outcome<L>, Stop> {
    let mut manifested = Bitboard::EMPTY;
    for player in run.in_turn_order(players) {
        let (game, resolution) = run.resolving();
        if let Some(card) = manifest_dread(game, resolution, player)? {
            manifested.insert(card);
        }
    }
    Ok(run.now_in(manifested, Zone::Battlefield))
}
