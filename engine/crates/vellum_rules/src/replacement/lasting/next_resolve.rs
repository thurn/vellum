//! "The next time you cast an instant or sorcery spell from your hand this turn, put that card into
//! your hand instead of into your graveyard as it resolves."
//!
//! Until that cast it is a lasting replacement of the player who may cast the spell, which no move
//! reads ([`vellum_card::Ability::lasting_replacement_at`] has none for it). As the spell becomes
//! cast, every one that waited for it ends, and the spell is marked
//! ([`MoveReplacement::HandAsResolves`]) whatever becomes of the source. The mark is read only as
//! the spell resolves (`casting::to_hand`), so one that is countered goes where it would.
//!
//! Implements: none. Starts a replacement effect (see CR 614.1a) and gives it to its spell.

use vellum_card::{Filter, KeywordEffect, Players, Words};
use vellum_kernel::reference::Spell;

use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::replacement::damage::ability_of;
use crate::state::{
    Continuous, Duration, LastingReplacement, LastingReplacementAt, MoveReplacement, State, Zone,
};
use crate::table::GameTable;

/// [`KeywordEffect::NextResolveToHand`]: starts `effect` for each player `players` names, until end
/// of turn. "You" in its filter is that player.
#[cold]
#[inline(never)]
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    effect: &KeywordEffect,
    players: Players,
) -> Result<Outcome<L>, Full> {
    let named = run.scene().players(players);
    let entry = &run.resolution().entry;
    let (card, face, ability) = (entry.card(), entry.face(), entry.ability());
    let part = ability_of(run.game().table, card, face, ability)
        .and_then(|ability| ability.next_resolve_part(effect))
        .expect("the instruction is in the ability it came from");
    let (game, resolution) = run.resolving();
    let replacement = LastingReplacement {
        face,
        ability,
        part,
        colors: resolution.words(game).color_changes(),
    };
    for player in named.in_seat_order() {
        let waits = Continuous::Replacing(player, replacement);
        (game.state).start_effect(card, waits, Duration::EndOfTurn)?;
    }
    Ok(run.outcome())
}

/// Ends each effect that waits for the cast of `spell`, which `player` has just cast from the zone
/// `from`, and marks the spell to be put into a hand as it resolves. Several that wait for one
/// spell all end with it, since each is about the next time (see [CR 614.1a]): "Effects that use the
/// word “instead” are replacement effects."
///
/// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
pub(crate) fn cast<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    spell: Spell<L>,
    from: Zone,
) -> Result<(), Full> {
    if !s.has_lasting_replacements() {
        return Ok(());
    }
    let waits = |s: &State<L>| {
        (s.lasting_replacements())
            .find(|at| {
                at.player == player
                    && waited_for(t, at).is_some_and(|(spells, zone)| {
                        let words = Words::of_color_changes(at.effect.colors);
                        // "From your hand" is the player's own.
                        zone == from
                            && (zone != Zone::Hand
                                || !crate::casting::from_elsewhere(s, player, spell.slot(), from))
                            && spells.matches(s, t, spell.slot(), player, &words)
                    })
            })
            .map(|at| (at.source, at.timestamp))
    };
    let mut first = None;
    while let Some((source, timestamp)) = waits(s) {
        s.use_up_lasting_replacement(source, timestamp);
        first = first.or(Some(source));
    }
    let Some(source) = first else {
        return Ok(());
    };
    let mark = Continuous::Move(spell.into(), MoveReplacement::HandAsResolves);
    s.start_effect(source, mark, Duration::Indefinite)
}

/// The spells `at` waits for and the zone they are cast from, if it waits for a cast.
fn waited_for<L: Layout>(
    t: &GameTable,
    at: &LastingReplacementAt<L>,
) -> Option<(&'static Filter, Zone)> {
    ability_of(t, at.source, at.effect.face, at.effect.ability)?.next_resolve_at(at.effect.part)
}
