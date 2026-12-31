//! Two-player top-library creature dig followed by a fight between the two creatures that entered
//! ([`vellum_card::KeywordEffect::DigBothAndFight`]).
//!
//! Implements: none. Uses the library reveal, zone-change, and fight rules (see CR 401.4, CR 701.14a, CR 701.14b).

use vellum_card::{Filter, Players};

use crate::bitboard::Bitboard;
use crate::card::{Part, Prompt, Purpose, Stop};
use crate::filter::Evaluate;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices, fight};
use crate::layout::Layout;
use crate::replacement::event::{self, Entry, Reason};
use crate::state::{ObjectRef, Zone};
use crate::zones::library;

/// Has `opponent` reveal the top `look` cards of their library, optionally put one `filter` card
/// onto the battlefield, and put the rest into their graveyard. Then `run.you()` does the same.
/// If both players put a creature onto the battlefield this way, those two creatures fight each
/// other (see [CR 701.14a]).
///
/// [CR 701.14a]: https://yawgatog.com/resources/magic-rules/#R70114a
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    opponent: Players,
    look: u8,
    filter: &Filter,
) -> Result<Outcome<L>, Stop> {
    let their_creature = if let Some(opp) = run.one(opponent) {
        dig_one(run, opp, look, filter)?
    } else {
        None
    };
    let your_creature = dig_one(run, run.you(), look, filter)?;
    let (Some(a), Some(b)) = (their_creature, your_creature) else {
        return Ok(Outcome::NOTHING);
    };
    Ok(fight::fight_pair(run, a, b)?)
}

fn dig_one<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    look: u8,
    filter: &Filter,
) -> Result<Option<ObjectRef<L>>, Stop> {
    let shown = library::top(run.state(), player, u32::from(look));
    if shown.is_empty() {
        return Ok(None);
    }
    library::reveal_dig(run.game(), player, shown)?;
    let words = run.scene().words();
    let eligible = {
        let game = run.game();
        let (state, table) = (&*game.state, game.table);
        shown.filter(|slot| filter.matches(state, table, slot, player, &words))
    };
    let chosen = if eligible.is_empty() {
        None
    } else {
        let prompt = Prompt::new(Purpose::Choose)
            .part(Part::First)
            .count(u16::try_from(run.state().unstacked(shown).count()).unwrap_or(u16::MAX));
        let (game, resolution) = run.resolving();
        choices::may_pick(game, resolution, player, eligible, prompt)?
    };
    let mut entered = None;
    if let Some(slot) = chosen {
        let game = run.game();
        let (s, t, sink) = (&mut *game.state, game.table, &mut *game.sink);
        let entry = Entry {
            controller: Some(player),
            ..Entry::default()
        };
        event::move_batch_by(
            s,
            t,
            sink,
            player,
            Bitboard::single(slot),
            Zone::Battlefield,
            Reason::Effect,
            entry,
        )?;
        if run.state().permanent_at(slot).is_some() {
            entered = Some(run.state().object_ref(slot));
        }
    }
    let left = shown & run.state().in_zone(Zone::Library);
    if !left.is_empty() {
        library::rest_to_graveyard(run.game(), player, left)?;
    }
    Ok(entered)
}
