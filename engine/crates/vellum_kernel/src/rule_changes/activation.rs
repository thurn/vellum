//! Which [`RuleKind`] a ban on activating the abilities of some sources is.
//!
//! Implements: none. Classifies rule changes described by card definitions.

use vellum_card::{AbilitySources, Named, Players};

use super::{RuleKind, Unchecked, of_a_permanent};

/// The kind of [`vellum_card::Governed::ActivateAbilities`] with `When::Never` (or, of every source
/// with mana abilities, `When::OnlyOnOwnTurn`) for `players`, whom
/// a static ability may name if `supported`. A ban with mana abilities has a kind of its own,
/// which finding mana sources asks.
pub(super) fn of_ban(
    players: Players,
    supported: bool,
    sources: AbilitySources,
    mana_abilities: bool,
) -> Result<RuleKind, Unchecked> {
    let kind = match sources {
        AbilitySources::Named(Named::Chosen) => {
            if mana_abilities {
                RuleKind::CantActivateNamedMana
            } else {
                RuleKind::CantActivateNamed
            }
        }
        // The permanents a filter accepts, and "Its activated abilities can't be activated", of the
        // permanent an Aura is attached to: read of the permanent that makes the change.
        AbilitySources::Matching(_)
        | AbilitySources::AttachedTo
        | AbilitySources::ChosenPermanent
        | AbilitySources::InZone(_) => {
            if matches!(sources, AbilitySources::Matching(filter) if !of_a_permanent(filter)) {
                return Err(Unchecked::Filter);
            }
            if mana_abilities {
                RuleKind::CantActivateMana
            } else {
                RuleKind::CantActivateFiltered
            }
        }
        // "That player can't activate abilities": a resolving effect may say it of the player it
        // targets or the one an event named. One that leaves mana abilities ("abilities that
        // aren't mana abilities") is the same kind, and finding mana sources passes it over.
        AbilitySources::Any => {
            return (supported || matches!(players, Players::Target(_) | Players::ThatPlayer))
                .then_some(RuleKind::CantActivateAny)
                .ok_or(Unchecked::Players);
        }
        // Asked of the ability as it would be activated, so a ban that spared mana abilities
        // would need a kind of its own.
        AbilitySources::PowerUp if mana_abilities => RuleKind::CantActivatePowerUp,
        AbilitySources::PowerUp
        | AbilitySources::Named(_)
        | AbilitySources::Others(_)
        | AbilitySources::GraveyardMatching(_) => return Err(Unchecked::Rule),
    };
    supported.then_some(kind).ok_or(Unchecked::Players)
}

/// The kind of [`vellum_card::Governed::ActivateTapAbilities`] with `When::Never` for `players`: a
/// ban on every player, asked of the permanent whose {T} would be paid.
pub(super) fn of_tap_ban(players: Players, sources: AbilitySources) -> Result<RuleKind, Unchecked> {
    if players != Players::EachPlayer {
        return Err(Unchecked::Players);
    }
    match sources {
        AbilitySources::AttachedTo => Ok(RuleKind::CantActivateWithTap),
        AbilitySources::Matching(filter) if of_a_permanent(filter) => {
            Ok(RuleKind::CantActivateWithTap)
        }
        AbilitySources::Matching(_) => Err(Unchecked::Filter),
        AbilitySources::Named(_)
        | AbilitySources::Others(_)
        | AbilitySources::GraveyardMatching(_)
        | AbilitySources::InZone(_)
        | AbilitySources::ChosenPermanent
        | AbilitySources::Any
        | AbilitySources::PowerUp => Err(Unchecked::Rule),
    }
}
