//! The casts and activations that a decision offers: each face, cost and way to cast a card that the
//! parent module doesn't refuse.
//!
//! Implements: none. Lists what the rules of the parent module allow.

use crate::bitboard::Bitboard;
use crate::card::FaceIx;
use crate::decision::{Candidates, OPTIONS, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{State, Zone};
use crate::table::{Capability, GameTable};

use super::super::costs::{From, Only, foretold_sets, only_sets, option_sets};
use super::super::graveyard::collapsed;
use super::activation::activation_options;
use super::free::{discard_options, free_options};
use super::ways::{self, Ways, cast_sources};
use super::{
    Situation, cast_condition, copies, given_conspire, granted, library_top, preparation, refused,
    refused_on_face, special, window,
};

/// Appends the spells `player` can cast now, by card, face and casting options.
#[allow(
    clippy::too_many_lines,
    reason = "one step for each way to cast a card, all behind the same checks"
)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads each face the card may be cast as"
)]
pub(in crate::casting) fn cast_options<L: Layout, const TARGETS: bool, const SEARCH: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    cards: Bitboard<L::Slot>,
    from: From,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    let player = now.player;
    let cards = if t.can(Capability::LendsLibraryTop) {
        library_top::options_unlent::<L, TARGETS, SEARCH>(s, t, now, cards, from, out)?
    } else {
        cards
    };
    // Cards no face of which may be cast now are left out before collapsing, which saves
    // comparing them: whether one may depends only on its card, which interchangeable cards
    // share, so the cards kept are the same.
    let special = !SEARCH && t.can_either(Capability::Morph, Capability::Split);
    let free_rule = t.can(Capability::AlternativeCostRule);
    let timely =
        cast_condition::timely_cards::<L, TARGETS, SEARCH>(s, t, now, cards, from, special);
    // Sneak lifts its spell's timing in its caster's declare blockers step (see CR 702.190a).
    let sneak = !SEARCH && from == From::Priority && window::open(s, t, player);
    let late = window::cards(sneak, s, t, player, cards & !timely, from);
    // So does a rule that gives them a cost with flash.
    let given = !SEARCH && from == From::Priority && t.can(Capability::KeyedCostRule);
    let late = if given {
        late | granted::at_instant_speed(s, t, player, cards & !timely)
    } else {
        late
    };
    let cards = if !SEARCH && free_rule && from == From::Priority {
        timely | ways::free_at_instant_speed(s, t, player, cards & !timely)
    } else {
        timely
    };
    let cards = cards | late;
    if cards.is_empty() {
        return Ok(());
    }
    // Each card cast during a search leaves its own place in the library.
    let cards = if SEARCH {
        cards
    } else {
        collapsed(s, t, player, cards)
    };
    let shared_ways = Ways::shared(s, t, from);
    Candidates::<L>::extend_options(out, cards, |out, slot| {
        let Some(def) = copies::castable_def(s, t, slot, from) else {
            return Ok(());
        };
        let ways = shared_ways.unwrap_or_else(|| Ways::of(s, t, player, slot, from));
        // The ordinary filter checked timing for single-face cards without special casts.
        // A card admitted only by free flash still needs a timing check for a plain cast.
        let timing_checked = !special
            && def.faces.len() == 1
            && (!(free_rule || sneak || given) || timely.contains(slot));
        let from = ways.from(from);
        let in_own_hand =
            || s.object(slot).zone() == Zone::Hand && s.object(slot).owner() == Some(player);
        for f in def.face_ixs() {
            let face = def.face(f);
            if !face.playable() || SEARCH && !face.permits_cast_while_searching() {
                // A back face that its front's disturb lets be cast from a graveyard.
                if !SEARCH && ways.printed_graveyard && face.casts_disturbed() {
                    graveyard_options(s, t, now, slot, f, ways::disturbed(ways), out)?;
                }
                continue;
            }
            let ways = ways.on_face(s, t, player, slot, f);
            let from = ways.from(from);
            if ways.plain {
                for costs in
                    option_sets::<false>(face, ways.alternative, in_own_hand, |condition| {
                        crate::interpret::holds_for(s, t, slot, player, condition)
                    })
                {
                    if ways.permitted(s, t, player, slot, face, costs)
                        && refused_on_face(
                            s,
                            t,
                            now,
                            slot,
                            f,
                            face,
                            costs,
                            from,
                            ways.increase,
                            timing_checked,
                            &mut false,
                        )
                        .is_none()
                    {
                        given_conspire::push(s, t, now, slot, f, costs, from, ways.increase, out)?;
                    }
                }
            } else if ways.foretold() {
                foretold_options(s, t, now, slot, f, ways, from, out)?;
            }
            if sneak {
                window::options(s, t, now, slot, f, face, ways, &in_own_hand, out)?;
            }
            granted::options(s, t, now, slot, f, face, ways, from, &in_own_hand, out)?;
            if free_rule || ways.has_extra() {
                if free_rule && ways.may_be_free() {
                    free_options(s, t, now, slot, f, ways, from, &in_own_hand, out)?;
                }
                if ways.casts_from_graveyard() {
                    graveyard_options(s, t, now, slot, f, ways, out)?;
                }
                match ways.only {
                    None => {}
                    Some(
                        only @ (Only::Option(_)
                        | Only::GivenMadness
                        | Only::GivenMiracle(_)
                        | Only::GivenSuspend(_)),
                    ) => {
                        only_options(s, t, now, slot, f, from, only, out)?;
                    }
                    Some(Only::Discard) => discard_options(s, t, now, slot, f, from, out)?,
                }
            }
        }
        if special {
            special::options(s, t, now, slot, def, ways, from, out)?;
        }
        Ok(())
    })
}

/// Appends the casts of `face` with any printed or granted escape cost or printed flashback
/// cost and the allowed additional costs. Out of line: only a card that has one comes here.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
fn graveyard_options<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    face: FaceIx,
    ways: Ways,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    let def_face = s.copiable(slot).turned(t, face).face(t);
    let meets_condition = |condition: &crate::card::Condition| {
        crate::interpret::holds_for(s, t, slot, now.player, condition)
    };
    for costs in ways.graveyard_sets(def_face, t.keyed_grants(), &meets_condition) {
        if refused(s, t, now, slot, face, costs, From::Priority, 0).is_none() {
            given_conspire::push(s, t, now, slot, face, costs, From::Priority, 0, out)?;
        }
    }
    Ok(())
}

/// Appends the casts of `face` for its alternative cost `only`, with any of the face's
/// additional costs, that miracle's or madness's triggered ability offers ([`only_sets`]).
/// Out of line: only that ability's resolution comes here.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    clippy::too_many_arguments,
    reason = "reads the face being cast (see CR 709.3b)"
)]
fn only_options<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    face: FaceIx,
    from: From,
    only: Only,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    let def_face = s.copiable(slot).turned(t, face).face(t);
    for costs in only_sets(t, def_face, only) {
        if refused(s, t, now, slot, face, costs, from, 0).is_none() {
            given_conspire::push(s, t, now, slot, face, costs, from, 0, out)?;
        }
    }
    Ok(())
}

/// Appends the casts of a foretold card's `face` for its foretell cost, with any of its
/// additional costs ([`foretold_sets`]). Out of line: only a foretold card comes here.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
fn foretold_options<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    face: FaceIx,
    ways: Ways,
    from: From,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    let player = now.player;
    let Some(status) = super::super::start::foretold(s, t, player, slot, face) else {
        return Ok(());
    };
    let def_face = s.copiable(slot).turned(t, face).face(t);
    let sets = foretold_sets(t, status, def_face, |condition| {
        crate::interpret::holds_for(s, t, slot, player, condition)
    });
    for costs in sets {
        if refused(s, t, now, slot, face, costs, from, ways.increase).is_none() {
            given_conspire::push(s, t, now, slot, face, costs, from, ways.increase, out)?;
        }
    }
    Ok(())
}

/// Appends the spells and abilities a player may cast or activate, none while a spell with
/// split second is on the stack (`activation_options` takes back the casts, see [`super::split_second`]).
pub(crate) fn priority_options<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    let now = Situation::of(player);
    cast_options::<L, true, false>(s, t, &now, cast_sources(s, t, player), From::Priority, out)?;
    activation_options(s, t, &now, out)?;
    if t.can(Capability::Preparation) {
        preparation::casts(s, t, &now, out)?;
    }
    now.complete()?;
    Ok(())
}

/// Spells and abilities whose costs `player` could pay at instant speed on another
/// player's turn. A response's target may only appear after the other player acts.
///
/// Under see [CR 117.1a], "A player may cast an instant spell any time they have priority."
/// Under [CR 118.3], "A player can't pay a cost without having the necessary resources
/// to pay it fully."
///
/// [CR 117.1a]: https://yawgatog.com/resources/magic-rules/#R1171a
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
pub fn payable_responses<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
    debug_assert_ne!(s.turn().active(), player);
    // A spell or ability with no legal target yet still counts.
    let now = Situation::<L, false>::of(player);
    let mut out = Default::default();
    cast_options::<L, false, false>(
        s,
        t,
        &now,
        cast_sources(s, t, player),
        From::Priority,
        &mut out,
    )?;
    activation_options(s, t, &now, &mut out)?;
    if t.can(Capability::Preparation) {
        preparation::casts(s, t, &now, &mut out)?;
    }
    now.complete()?;
    Ok(out)
}
