//! The number a target's filter reads as X: the announced X, or what stands in for it.
//!
//! Implements: none. The parent chooses targets by the filters that read it.

use vellum_card::{Filter, Objects};

use crate::card::TargetSpec;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{ObjectRef, State};
use crate::table::{Capability, GameTable};

use super::{Itself, amounts};
use crate::casting::steps::defender_of;

/// The number a target filter compares mana values with: X, or for a filter that compares
/// with its source's power ([`vellum_card::StatValue::SourcePower`]), that power, read as the
/// filter is, or for a filter that asks what a spell targets or what saddled its source, that
/// source. None where no object can pass, as below a negative power.
#[inline]
pub(super) fn compared_with<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    spec: &TargetSpec,
    you: Seat,
    x: u64,
    source: Option<ObjectRef<L>>,
    itself: &Itself<L>,
) -> Option<u64> {
    // "Defending player's graveyard" reads the player the attack trigger recorded as it went
    // on the stack (see CR 508.5), and stays the one the creature was attacking. "Battle that
    // player protects" reads the player any trigger carries.
    if let Some(player) = itself.carried
        && spec.filter.reads_carried_player()
    {
        return Some(u64::from(player.get()) + 1);
    }
    // An ability being offered for activation is not on the stack to keep the player, so read
    // whom its source attacks now (see CR 508.5).
    if t.can(Capability::ReadsDefendingPlayer) && spec.filter.reads_defending_player() {
        let player = source
            .filter(|&r| s.is_current(r))
            .and_then(|r| defender_of(s, r.slot));
        return Some(player.map_or(0, |player| u64::from(player.get()) + 1));
    }
    if t.can(Capability::ReadsTargetingAbilities)
        && crate::filter::reads_targeting_abilities(&spec.filter)
    {
        // "Another creature": other than the ability's source, even one that has left
        // ([`vellum_card::Filter::TargetedByAbilityOf`]).
        Some(source.map_or(0, |r| u64::from(crate::filter::object_as_x(r))))
    } else if t.can(Capability::ReadsDepartedTriggeringSpell) && names_triggering(&spec.filter) {
        // "With the same name as that spell" reads the spell the ability triggered on, on the
        // stack or as it last was (see CR 608.2h).
        Some((itself.triggered_on).map_or(0, |r| u64::from(crate::filter::object_as_x(r))))
    } else if t.can(Capability::ComparesSourcePower) && spec.filter.reads_source_power() {
        source_power(s, t, source).map(u64::from)
    } else if t.can(Capability::BoundsTargets)
        && let Some(amount) = spec.filter.reads_amount()
    {
        amounts::compared(s, t, amount, you, x, source, itself.triggered_on)
    } else if t.can(Capability::ManaValueAmount) && spec.filter.reads_spell_targets() {
        // A spell target "that targets this creature" reads the ability's source as its X
        // ([`vellum_card::Filter::Targets`]).
        Some(source.map_or(0, |r| u64::from(crate::filter::source_as_x(r.slot))))
    } else if t.can(Capability::ManaValueAmount) && spec.filter.reads_other_auras() {
        // "With another Aura attached to it": other than the ability's source
        // ([`vellum_card::Filter::EnchantedByAnother`]).
        Some(source.map_or(0, |r| u64::from(crate::filter::object_as_x(r))))
    } else if t.can(Capability::ManaValueAmount)
        && t.can(Capability::SameName)
        && spec.filter.reads_names_from_source()
    {
        // "Target creature with the same name as this creature" reads the ability's source, on the
        // battlefield or as it last was (see CR 608.2h).
        Some(source.map_or(0, |r| u64::from(crate::filter::object_as_x(r))))
    } else if t.can(Capability::ManaValueAmount)
        && t.can(Capability::ReadsMountedBy)
        && spec.filter.reads_mounted_by()
    {
        // "Target creature that saddled it this turn": "it" is the ability's source, even one
        // that has left ([`vellum_card::Filter::CrewedOrSaddledThisThisTurn`]). A game with such
        // a filter has both capabilities, so most games pay no test for it.
        Some(source.map_or(0, |r| u64::from(crate::filter::object_as_x(r))))
    } else if t.can(Capability::ManaValueAmount)
        && t.can(Capability::ReadsPhasedOutWith)
        && spec.filter.reads_phased_out_with()
    {
        // "Target creature that hasn't been phased out with this": "this" is the ability's source,
        // even one that has left ([`vellum_card::Filter::PhasedOutWithThis`]).
        Some(source.map_or(0, |r| u64::from(crate::filter::object_as_x(r))))
    } else if t.can(Capability::ManaValueAmount)
        && t.can(Capability::ReadsBlocks)
        && spec.filter.reads_block()
    {
        // "Target creature blocking it": "it" is the ability's source, even one that has left
        // ([`vellum_card::Filter::InCombatWith`]; see CR 608.2b). "Blocking equipped creature"
        // names what the source is attached to instead.
        let other = if spec.filter.reads_block_of_another() {
            source.and_then(|source| host(s, source))
        } else {
            source
        };
        Some(other.map_or(0, |r| u64::from(crate::filter::object_as_x(r))))
    } else if t.can(Capability::ReadsChosen) && spec.filter.reads_chosen() {
        // A target "of the chosen type" or "the chosen player controls" reads the value the
        // ability's source chose as it entered ([`State::chosen_x_by`]), or a spell's caster chooses.
        Some(match source {
            Some(r) => u64::from(s.chosen_x_by(t, r, itself.holder, &spec.filter)),
            None => super::chosen_type::as_x(s, t, spec, you, itself),
        })
    } else {
        Some(x)
    }
}

/// The permanent an ability's source is attached to, or for a source that has left, was attached
/// to as it left (see [CR 608.2h](https://yawgatog.com/resources/magic-rules/#R6082h)): "if it's
/// no longer in that zone ... the effect uses the object's last known information." None for a
/// source on the battlefield that is attached to nothing, and for a host that has left, which no
/// creature is still in a block with.
#[cold]
#[inline(never)]
fn host<L: Layout>(s: &State<L>, source: ObjectRef<L>) -> Option<ObjectRef<L>> {
    let host = if s.is_current(source) {
        s.object(source.slot)
            .attached_to()
            .map(|slot| s.object_ref(slot))
    } else {
        s.last_known(source)?.attached_to()
    };
    host.filter(|&host| s.is_current(host))
}

/// Whether a target's filter compares names with what its ability triggered on, itself or
/// through a filter it is made of.
fn names_triggering(filter: &Filter) -> bool {
    if let Filter::Not(filter) = filter {
        names_triggering(filter)
    } else if let Filter::All(filters) | Filter::AnyOf(filters) = filter {
        filters.iter().any(names_triggering)
    } else {
        matches!(filter, Filter::SameNameAs(Objects::TriggeredOn))
    }
}

/// The power of an ability's source, its last known power once it has left the battlefield
/// (see [CR 608.2h](https://yawgatog.com/resources/magic-rules/#R6082h)): "if it's no longer in
/// that zone ... the effect uses the object's last known information." A source that left and
/// came back is a new object (see CR 400.7), so the power of the one that left is still what
/// counts. None for a negative power or no source.
#[cold]
#[inline(never)]
fn source_power<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    source: Option<ObjectRef<L>>,
) -> Option<u32> {
    let source = source?;
    let power = if s.is_current(source) && s.object(source.slot).on_battlefield() {
        s.power(t, source.slot)
    } else {
        s.last_known(source)?.derived.power
    };
    u32::try_from(vellum_kernel::Number::to_i64(power)).ok()
}
