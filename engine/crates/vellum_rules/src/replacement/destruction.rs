//! A destruction proposed before it happens, and the replacement effects that modify it:
//! regeneration ([CR 614.8]): "Regeneration is a destruction-replacement effect. The word
//! “instead” doesn't appear on the card but is implicit in the definition of regeneration."
//! And the replacement effect of shield counters (see [CR 122.1c]): "If this permanent would be
//! destroyed as the result of an effect, instead remove a shield counter from it".
//!
//! Implements: CR 614.8
//!
//! [CR 614.8]: https://yawgatog.com/resources/magic-rules/#R6148
//! [CR 122.1c]: https://yawgatog.com/resources/magic-rules/#R1221c

use crate::bitboard::Bitboard;
use crate::continuous::rule_change::makers;
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::filter::{Evaluate, source_as_x};
use crate::fixed::Full;
use crate::game::Game;
use crate::layout::{Layout, Queue};
use crate::replacement::event::{self, Sink};
use crate::replacement::umbra_armor::{self, Cause};
use crate::state::{CounterKind, RuleKind, State};
use crate::table::{Capability, GameTable};
use vellum_card::prompt::Purpose;
use vellum_card::{Governed, Objects, Prompt, Regeneration, Types};
use vellum_kernel::Number as _;
use vellum_kernel::effects::RegenerationRider;
use vellum_kernel::reference::{Permanent, Permanents};

/// Of `permanents`, which a destruction would put into their owners' graveyards, those still
/// destroyed after its replacement effects: a regeneration shield saves each permanent it is
/// on ([`regenerate_any`]), unless `regeneration` forbids it (see [CR 701.19c]): effects that say a
/// permanent can't be regenerated "cause regeneration shields to not be applied." With
/// `by_effect`, the destruction is the result of an effect rather than a state-based action,
/// and a shield counter saves each permanent it is on ([`with_shield_counters`]). With no
/// shield on any permanent and no card in the game that uses shield counters or has such an
/// Aura, three ANDs. With umbra armor, another effect of an Aura that replaces a destruction, or
/// a permanent that regenerates itself in the game, [`umbra_armor`] applies all of these, and the Auras that umbra armor
/// destroys are among the permanents returned.
///
/// [CR 701.19c]: https://yawgatog.com/resources/magic-rules/#R70119c
#[inline]
pub(crate) fn destruction<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanents: Permanents<L>,
    regeneration: Regeneration,
    by_effect: bool,
) -> Result<Bitboard<L::Slot>, Full> {
    if t.can(Capability::ReplacesDestruction) {
        let cause = Cause {
            regeneration,
            by_effect,
        };
        return umbra_armor::destroyed(s, t, sink, permanents, cause, &[]);
    }
    if by_effect && t.can(Capability::CounterReplacements) {
        return with_shield_counters(s, t, sink, permanents, regeneration);
    }
    if regeneration == Regeneration::Forbidden || !s.has_regeneration_shields() {
        return Ok(permanents.slots());
    }
    Ok(permanents.slots() & !regenerate_any(s, t, sink, permanents, regeneration)?)
}

/// [`destruction`] by an effect in a game with a card that uses shield counters: each of
/// `permanents` with a shield counter on it loses one counter instead of being destroyed
/// (see [CR 122.1c]), "If this permanent would be destroyed as the result of an effect, instead
/// remove a shield counter from it". That works whether or not the permanent can be
/// regenerated, and removes one counter however many it has. A permanent with both a shield
/// counter and a regeneration shield that may apply has two replacement effects of its
/// destruction, and its controller chooses which applies ([CR 616.1]): "the affected object's
/// controller (or its owner if it has no controller) or the affected player chooses one to
/// apply". The one applied saves it, so the other is left. Out of line: only such a game
/// comes here.
///
/// [CR 122.1c]: https://yawgatog.com/resources/magic-rules/#R1221c
/// [CR 616.1]: https://yawgatog.com/resources/magic-rules/#R6161
#[cold]
#[inline(never)]
fn with_shield_counters<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanents: Permanents<L>,
    regeneration: Regeneration,
) -> Result<Bitboard<L::Slot>, Full> {
    let countered =
        (permanents.slots()).filter(|slot| !s.counters_of(slot, CounterKind::Shield).is_zero());
    let regenerates = regeneration != Regeneration::Forbidden && s.has_regeneration_shields();
    let shielded = if regenerates {
        (permanents.slots())
            .filter(|slot| (s.permanent_at(slot)).is_some_and(|p| applies(s, t, p, regeneration)))
    } else {
        Bitboard::EMPTY
    };
    let saved = countered | shielded;
    // In battlefield order, never slot order: the events are seen in this order.
    let mut left = s.permanents_in(saved);
    while let Some(permanent) = s.next_permanent(&mut left) {
        let slot = permanent.slot();
        let counter = countered.contains(slot)
            && (!shielded.contains(slot) || removes_counter(s, sink, slot)?);
        if counter {
            remove_shield_counter(s, t, sink, permanent)?;
        } else {
            regenerate(s, t, sink, permanent, None)?;
        }
    }
    Ok(permanents.slots() & !saved)
}

/// Removes a shield counter from `permanent` in place of destroying it (see CR 122.1c).
pub(super) fn remove_shield_counter<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
) -> Result<(), Full> {
    let mut game = Game::new(s, t, sink);
    let one = <L::Count as vellum_kernel::Number>::ONE;
    let object = permanent.into();
    crate::zones::counters::remove_from_object(&mut game, object, CounterKind::Shield, one, None)?;
    Ok(())
}

/// Whether the controller of the permanent in `slot`, which has both a shield counter and a
/// regeneration shield, applies the shield counter's replacement effect to its destruction
/// ([`Purpose::Replace`]): choosing the permanent applies the counter's, and declining applies
/// a regeneration shield.
pub(super) fn removes_counter<L: Layout>(
    s: &State<L>,
    sink: &mut Sink<L>,
    slot: L::Slot,
) -> Result<bool, Full> {
    let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
    options.push_bounded(Opt::Object(slot));
    options.push_bounded(Opt::Done);
    let d = Decision::options(
        s.controller(slot),
        DecisionKind::ChooseObject,
        options,
        Prompt::new(Purpose::Replace),
    );
    let c = super::answer(s, sink, &d)?;
    Ok(d.candidates.option(c) == Some(Opt::Object(slot)))
}

/// Whether a regeneration shield on `permanent` would replace its destruction, which lets those it
/// destroys regenerate as `regeneration` says: one is on it, and no effect says it can't be
/// regenerated (see [CR 701.19c]), "such effects cause regeneration
/// shields to not be applied". The unused shield stays until the turn ends.
///
/// [CR 701.19c]: https://yawgatog.com/resources/magic-rules/#R70119c
fn applies<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    permanent: Permanent<L>,
    regeneration: Regeneration,
) -> bool {
    s.is_shielded(permanent) && can_be_regenerated(s, t, permanent, regeneration)
}

/// Whether neither the destruction, as `regeneration` says, nor any other effect says that
/// `permanent` can't be regenerated. "Creatures destroyed this way" are those that are creatures
/// as they would be destroyed.
pub(super) fn can_be_regenerated<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    permanent: Permanent<L>,
    regeneration: Regeneration,
) -> bool {
    let allowed = match regeneration {
        Regeneration::Allowed => true,
        Regeneration::Forbidden => false,
        Regeneration::ForbiddenToCreatures => {
            !(s.derived(permanent.slot()).types).contains(Types::CREATURE)
        }
    };
    if !allowed {
        return false;
    }
    let bans = t.rules_of(RuleKind::CantBeRegenerated);
    bans.is_empty()
        || s.effect_rules_on(permanent.into()).common(bans).is_empty()
            && !regeneration_banned_by_a_permanent(s, t, permanent.slot())
}

/// Whether a static ability of some permanent says that the one in `slot` can't be regenerated, as
/// "Creatures dealt damage by this creature this turn can't be regenerated this turn." does. The
/// permanent that says it is the filter's X, by which a damaged one is recognized.
#[cold]
#[inline(never)]
fn regeneration_banned_by_a_permanent<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> bool {
    makers(s, t, RuleKind::CantBeRegenerated).any(|(maker, id, you)| {
        matches!(t.rule(id).what, Governed::Regenerate(Objects::All { filter, .. })
            if filter.matches_x(s, t, slot, you, &s.words_of(maker), source_as_x(maker)))
    })
}

/// Of `permanents`, which a destruction that may be replaced would destroy, regenerates
/// each that has a regeneration shield, in the order they entered the battlefield, and
/// returns those regenerated: the destruction leaves them where they are. With no shield on
/// any permanent, one AND for each.
fn regenerate_any<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanents: Permanents<L>,
    regeneration: Regeneration,
) -> Result<Bitboard<L::Slot>, Full> {
    let shielded = (permanents.slots())
        .filter(|slot| (s.permanent_at(slot)).is_some_and(|p| applies(s, t, p, regeneration)));
    // In battlefield order, never slot order: the taps' events are seen in this order.
    let mut left = s.permanents_in(shielded);
    event::as_one_event(s, t, sink, |s, sink| {
        while let Some(permanent) = s.next_permanent(&mut left) {
            regenerate(s, t, sink, permanent, None)?;
        }
        Ok(shielded)
    })
}

/// Uses up a shield on `permanent` in place of destroying it (see [CR 701.19a]): "The next time
/// [permanent] would be destroyed this turn, instead remove all damage marked on it and its
/// controller taps it. If it's an attacking or blocking creature, remove it from combat."
/// The tap is the one event: removing damage and leaving combat have none. The shield is the
/// earliest that does `then` as it is used, which the caller has happen
/// ([`super::regeneration_shields`]). Only a game with [`Capability::ReplacesDestruction`] has one
/// that does something.
///
/// [CR 701.19a]: https://yawgatog.com/resources/magic-rules/#R70119a
pub(super) fn regenerate<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
    then: Option<RegenerationRider<L>>,
) -> Result<(), Full> {
    let used = s.use_regeneration_shield(permanent, then);
    debug_assert!(used, "a permanent regenerated with no shield");
    regenerate_unshielded(s, t, sink, permanent)
}

/// Regenerates `permanent` in place of destroying it, as an ability of its own says, with no
/// shield used up (see [CR 701.19b]): "If the effect of a static ability regenerates a permanent,
/// it replaces destruction with an alternate effect each time that permanent would be destroyed."
///
/// [CR 701.19b]: https://yawgatog.com/resources/magic-rules/#R70119b
pub(super) fn regenerate_unshielded<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
) -> Result<(), Full> {
    s.remove_damage(permanent);
    let o = s.object(permanent.slot());
    if o.is_attacking() || o.is_blocking() {
        s.remove_from_combat(permanent);
    }
    if t.can(Capability::CountsRegenerations) {
        s.note_regenerated(permanent.into())?;
    }
    event::tap_together(s, t, sink, permanent)
}
