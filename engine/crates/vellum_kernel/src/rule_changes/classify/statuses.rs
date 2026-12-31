//! Which kind of rule change each one about what may happen to a permanent is (whether it phases in,
//! regenerates, turns face up and so on), and each one about how it stations and crews.
//!
//! Implements: none. Classifies rule changes described by card definitions.

use vellum_card::{Assigns, Filter, Governed, Objects, Players, RuleChange, When, Zone};

use super::super::{RuleKind, Unchecked, permanents};

pub(super) fn of(rule: &RuleChange) -> Result<RuleKind, Unchecked> {
    let for_controller = |kind| {
        matches!(rule.players, Players::You)
            .then_some(kind)
            .ok_or(Unchecked::Players)
    };
    match (rule.what, rule.when) {
        // "Damage isn't removed from this creature during cleanup steps": of the permanent itself.
        (Governed::RemoveDamageInCleanup(Objects::This), When::Never) => {
            for_controller(RuleKind::KeepsDamage)
        }
        // "It can't phase in for as long as ...", "Permanents can't phase in.": asked at untap.
        (Governed::CantPhaseIn(objects), When::Never) => {
            permanents::of_phasing_in(objects).and_then(for_controller)
        }
        // "This creature can't phase out": a resolved effect, asked of each permanent that would.
        (
            Governed::CantPhaseOut(Objects::This | Objects::Target(_) | Objects::Those),
            When::Never,
        ) => for_controller(RuleKind::CantPhaseOut),
        // "It can't be regenerated this turn", "that creature can't be regenerated this turn" of a
        // trigger's object: a resolved effect, asked of each it names.
        (
            Governed::Regenerate(
                Objects::This | Objects::Target(_) | Objects::Those | Objects::TriggeredOn,
            ),
            When::Never,
        ) => for_controller(RuleKind::CantBeRegenerated),
        // "Damage that would be dealt to that creature this turn can't be prevented or dealt instead to
        // another permanent or player": a resolved effect, asked of each it names.
        (
            Governed::PreventOrRedirectDamageTo(
                Objects::This | Objects::Target(_) | Objects::Those,
            ),
            When::Never,
        ) => for_controller(RuleKind::DamageStaysOn),
        // Asked of each creature marked as the target of the effect deals it damage.
        (what, When::Never) if what.is_about_what_the_target_damages() => {
            for_controller(RuleKind::CantBeRegenerated)
        }
        // "Creatures dealt damage by this creature this turn can't be regenerated this turn.": a
        // static ability, asked of each permanent that would regenerate.
        (
            Governed::Regenerate(Objects::All {
                zone: Zone::Battlefield,
                filter,
            }),
            When::Never,
        ) => {
            readable_by_a_static(&filter)?;
            for_controller(RuleKind::CantBeRegenerated)
        }
        // "Enchanted creature ... can't become suspected": asked of it, or of its Aura.
        (Governed::BecomeSuspected(Objects::This | Objects::AttachedTo), When::Never) => {
            for_controller(RuleKind::CantBecomeSuspected)
        }
        (Governed::Crew(Objects::This | Objects::AttachedTo), When::Never) => {
            for_controller(RuleKind::CantCrew)
        }
        (
            Governed::Transform(_)
            | Governed::BeSacrificed(_)
            | Governed::TurnFaceUp(_)
            | Governed::BecomeEnchanted(_),
            When::Never,
        ) => permanents::of_a_ban(rule.what).and_then(for_controller),
        // "Umbra armor": asked of the Aura itself as what it enchants would be destroyed.
        (Governed::UmbraArmor(Objects::This), When::AsUsual) => {
            for_controller(RuleKind::UmbraArmor)
        }
        // "The legend rule doesn't apply to Spiders you control": of the permanents a filter
        // accepts on the battlefield, read for the controller of the one that says it.
        (
            Governed::LegendRule(Objects::All {
                zone: Zone::Battlefield,
                filter,
            }),
            When::Never,
        ) => {
            readable_by_a_static(&filter)?;
            for_controller(RuleKind::NoLegendRule)
        }
        // "Each creature you control ... stations permanents using its toughness": of a
        // creature that may have left by the time the ability resolves.
        (
            Governed::StationsWith {
                creatures:
                    Objects::All {
                        zone: Zone::Battlefield,
                        filter,
                    },
                by: Assigns::Toughness,
            },
            When::AsUsual,
        ) => {
            if !filter.reads_last_known_row() {
                return Err(Unchecked::Filter);
            }
            for_controller(RuleKind::StationsWith)
        }
        // "Sulu stations Spacecraft as though his power were tripled": of the creature itself.
        (
            Governed::StationsWithPowerTimes {
                creatures: Objects::This,
                ..
            },
            When::AsUsual,
        ) => for_controller(RuleKind::StationsWith),
        // "This creature saddles Mounts and crews Vehicles as though its power were 2 greater":
        // its controller pays the cost, so the change is asked of the creature itself.
        (
            Governed::CrewsWith {
                creatures: Objects::This,
                ..
            },
            When::AsUsual,
        ) => for_controller(RuleKind::CrewsWith),
        // A change said with another time, or of other permanents than a check finds it on.
        _ => Err(Unchecked::Rule),
    }
}

/// Refuses a filter that a static ability can't ask of each permanent: one that needs a resolving
/// spell or ability, or that reads the power of its source.
fn readable_by_a_static(filter: &Filter) -> Result<(), Unchecked> {
    if filter.needs_a_resolution() || filter.reads_source_power() {
        return Err(Unchecked::Filter);
    }
    Ok(())
}
