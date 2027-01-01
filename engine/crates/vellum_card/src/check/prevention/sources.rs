//! The shields against sources with a quality, or against a chosen one of the colors of the mana
//! spent.

use super::super::{Checked, Malformed};
use super::names_only_a_type;
use crate::DamageInstruction;
use crate::effect::{Effect, Objects, Players, PreventSide, Prevention, Recipients};
use crate::ids::Zone;
use crate::{ChosenKind, Filter};

/// "Prevent all damage that would be dealt to you this turn by a source of your choice that shares a
/// color with the mana spent on this activation cost", which only an activated ability can say.
pub(super) const fn of_spent_color(ability: &crate::Ability, effect: &Effect) -> Checked {
    if matches!(
        effect,
        Effect::Damage(DamageInstruction::PreventDamage {
            to: Recipients::Players(Players::You),
            prevention: Prevention::All,
            side: PreventSide::To,
            combat_only: false,
            then: None,
            ..
        })
    ) && matches!(ability.kind(), crate::AbilityKind::Activated)
    {
        Ok(())
    } else {
        Err(Malformed::NotYet(
            "a source that shares a color with the mana spent on an activation, for anything but all damage to you this turn",
        ))
    }
}

/// [`Prevention::AllFromSources`] and [`Prevention::AllFromAnySource`] shield you and the
/// permanents of a filter, or everything, with a `from` filter that needs no resolution. The
/// latter may also shield a target from sources of a color or type, or of the color of your choice.
pub(super) const fn all_from_sources(effect: &Effect) -> Checked {
    let Effect::Damage(DamageInstruction::PreventDamage {
        to,
        prevention,
        from,
        side,
        then,
        ..
    }) = effect
    else {
        return Ok(());
    };
    let to_them = matches!(side, PreventSide::To) && then.is_none();
    // "That creature ... by colorless sources": the shield is on the target and can't tell who
    // cast the spell, so its filter may only read what the source is. A color of your choice is
    // kept with the shield.
    if to_them
        && matches!(
            effect,
            Effect::Damage(DamageInstruction::PreventDamage {
                to: Recipients::Permanents(Objects::Target(_))
                    | Recipients::Both(Players::Target(_), Objects::Target(_)),
                prevention: Prevention::AllFromAnySource,
                from: Some(
                    Filter::Colorless
                        | Filter::Colored
                        | Filter::ColorNotedInDraft(_)
                        | Filter::ColorWords(_)
                        | Filter::Types(_)
                        | Filter::Chosen(ChosenKind::Color)
                ),
                ..
            })
        )
    {
        return Ok(());
    }
    // "Prevent all damage that sources of the color of your choice would deal this turn": one shield
    // for everything, which keeps the color.
    if to_them
        && to.are_everything()
        && matches!(
            effect,
            Effect::Damage(DamageInstruction::PreventDamage {
                prevention: Prevention::AllFromAnySource,
                from: Some(Filter::Chosen(ChosenKind::Color)),
                combat_only: false,
                ..
            })
        )
    {
        return Ok(());
    }
    // Each shield is on you, whom its filters read as "you", and outlasts the resolution.
    let yours = matches!(
        to,
        Recipients::Players(Players::You)
            | Recipients::Permanents(Objects::All {
                zone: Zone::Battlefield,
                ..
            })
            | Recipients::Both(
                Players::You,
                Objects::All {
                    zone: Zone::Battlefield,
                    ..
                }
            )
    );
    // "Prevent all damage that would be dealt this turn by non-Human sources": a shield on each
    // player and one on each for the permanents they control, so that none ends as another player
    // leaves the game. The filter must not say "you", which each player's shield would read as that
    // player.
    let everyone = matches!(prevention, Prevention::AllFromAnySource)
        && to.are_everything()
        && matches!(to, Recipients::Both(_, Objects::InZoneOf { .. }))
        && matches!(from, Some(from) if names_only_a_type(from));
    // "Prevent all damage that creatures would deal to players this turn": a shield on each
    // player. As above, the filter must not say "you".
    let all_players = matches!(
        prevention,
        Prevention::AllFromSources | Prevention::AllFromAnySource
    ) && matches!(to, Recipients::Players(Players::EachPlayer))
        && matches!(from, Some(from) if names_only_a_type(from));
    match from {
        Some(from) if (yours || everyone || all_players) && to_them => {
            // Only a shield on a target, or one for everything, keeps what was chosen.
            if from.needs_a_resolution() || from.reads_chosen() {
                Err(Malformed::ShieldFilter)
            } else {
                Ok(())
            }
        }
        _ => Err(Malformed::NotYet(
            "`Prevention::AllFromSources` or `Prevention::AllFromAnySource` without a `from`, or for anything but damage to you and the permanents of a filter, or to everything from sources of given characteristics",
        )),
    }
}
