//! Replacements of a zone change, of counters being put or of token creation that a resolved spell or ability
//! started, for as long as it said: "if a card would be put into your graveyard from anywhere
//! this turn, exile it instead."
//!
//! Implements: none. Starts them, and finds those that its parent module applies to a move.
//! [`super::counters`] applies those of counters, and [`super::tokens`] those of tokens.

use vellum_card::{Duration, Replaced, Replacement, Rewrite, Words};

use super::damage::ability_of;
use crate::bitboard::Bitboard;
use crate::continuous;
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::state::{Continuous, LastingReplacement, LastingReplacementAt, State, Zone};
use crate::table::GameTable;

/// [`Effect::ReplaceUntil`](vellum_card::Effect::ReplaceUntil): starts the replacement for the
/// player who controls the spell or ability, who stays "you" in it whatever then becomes of its
/// source.
#[cold]
#[inline(never)]
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    replacement: &'static Replacement,
    duration: Duration,
) -> Result<Outcome<L>, Full> {
    let entry = &run.resolution().entry;
    let (controller, card) = (entry.controller(), entry.card());
    let (face, ability) = (entry.face(), entry.ability());
    let duration = continuous::lasting(duration, controller);
    let part = ability_of(run.game().table, card, face, ability)
        .and_then(|ability| ability.lasting_replacement_part(replacement))
        .expect("the instruction is in the ability it came from");
    let (game, resolution) = run.resolving();
    let effect = LastingReplacement {
        face,
        ability,
        part,
        colors: resolution.words(game).color_changes(),
    };
    continuous::start(
        game,
        resolution,
        Continuous::Replacing(controller, effect),
        duration,
    )?;
    Outcome::of(Bitboard::EMPTY, 1)
}

/// The replacement that `at` started, as its card's instruction says it.
pub(super) fn replacement_of<L: Layout>(
    t: &GameTable,
    at: &LastingReplacementAt<L>,
) -> Option<&'static Replacement> {
    ability_of(t, at.source, at.effect.face, at.effect.ability)?
        .lasting_replacement_at(at.effect.part)
}

/// Where a lasting replacement in force puts the object in `slot`, which would be put into `to`,
/// if one applies. Every one the definition check accepts exiles instead of a graveyard, so
/// where several apply they are one result and nothing is asked. With none in force, one AND.
#[inline]
pub(super) fn destination<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    to: Zone,
) -> Option<Zone> {
    if s.has_lasting_replacements() {
        found(s, t, slot, to)
    } else {
        None
    }
}

/// [`destination`] in a game where such a replacement is in force.
#[cold]
#[inline(never)]
fn found<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot, to: Zone) -> Option<Zone> {
    s.lasting_replacements().find_map(|at| {
        let replacement = replacement_of(t, &at)?;
        let (Replaced::PutInto(objects, zone), Rewrite::ToZone(instead)) =
            (replacement.replaces, replacement.rewrite)
        else {
            return None;
        };
        let words = Words::of_color_changes(at.effect.colors);
        (zone == to && objects.matches(s, t, slot, at.player, &words)).then_some(instead)
    })
}
