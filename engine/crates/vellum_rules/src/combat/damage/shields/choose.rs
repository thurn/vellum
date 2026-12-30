//! The source a player chooses for a shield or a redirection (see CR 609.7a).
//!
//! Implements: none. The parent module declares the rules.

use vellum_card::prompt::Prompt;
use vellum_card::{Filter, Objects};

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::decision::{Candidates, DecisionKind, OPTIONS, Opt};
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::interpret::Run;
use crate::interpret::choices;
use crate::layout::{Layout, Queue};
use crate::replacement::damage::{accepts_source, colorless};
use crate::state::{ObjectRef, Zone, ZoneKey};
use vellum_kernel::{Number as _, UnsignedNumber as _};

/// Choose among the objects allowed by [CR 609.7a]: "a permanent; a spell on the stack
/// (including a permanent spell); any object referred to by an object on the stack, by a
/// replacement or prevention effect that's waiting to apply, or by a delayed triggered ability
/// that's waiting to trigger (even if that object is no longer in the zone it used to be in);
/// or a face-up object in the command zone."
///
/// [CR 609.7a]: https://yawgatog.com/resources/magic-rules/#R6097a
pub(crate) fn choose_source<L: Layout>(
    run: &mut Run<'_, '_, L>,
    filter: &Filter,
) -> Result<Option<ObjectRef<L>>, Stop> {
    // "That source", which an instruction before had them choose.
    if let Filter::OneOf(Objects::Those) = filter {
        return Ok(run.damage_source());
    }
    let (game, resolution) = run.resolving();
    let you = resolution.controller();
    let words = resolution.words(game);
    let s = game.state();
    let (mut current, departed) = s.damage_source_references(Some(&resolution.entry));
    current |= s.battlefield().iter().copied().collect::<Bitboard<_>>();
    current |= s.zone(ZoneKey::Stack);
    current |=
        (s.command_zone() | s.emblem_slots()).filter(|slot| !s.object(slot).face().is_face_down());
    let current = if colorless::some_may_be(game.table()) {
        // "A red source of your choice" is none that something makes a colorless source.
        let is_one =
            |slot| accepts_source(s, game.table(), *filter, s.object_ref(slot), you, &words);
        current.filter(is_one)
    } else {
        filter.select(s, game.table(), current, you, &words)
    };
    let prompt = Prompt::damage_source(*filter, &words);
    if departed.is_empty() {
        if current.is_empty() {
            return Ok(None);
        }
        let slot = choices::pick(game, resolution, you, current, prompt)?;
        return Ok(Some(game.state().object_ref(slot)));
    }

    // A public card can stand for its old self if its new object isn't offered. A returned
    // permanent and the object that left must be separate answers (see CR 400.7). Never
    // point to a hidden card or the empty slot of a token that ceased to exist.
    let mut slots = crate::engine::collapse(s, current);
    let mut represented = Bitboard::EMPTY;
    let mut extra: L::Queue<Opt<L>, OPTIONS> = Default::default();
    for (index, &object) in departed.iter().enumerate() {
        if !accepts_source(s, game.table(), *filter, object, you, &words) {
            continue;
        }
        let slot = object.slot;
        let card = s.object(slot);
        if !current.contains(slot)
            && !departed[..index].iter().any(|other| other.slot == slot)
            && matches!(card.zone(), Zone::Graveyard | Zone::Exile)
            && !card.face().is_face_down()
        {
            slots.insert(slot);
            represented.insert(slot);
        } else {
            let number = L::Count::try_from_usize(index + 1).ok_or_else(Full::here)?;
            extra.push(Opt::Number(number))?;
        }
    }
    let slot = if extra.is_empty() {
        if slots.is_empty() {
            return Ok(None);
        }
        choices::pick_prepared(game, resolution, you, slots, prompt, Bitboard::EMPTY)?
    } else {
        let mut options: L::Queue<Opt<L>, OPTIONS> = Default::default();
        Candidates::<L>::extend_options(&mut options, slots, |list, slot| {
            list.push(Opt::Object(slot))
        })?;
        let options = options.iter().chain(extra.iter()).copied();
        let chosen = choices::option(
            game,
            resolution,
            you,
            DecisionKind::ChooseObject,
            options,
            prompt,
            Bitboard::EMPTY,
        )?;
        if let Opt::Number(n) = chosen {
            return Ok(Some(departed[n.to_usize() - 1]));
        }
        let Opt::Object(slot) = chosen else {
            unreachable!("only sources were offered");
        };
        crate::zones::tokens::stack::split_one(game.state, game.sink, slot)?
    };
    if represented.contains(slot) {
        return Ok(departed.into_iter().find(|o| o.slot == slot));
    }
    Ok(Some(game.state().object_ref(slot)))
}
