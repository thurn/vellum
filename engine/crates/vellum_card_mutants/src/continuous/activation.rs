//! The neighbours of rule changes that stop activating abilities.

use vellum_card::{AbilitySources, Filter, Governed};

use super::Neighbours;
use super::filters;

/// The neighbours of a prohibition on activating abilities: mana abilities stopped or not, and
/// of a filter, the same prohibition on other permanents.
pub(super) fn activate_abilities(
    sources: AbilitySources,
    mana_abilities: bool,
) -> Neighbours<Governed> {
    let mut out = vec![(
        format!("mana abilities {}", !mana_abilities),
        Governed::ActivateAbilities {
            sources,
            mana_abilities: !mana_abilities,
        },
    )];
    // Those of every permanent rather than of the one it is attached to.
    if sources == AbilitySources::AttachedTo {
        out.push((
            "of every permanent".to_owned(),
            Governed::ActivateAbilities {
                sources: AbilitySources::Matching(Filter::Any),
                mana_abilities,
            },
        ));
    }
    if let AbilitySources::Matching(filter) = sources {
        out.extend(filters(filter).into_iter().map(|(name, f)| {
            (
                name,
                Governed::ActivateAbilities {
                    sources: AbilitySources::Matching(f),
                    mana_abilities,
                },
            )
        }));
    }
    out
}

/// The neighbours of a prohibition on activating abilities with {T} in their costs: one on every
/// activated ability of the same permanents, and the same prohibition on other permanents.
pub(super) fn tap_abilities(sources: AbilitySources) -> Neighbours<Governed> {
    let mut out = vec![(
        "every activated ability".to_owned(),
        Governed::ActivateAbilities {
            sources,
            mana_abilities: true,
        },
    )];
    if sources == AbilitySources::AttachedTo {
        out.push((
            "of every permanent".to_owned(),
            Governed::ActivateTapAbilities(AbilitySources::Matching(Filter::Any)),
        ));
    }
    if let AbilitySources::Matching(filter) = sources {
        out.extend(filters(filter).into_iter().map(|(name, f)| {
            (
                name,
                Governed::ActivateTapAbilities(AbilitySources::Matching(f)),
            )
        }));
    }
    out
}
