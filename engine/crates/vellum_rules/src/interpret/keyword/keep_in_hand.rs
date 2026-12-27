//! "Each player chooses up to seven cards in their hand, then shuffles the rest into their
//! library" ([`vellum_card::PlayersEffect::KeepInHandShuffleRest`]).
//!
//! Implements: none. Shuffles as `actions::shuffle` does.

use vellum_card::prompt::Place;
use vellum_card::{Players, Prompt, Purpose};

use crate::actions::shuffle::shuffle_for_players;
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::replacement::event::Reason;
use crate::state::{Zone, ZoneKey};
use crate::zones;

/// Each of `players` chooses in turn order up to `most` cards of their hand to keep, without
/// showing which, and only then do the others go into their libraries together (see [CR 101.4]):
/// "Then the actions happen simultaneously." Each of the players then shuffles, one who kept
/// their whole hand too (see [CR 701.24d]): "that library is shuffled even if there are no
/// objects in that set." The outcome is the cards that went into a library.
///
/// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
/// [CR 701.24d]: https://yawgatog.com/resources/magic-rules/#R70124d
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    most: u8,
) -> Result<Outcome<L>, Stop> {
    let who = run.scene().players(players);
    let mut rest = Bitboard::EMPTY;
    for player in run.in_turn_order(players) {
        let s = run.state();
        // A token returned to a hand by the same spell is there until state-based actions are
        // next checked (see CR 704.5d), and it is no card to keep (see CR 111.6).
        let mut left =
            (s.zone(ZoneKey::Of(player, Zone::Hand))).filter(|slot| !s.object(slot).is_token());
        // How many cards a hand holds is public, so a player with none is not asked.
        for more in (1..=most).rev() {
            if left.is_empty() {
                break;
            }
            let (game, resolution) = run.resolving();
            let prompt = Prompt::new(Purpose::Choose)
                .most(u16::from(more))
                .places(Place::None, Place::None);
            let Some(kept) = choices::hidden_pick(game, resolution, player, left, prompt)? else {
                break;
            };
            left.remove(kept);
        }
        rest |= left;
    }
    let taker = run.taker();
    zones::move_all_by(run.game(), taker, rest, Zone::Library, Reason::Effect)?;
    let shuffled_in = run.state().in_zone(Zone::Library) & rest;
    shuffle_for_players(run, who)?;
    Ok(Outcome {
        hidden: true,
        ..Outcome::acted_on(run.state(), shuffled_in)
    })
}
