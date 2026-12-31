//! Cards of the top of a library exiled and then shared between two players
//! ([`vellum_card::Taken::ExileThenShare`]).
//!
//! Implements: none. Uses the library's ordering, the shuffle and the zone mutators.

use vellum_card::{Choose, Filter, Players, PutTo, prompt};

use super::put;
use crate::actions::shuffle;
use crate::bitboard::Bitboard;
use crate::card::{Prompt, Purpose, Stop};
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::state::Zone;
use crate::zones;

/// "Look at the top [look] cards of your library, exile up to [max] [filter] cards from among
/// them, then shuffle. [Chooser] may choose one of the exiled cards and put it onto the
/// battlefield under their control. Put the rest onto the battlefield under your control."
///
/// The steps are taken in that order (see [CR 608.2c]): "The controller of the spell or ability
/// follows its instructions in the order written." Only the player whose library it is sees the
/// cards looked at. The exiled cards are face up, so `chooser` picks among cards that everyone
/// sees, and the library is shuffled even if nothing was exiled. With no exiled card, `chooser`
/// is asked nothing. The outcome is the exiled cards.
///
/// [CR 608.2c]: https://yawgatog.com/resources/magic-rules/#R6082c
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    look: u32,
    (filter, max): (Filter, u8),
    chooser: Players,
) -> Result<Outcome<L>, Stop> {
    let mut shared = Bitboard::EMPTY;
    for player in run.in_turn_order(players) {
        let looked = super::top(run.state(), player, look);
        zones::look_at(run.game(), player, looked);
        let choose = Choose {
            count: max,
            up_to: true,
            filter,
            to: PutTo::Exile,
            different: None,
        };
        let none = prompt::Place::None;
        let picked = put::choose_from_look(run, player, looked, 0, none, choose, true)?;
        shuffle::shuffle(run.game(), player)?;
        // A replacement effect may have put a card somewhere else.
        let mut rest = picked & run.state().in_zone(Zone::Exile);
        shared |= rest;
        if rest.is_empty() {
            continue;
        }
        if let Some(chooser) = choices::choose_a_player(run, player, chooser)? {
            let offer = Prompt::new(Purpose::Look)
                .count(u16::try_from(run.state().each_token(rest).count()).unwrap_or(u16::MAX))
                .most(1)
                .places(prompt::Place::Battlefield, prompt::Place::None);
            let (game, resolution) = run.resolving();
            let taken = resolution.described_by(filter, |resolution| {
                choices::pick_or_end(game, resolution, chooser, rest, offer)
            })?;
            if let Some(card) = taken {
                rest.remove(card);
                let card = Bitboard::single(card);
                zones::put_onto_battlefield_under(run.game(), chooser, card, false)?;
            }
        }
        zones::put_onto_battlefield_under(run.game(), player, rest, false)?;
    }
    Ok(Outcome::acted_on(run.state(), shared))
}
