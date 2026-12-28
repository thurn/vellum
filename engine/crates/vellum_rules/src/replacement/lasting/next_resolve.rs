//! "The next time you cast an instant or sorcery spell from your hand this turn, put that card into
//! your hand instead of into your graveyard as it resolves." And "The next instant or sorcery spell
//! you cast this turn can't be countered."
//!
//! Until that cast it is a lasting replacement of the player who may cast the spell, which no move
//! reads ([`vellum_card::Ability::lasting_replacement_at`] has none for it). As the spell becomes
//! cast, every one that waited for it ends, and the spell is marked
//! ([`MoveReplacement::HandAsResolves`]) whatever becomes of the source. The mark is read only as
//! the spell resolves (`casting::to_hand`), so one that is countered goes where it would. A spell
//! that can't be countered is under [`CANT_BE_COUNTERED`] instead, as the next spell of any kind is
//! (`interpret::keyword::next_spell`).
//!
//! Implements: none. Starts a replacement effect (see CR 614.1a) and gives it to its spell.

use vellum_card::effect::WaitsForCast;
use vellum_card::{CANT_BE_COUNTERED, KeywordEffect, Players};
use vellum_kernel::reference::Spell;

use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::replacement::damage::ability_of;
use crate::state::{
    Continuous, Duration, LastingReplacement, LastingReplacementAt, MoveReplacement, State,
    Subject, Zone,
};
use crate::table::GameTable;

/// [`KeywordEffect::NextResolveToHand`] and [`KeywordEffect::NextSpellOfKindCantBeCountered`]: starts `effect` for each player `players` names, until end
/// of turn. "You" in its filter is that player.
#[cold]
#[inline(never)]
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    effect: &KeywordEffect,
    players: Players,
) -> Result<Outcome<L>, Full> {
    let named = run.scene().players(players);
    let (card, face, ability) = run.resolution().text();
    let part = ability_of(run.game().table, card, face, ability)
        .and_then(|ability| ability.next_resolve_part(effect))
        .expect("the instruction is in the ability it came from");
    let (game, resolution) = run.resolving();
    let replacement = LastingReplacement {
        face,
        ability,
        part,
        words: resolution.kept_words(game)?,
    };
    for player in named.in_seat_order() {
        let waits = Continuous::Replacing(player, replacement);
        (game.state).start_effect(card, waits, Duration::EndOfTurn)?;
    }
    Ok(run.outcome())
}

/// Ends each effect that waits for the cast of `spell`, which `player` has just cast from the zone
/// `from`, and marks the spell to be put into a hand as it resolves, or starts "can't be countered"
/// on it. Several that wait for one spell all end with it, since each is about the next time (see
/// [CR 614.1a]): "Effects that use the word “instead” are replacement effects."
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
            .filter(|at| at.player == player)
            .find_map(|at| {
                let waits = waited_for(t, &at)?;
                let words = s.words_by(None, at.effect.words);
                // "From your hand" is the player's own.
                let from_there = waits.from.is_none_or(|zone| {
                    zone == from
                        && (zone != Zone::Hand
                            || !crate::casting::from_elsewhere(s, player, spell.slot(), from))
                });
                (from_there && waits.spells.matches(s, t, spell.slot(), player, &words))
                    .then_some((at.source, at.timestamp, waits.cant_be_countered))
            })
    };
    let (mut to_hand, mut protected) = (None, None);
    while let Some((source, timestamp, cant_be_countered)) = waits(s) {
        s.use_up_lasting_replacement(source, timestamp);
        let first = if cant_be_countered {
            &mut protected
        } else {
            &mut to_hand
        };
        first.get_or_insert(source);
    }
    if let Some(source) = to_hand {
        let mark = Continuous::Move(spell.into(), MoveReplacement::HandAsResolves);
        s.start_effect(source, mark, Duration::Indefinite)?;
    }
    if let Some(source) = protected {
        let rule = (t.rule_id(&CANT_BE_COUNTERED)).expect(
            "the card table numbers the rule change of every ability that protects a spell",
        );
        let mark = Continuous::Rule(Subject::Object(spell.into()), rule);
        s.start_effect(source, mark, Duration::Indefinite)?;
    }
    Ok(())
}

/// What `at` waits for, if it waits for a cast.
fn waited_for<L: Layout>(t: &GameTable, at: &LastingReplacementAt<L>) -> Option<WaitsForCast> {
    ability_of(t, at.source, at.effect.face, at.effect.ability)?.next_resolve_at(at.effect.part)
}
