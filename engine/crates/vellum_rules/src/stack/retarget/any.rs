//! "You may choose new targets for any number of other spells and/or abilities"
//! ([`StackEffect::RetargetAnyOthers`]): the entries are picked first, one at a time and among
//! those whose targets could change, and then each is changed in the order picked, as one that an
//! effect names is ([`super::choose_new_targets`]).
//!
//! Implements: none. The parent module declares the rules of changing targets.
//!
//! [`StackEffect::RetargetAnyOthers`]: vellum_card::StackEffect::RetargetAnyOthers

use vellum_card::{Prompt, Purpose};

use super::{Chooser, choose_new_targets, every, settle};
use crate::bitboard::Bitboard;
use crate::card::{Flow, Stop};
use crate::casting::NewTargets;
use crate::decision::{OPTIONS, Opt};
use crate::fixed::Full;
use crate::interpret::{Run, choices};
use crate::layout::{Layout, Queue as _};
use crate::objects::copy::peel_spell_copy;
use crate::state::StackEntry;

/// [`vellum_card::StackEffect::RetargetAnyOthers`]. With nothing whose targets could change, there
/// is nothing to ask.
#[cold]
#[inline(never)]
pub(crate) fn any_others_instruction<L: Layout>(run: &mut Run<'_, '_, L>) -> Flow {
    run.carry_out_or_nothing(None)?;
    let mut picked = pick_entries(run)?;
    for at in 0..picked.len() {
        let (done, waiting) = picked.split_at_mut(at + 1);
        let place = done[at];
        let before = NewTargets::of(run.state(), &run.state().stack()[place]);
        let changed = choose_new_targets(run, run.you(), place, waiting)?;
        let chooser = Chooser::Player(run.you(), None);
        settle(run, &before, changed, chooser)?;
    }
    Ok(())
}

/// Moves each of `places` that is at or above `peeled`, where an entry was put on the stack, up
/// past it.
pub(super) fn move_past(places: &mut [usize], peeled: usize) {
    for place in places {
        if *place >= peeled {
            *place += 1;
        }
    }
}

/// Asks the ability's controller for the entries to change, until they end the picks or none is
/// left, and returns their places in the order picked. An entry that stands for several copies has
/// one of them picked at a time, which gets an entry of its own.
fn pick_entries<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<Vec<usize>, Stop> {
    let you = run.you();
    let mut picked = Vec::new();
    loop {
        let (mut spells, mut abilities) = (Bitboard::EMPTY, Vec::new());
        for place in (0..run.state().stack().len()).rev() {
            if picked.contains(&place) || !could_change(run, place)? {
                continue;
            }
            match run.state().stack()[place].spell() {
                Some(spell) => spells.insert(spell.slot),
                None => abilities.push(place),
            }
        }
        if spells.is_empty() && abilities.is_empty() {
            return Ok(picked);
        }
        let (game, resolution) = run.resolving();
        let mut list: L::Queue<Opt<L>, OPTIONS> = Default::default();
        list.push(Opt::Done)?;
        for place in abilities {
            list.push(Opt::Ability(crate::layout::index::<L>(place)))?;
        }
        for &spell in choices::pick_options(game, spells)?.as_slice() {
            list.push(spell)?;
        }
        // "Any number of", which has no most to say.
        let prompt = Prompt::new(Purpose::Choose).most(u16::MAX);
        let depth = game.state.stack().len();
        let pick = choices::pick_among(game, resolution, you, list, prompt)?;
        let place = if let Opt::Ability(place) = pick {
            game.state.peel_stack_entry(place.into())?
        } else if let Opt::Object(slot) = pick {
            let slot = peel_spell_copy(game.state, game.table, game.sink, slot)?;
            (game.state.spell_stack_position(slot)).expect("a spell on the stack")
        } else {
            return Ok(picked);
        };
        if game.state.stack().len() > depth {
            move_past(&mut picked, place);
        }
        picked.push(place);
    }
}

/// Whether the entry at `place` is another than the resolving one, and some target of it could
/// change.
fn could_change<L: Layout>(run: &mut Run<'_, '_, L>, place: usize) -> Result<bool, Full> {
    let own = run.resolution().entry.spell();
    let entry = &run.state().stack()[place];
    if own.is_some() && StackEntry::spell(entry) == own {
        return Ok(false);
    }
    let (game, _) = run.resolving();
    for index in 0..game.state.stack()[place].targets.len() {
        let original = game.state.stack()[place].clone();
        let changes = every::Changes::Any(&original);
        let (others, _) = every::completing(game.state, game.table, place, index, changes)?;
        if !super::is_empty(&others) {
            return Ok(true);
        }
    }
    Ok(false)
}
