//! The players, abilities and objects that a target spec chooses from, by the kind of thing it
//! names, before its filter is asked.
//!
//! Implements: none. Finds candidates under the rules declared by the parent module.

use super::{
    Chooser, Itself, TargetSet, abilities, ability_domain, aimed_abilities, amounts, carried,
    change, controlled_by_carried, mode_chooser, restricted, targetable_objects,
    targetable_players, targeting,
};
use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::card::{TargetKind, TargetSpec};
use crate::continuous::rule_change::{
    can_target_only, cant_target_on_battlefield, targetable_in_graveyards, without_untargetable,
};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{ObjectRef, State, Zone};
use crate::table::{Capabilities, Capability, GameTable};
use vellum_card::{CarriedChoice, OpponentsChoice, TypesOfThat};

/// What [`candidates`] chooses from: the players and abilities a spec can choose, and the
/// objects its filter is still to pass on. This excludes permanents with shroud or protection
/// from the spell or the ability's source ([`targetable_objects`]), and cards in graveyards while
/// a rule says they can't be targeted ([`targetable_in_graveyards`]).
///
/// A resolving spell's object stays in the stack zone while its entry is held separately
/// (see [CR 608.2n]): "As the final part of an instant or sorcery spell's resolution, the
/// spell is put into its owner's graveyard." Use zone membership so a copy can choose a
/// resolving spell as a new target.
///
/// [CR 608.2n]: https://yawgatog.com/resources/magic-rules/#R6082n
pub(super) fn domain<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    spec: &TargetSpec,
    you: Seat,
    itself: Itself<L>,
    source: Option<ObjectRef<L>>,
) -> TargetSet<L> {
    let set = domain_of_kind(s, t, spec, you, itself, source);
    if spec.single_target | spec.targeted {
        return change::with_its_targets(s, spec, set);
    }
    set
}

/// [`domain`] by the spec's kind, before how many targets a spell or ability has is asked.
#[allow(
    clippy::inline_always,
    clippy::too_many_lines,
    reason = "one arm per kind"
)]
#[inline(always)]
fn domain_of_kind<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    spec: &TargetSpec,
    you: Seat,
    itself: Itself<L>,
    source: Option<ObjectRef<L>>,
) -> TargetSet<L> {
    let players = match spec.kind {
        TargetKind::Player
        | TargetKind::PermanentOrPlayer
        | TargetKind::PermanentOrOpponent
        | TargetKind::DamagedPermanentOrPlayer => {
            targetable_players(s, t, spec, you, itself, source)
        }
        TargetKind::Permanent
        | TargetKind::Spell
        | TargetKind::SpellOrPermanent
        | TargetKind::ExiledCard
        | TargetKind::AnteCard
        | TargetKind::GraveyardCard
        | TargetKind::GraveyardOrExiledCard
        | TargetKind::PermanentOrGraveyardCard
        | TargetKind::PermanentOrExiledCard
        | TargetKind::SpellPermanentOrGraveyardCard
        | TargetKind::Ability
        | TargetKind::ActivatedAbility
        | TargetKind::LoyaltyAbility
        | TargetKind::TriggeredAbility
        | TargetKind::SpellOrTriggeredAbility
        | TargetKind::SpellOrAbility => PlayerSet::NOBODY,
    };
    let mut within = match spec.kind {
        TargetKind::Player => Bitboard::EMPTY,
        TargetKind::Permanent
        | TargetKind::PermanentOrPlayer
        | TargetKind::PermanentOrOpponent
        | TargetKind::DamagedPermanentOrPlayer => s.in_zone(Zone::Battlefield),
        TargetKind::Spell => s.in_zone(Zone::Stack),
        TargetKind::SpellOrPermanent => s.in_zone(Zone::Stack) | s.in_zone(Zone::Battlefield),
        TargetKind::GraveyardCard => targetable_in_graveyards(s, t, you),
        TargetKind::GraveyardOrExiledCard => {
            targetable_in_graveyards(s, t, you) | s.in_zone(Zone::Exile)
        }
        TargetKind::PermanentOrGraveyardCard => {
            s.in_zone(Zone::Battlefield) | targetable_in_graveyards(s, t, you)
        }
        TargetKind::SpellPermanentOrGraveyardCard => {
            s.in_zone(Zone::Stack)
                | s.in_zone(Zone::Battlefield)
                | targetable_in_graveyards(s, t, you)
        }
        // The cards an ability of the source exiled, though it has left since (see CR 607.2a).
        TargetKind::ExiledCard if spec.with_this => {
            source.map_or(Bitboard::EMPTY, |source| s.exiled_with(t, source))
        }
        TargetKind::ExiledCard => s.in_zone(Zone::Exile),
        TargetKind::PermanentOrExiledCard => s.in_zone(Zone::Battlefield) | s.in_zone(Zone::Exile),
        TargetKind::AnteCard => s.ante_zone(),
        TargetKind::Ability
        | TargetKind::ActivatedAbility
        | TargetKind::LoyaltyAbility
        | TargetKind::TriggeredAbility => {
            return ability_domain(s, t, spec, you, itself, source);
        }
        TargetKind::SpellOrTriggeredAbility | TargetKind::SpellOrAbility => {
            let mut within = s.in_zone(Zone::Stack);
            if let Some(itself) = itself.spell {
                within.remove(itself);
            }
            if let Some(source) = source.filter(|_| spec.other) {
                within.remove(source.slot);
            }
            let below = s.stack().len() - usize::from(itself.on_stack);
            let mut abilities = abilities(s, spec.kind.abilities().expect("an ability"), below);
            if abilities != 0 && spec.filter.reads_spell_targets() {
                abilities = aimed_abilities(s, t, spec, you, itself, source, abilities);
            }
            return TargetSet {
                objects: within,
                players: PlayerSet::NOBODY,
                abilities,
            };
        }
    };
    if let Some(itself) = itself.spell {
        within.remove(itself);
    }
    if let Some(source) = source.filter(|_| spec.other) {
        within.remove(source.slot);
    }
    // "Other than enchanted creature", for every kind of spec that can name a permanent.
    // See CR 608.2h: "If the effect requires information from a specific object, including the
    // source of the ability itself, the effect uses the current information of that object if
    // it's in the public zone it was expected to be in". Otherwise it uses last known
    // information. A host that has left since is a new object in its new zone (see CR 400.7),
    // which the spec may name.
    // "Other than the creature tapped this way": once the cost is paid, what it tapped (see CR
    // 608.2k). Before that, when targets are chosen (see CR 601.2h), a cost that taps the
    // enchanted creature will tap the source's host.
    let tapped = spec.filter.excludes_tapped_as_cost();
    if tapped && let Some(paid) = itself.paid {
        if s.is_current(paid) {
            within.remove(paid.slot);
        }
    } else if let Some(source) = source
        && (tapped || spec.filter.excludes_attached_host())
    {
        let host = if s.is_current(source) {
            s.object(source.slot).attached_to()
        } else {
            (s.last_known(source))
                .and_then(vellum_kernel::state::LastKnown::attached_to)
                .filter(|&host| s.is_current(host))
                .map(|host| host.slot)
        };
        if let Some(host) = host {
            within.remove(host);
        }
    }
    let players = if itself.chooser != Chooser::Triggered && cant_target_on_battlefield(s, t, you) {
        within &= !s.in_zone(Zone::Battlefield);
        PlayerSet::NOBODY
    } else {
        players
    };
    within = without_untargetable(
        s,
        t,
        within,
        you,
        &|| targeting(s, t, source, itself),
        &|what| {
            let face = itself.cast.map(|(face, _)| face);
            can_target_only(s, t, spec, itself.spell.zip(face), source, what)
        },
    );
    if s.may_protect()
        || t.can_any(
            const {
                Capabilities::any_of([
                    Capability::Shroud,
                    Capability::Hexproof,
                    Capability::LimitsCastTargets,
                ])
            },
        )
    {
        within = targetable_objects(s, t, within, source, itself, you);
    }
    if spec.whose_carried {
        within = controlled_by_carried(s, within, itself.carried);
    }
    if spec.controlled_by_mode_chooser {
        within = mode_chooser::controlled(s, within, &itself);
    }
    if spec.attacking_carried {
        within = carried::attacking_carried(s, within, itself.carried);
    }
    if spec.chosen_by_carried == Some(CarriedChoice::OpponentsControl) {
        within = carried::controlled_by_opponents(s, within, itself.carried);
    }
    if spec.chosen_by_opponent == Some(OpponentsChoice::TheyControl) {
        within = carried::controlled_by_opponents(s, within, Some(you));
    }
    if spec.per.is_of_opponents() {
        within = restricted::opponents(s, within, you);
    }
    if spec.other_than_that
        && let Some(slot) = amounts::that_object(s, itself.triggered_on)
    {
        within.remove(slot);
    }
    if spec.types_of_that != TypesOfThat::Any {
        within = carried::by_types_of_that(s, t, within, itself.triggered_on, spec);
    }
    TargetSet {
        objects: within,
        players,
        abilities: 0,
    }
}
