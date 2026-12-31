//! The capabilities found from a whole game's rules and listeners, and the questions a
//! [`GameTable`] answers from its capabilities.
//!
//! Implements: none. Derives which game mechanics the current card pool can use.

use vellum_card::{Ability, AbilityKind, CardDef, Effect, Face, Governed, Zone};

use super::super::GameTable;
use super::{Capabilities, Capability};
use crate::event::{EventKind, Listens, ReplacementKind, Replaces};
use crate::rule_changes::{RuleChanges, RuleKind};

/// A permanent that sacrifices itself for mana can gain a separate tap ability,
/// as a Treasure does under an effect that grants mana abilities to tokens.
pub(super) fn sacrifice_alternatives(
    defs: &[&CardDef],
    capabilities: Capabilities,
) -> Capabilities {
    Capabilities::when(
        capabilities.contains(Capability::GrantsMana)
            && !capabilities.contains(Capability::SacrificeAlternative)
            && defs
                .iter()
                .flat_map(|def| def.faces)
                .any(|face| face.abilities.iter().any(crate::table::is_consumed)),
        Capability::SacrificeAlternative,
    )
}

/// What is looked for between the actions of a game: before the usual state-based actions, and as
/// each instruction of a resolution ends.
pub(in crate::table) fn between_actions(
    capabilities: Capabilities,
    listens: Listens,
) -> Capabilities {
    before_state_actions(capabilities, listens) | after_instruction(capabilities, listens)
}

fn before_state_actions(capabilities: Capabilities, listens: Listens) -> Capabilities {
    let special = Capability::Ascend.bit()
        | Capability::Storied.bit()
        | Capability::Sectors.bit()
        | Capability::StaticControl.bit()
        | Capability::Dungeons.bit()
        | Capability::CounterAnnihilation.bit()
        | Capability::BoundDurations.bit()
        | Capability::Soulbond.bit()
        | Capability::DayNight.bit()
        | Capability::Speed.bit();
    Capabilities::when(
        listens.hears(EventKind::State)
            || listens.hears(EventKind::ControlChanged)
            || capabilities.intersects(special),
        Capability::BeforeStateActions,
    )
}

/// Whether an instruction of a resolution has something to do as it ends
/// ([`Capability::AfterInstruction`]).
fn after_instruction(capabilities: Capabilities, listens: Listens) -> Capabilities {
    let special = Capability::ReadsSourceStats.bit() | Capability::OwesSacrifices.bit();
    Capabilities::when(
        listens.hears(EventKind::State) || capabilities.intersects(special),
        Capability::AfterInstruction,
    )
}

pub(in crate::table) fn life_gain_rules(
    capabilities: Capabilities,
    changes: &RuleChanges,
    replaces: Replaces,
) -> Capabilities {
    Capabilities::when(
        capabilities.contains(Capability::LifeGained)
            || !changes.of_kind(RuleKind::Player).is_empty()
            || replaces.replaces(ReplacementKind::LifeGain),
        Capability::LifeGainRules,
    )
}

/// What a game needs in which damage may be dealt to a player as though its source had infect
/// ([`vellum_card::PlayerRules::DAMAGE_AS_INFECT`]): poison counters, damage dealt at the same time
/// gathered so that all of it reads the life total before it, and who controlled a source that
/// has left, who gives the counters (see CR 120.3b).
fn damage_as_infect(changes: &RuleChanges) -> Capabilities {
    if !changes.changes_players(vellum_card::PlayerRules::DAMAGE_AS_INFECT) {
        return Capabilities::NONE;
    }
    Capability::PlayerCounters.bit()
        | Capability::GatherDamage.bit()
        | Capability::RecordsDamageSources.bit()
}

/// What a game needs in which damage may be dealt to creatures as though its source had wither
/// ([`vellum_card::PlayerRules::DAMAGE_AS_WITHER`]): what a printed wither needs, damage dealt at the
/// same time gathered so that the rule is read once for all of it, and who controlled a source that
/// has left, who puts the counters (see CR 120.3d).
fn damage_as_wither(changes: &RuleChanges) -> Capabilities {
    if !changes.changes_players(vellum_card::PlayerRules::DAMAGE_AS_WITHER) {
        return Capabilities::NONE;
    }
    Capability::DamageKeywords.bit()
        | Capability::CounterAnnihilation.bit()
        | Capability::GatherDamage.bit()
        | Capability::RecordsDamageSources.bit()
}

/// What a game needs in which a rule has damage dealt as counters ([`damage_as_infect`],
/// [`damage_as_wither`]).
pub(in crate::table) fn damage_as_counters(changes: &RuleChanges) -> Capabilities {
    damage_as_infect(changes) | damage_as_wither(changes)
}

/// Whether some rule in the game changes what a spell costs by what it targets, found once here
/// because every cast the rules list asks.
pub(in crate::table) fn target_prices(changes: &RuleChanges) -> Capabilities {
    let priced = changes.of_kind(RuleKind::SpellCost).iter().any(|id| {
        matches!(
            changes.get(id).what,
            Governed::SpellCosts { spells, change, .. }
                if spells.reads_spell_targets() || change.counts_targets()
        )
    });
    Capabilities::when(priced, Capability::PricesByTargets)
}

/// Whether `def` gives a player an emblem that prevents all but some of the damage a source would
/// deal ([`Capability::EmblemLimitsDamage`]).
pub(super) fn gives_limiting_emblem(def: &CardDef) -> bool {
    let mut found = false;
    def.emblems(&mut |emblem| {
        found |= (emblem.faces.iter().flat_map(|face| face.abilities))
            .any(crate::static_ability::limits_damage);
    });
    found
}

/// Whether an effect of one of `defs` lets a spell be cast that goes to the bottom of its owner's
/// library rather than to a graveyard ([`vellum_card::CastTerms::bottomed_instead`]).
pub(in crate::table) fn bottoms_spells(defs: &[&CardDef]) -> bool {
    defs.iter()
        .flat_map(|def| def.faces)
        .flat_map(|face| face.abilities.iter().chain(face.grants))
        .flat_map(vellum_card::Ability::data_effects)
        .any(|effect| {
            effect.any(&|instruction| {
                matches!(
                    instruction,
                    Effect::MayCast { terms, .. } | Effect::MayCastUpTo { terms, .. } if terms.bottomed_instead
                ) || (instruction.permitted_terms())
                    .is_some_and(|(_, terms)| terms.bottomed_instead)
            })
        })
}

/// Whether an effect of one of `defs` starts a replacement whose rewrite `is` accepts, as
/// [`Effect::ReplaceUntil`] does.
fn starts_replacement(defs: &[&CardDef], is: fn(&vellum_card::Rewrite) -> bool) -> bool {
    defs.iter()
        .flat_map(|def| def.faces)
        .flat_map(|face| face.abilities.iter().chain(face.grants))
        .flat_map(vellum_card::Ability::data_effects)
        .any(|effect| {
            effect.any(&|instruction| {
                matches!(
                    instruction,
                    Effect::ReplaceUntil { replacement, .. } if is(&replacement.rewrite)
                )
            })
        })
}

/// The events whose replacements a player may order (see CR 616.1) though no static ability of
/// `defs` replaces them: damage and a permanent's death, where a permanent may be granted a replacement of it, token
/// creation, where effects of several players may each have that player create the tokens
/// ([`vellum_card::Rewrite::CreateUnder`]), and entering, where such effects may each have an object
/// enter under that player's control ([`vellum_card::Rewrite::EntersUnder`]) or be shuffled into a
/// library while another effect exiles it ([`vellum_card::Rewrite::ShuffleIntoLibrary`]), and dying,
/// where another effect may exile for good what one of these exiles until the next end step
/// ([`vellum_card::Rewrite::ExileUntilNextEndStep`]).
pub(in crate::table) fn ordered_replacements(
    defs: &[&CardDef],
    capabilities: Capabilities,
) -> Replaces {
    let mut found = Replaces::NONE;
    if capabilities.contains(Capability::GrantsDamageReplacement) {
        found = found | ReplacementKind::Damage;
    }
    if capabilities.contains(Capability::MayDieOntoLibrary) {
        found = found | ReplacementKind::Move | ReplacementKind::MoveChoice;
    }
    if capabilities.contains(Capability::GrantsLeavingExiled) {
        found = found | ReplacementKind::Move;
    }
    if capabilities.contains(Capability::GrantsOtherReplacement) {
        let grants = (defs.iter())
            .flat_map(|def| def.faces)
            .flat_map(|face| face.grants);
        for kind in grants.filter_map(crate::listener::replaces_another_event) {
            found = found | kind;
            // Its instructions may ask, so a run of the game must be able to wait for the answer.
            if kind == ReplacementKind::Draw {
                found = found | ReplacementKind::DrawInstructions;
            }
        }
    }
    if starts_replacement(defs, |r| matches!(r, vellum_card::Rewrite::CreateUnder(_))) {
        found = found | ReplacementKind::Tokens;
    }
    if starts_replacement(defs, |r| matches!(r, vellum_card::Rewrite::EntersUnder(_))) {
        found = found | ReplacementKind::MoveChoice;
    }
    // Another effect may exile what one of these shuffles into a library instead of its entering, or
    // returns at the next end step instead of its dying.
    if starts_replacement(defs, |r| {
        matches!(
            r,
            vellum_card::Rewrite::ShuffleIntoLibrary
                | vellum_card::Rewrite::ExileUntilNextEndStep(_)
        )
    }) {
        found = found | ReplacementKind::MoveChoice;
    }
    if starts_replacement(defs, |r| {
        matches!(r, vellum_card::Rewrite::ExtraDieChooseIgnored)
    }) {
        found = found | ReplacementKind::RollDie | ReplacementKind::DieChoice;
    }
    found
}

impl GameTable {
    /// Whether rules can change the cost or legality of a spell when its caster chooses X.
    #[inline]
    pub fn rules_can_change_x_options(&self) -> bool {
        self.rule_changes.changes_x_options
    }
}

/// Whether the `i`th grant of `face` is a triggered ability a continuous effect grants and
/// the engine matches from the table of grants ([`crate::listener::granted_kind`]). One that
/// only a copy exception gives is matched from the copy's copiable values instead
/// ([`Capability::GivesTriggers`]).
pub(in crate::table) fn granted_trigger(face: &Face, i: usize) -> bool {
    crate::listener::granted_kind(&face.grants[i]).is_some()
        && !crate::listener::given_by_exception(face, i)
}

/// The event kinds trigger matching looks for away from the faces of the battlefield's
/// definitions: `away`, and in a game with mutate (`capabilities` has
/// [`Capability::Merges`]) every kind a permanent's ability listens to, `here`. A card of any
/// face may be under a merged permanent, where the table's listeners of the permanent's
/// definition do not find its triggered abilities, so trigger matching looks for them apart.
pub(in crate::table) fn merged_listen_away(
    capabilities: Capabilities,
    away: Listens,
    here: Listens,
) -> Listens {
    if capabilities.contains(Capability::Merges) {
        away | here
    } else {
        away
    }
}

/// The bits needed to read and apply a change to mana production.
pub(super) fn mana_change_capabilities(change: &vellum_card::ManaChange) -> Capabilities {
    use vellum_card::ManaChange;
    let mut found = Capability::ManaChanges.bit();
    if let ManaChange::ReplaceIfAtLeast { min_amount, .. } = change {
        found |= Capability::ManaReplacementOrder.bit();
        if *min_amount <= 1 {
            found |= Capability::ManaChangesOne.bit();
        }
    } else {
        // The order of several replacements, and the color of the mana, are asked as the
        // activation runs.
        if matches!(
            change,
            ManaChange::ReplaceWithChosen { .. }
                | ManaChange::ReplaceType { .. }
                | ManaChange::ColorlessOf { .. }
                | ManaChange::ChosenColorInstead { .. }
                | ManaChange::ColoredBecomes(_)
        ) {
            found |= Capability::ManaReplacementOrder.bit();
        }
        found |= Capability::ManaChangesOne.bit();
    }
    if let Some(restriction) = change.spend() {
        found |= super::body::restriction_capabilities(restriction);
    }
    found
}

/// The zones besides the battlefield and hands where priority looks for the activated ability `a`.
pub(super) fn activation_zones(a: &Ability) -> Capabilities {
    if a.kind() != AbilityKind::Activated {
        return Capabilities::NONE;
    }
    let works_in = |zone| a.zones().contains(zone);
    Capabilities::when(
        works_in(Zone::Graveyard) || works_in(Zone::Exile) || works_in(Zone::Command),
        Capability::ActivatesFromGraveyardOrExile,
    ) | Capabilities::when(works_in(Zone::Stack), Capability::ActivatesOnStack)
}
