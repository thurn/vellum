//! Which static abilities of an emblem the layers apply.
//!
//! Implements: none. Checks the static abilities of emblems for the card table.

use vellum_card::{AbilityKind, Amount, CardDef, Modification, Objects, Zone};

use super::Unapplied;

/// The first reason the layers cannot apply a static ability of `emblem`, a card some card
/// of the game gives a player as an emblem (see [CR 114.4]): "Abilities of emblems function
/// in the command zone."
///
/// The layers list an emblem's static abilities with those of the permanents
/// (`vellum_rules`' `layers`), with what they affect found by their filter, "you" read as
/// the emblem's holder. Within a layer its effect applies by the emblem's timestamp (see
/// [CR 613.7a]), which matters to a change that sets a value. Only one with fixed amounts is
/// accepted: the emblem's effects are resolved with no permanent to read an amount for.
///
/// [CR 114.4]: https://yawgatog.com/resources/magic-rules/#R1144
/// [CR 613.7a]: https://yawgatog.com/resources/magic-rules/#R6137a
pub(crate) fn check_emblem(emblem: &CardDef) -> Result<(), Unapplied> {
    let abilities = emblem.faces.iter().flat_map(|face| face.abilities);
    // Only an emblem's triggered abilities (`vellum_rules`' trigger matching), its activated
    // abilities (its `casting::legal::activation`), its layer effects and its rules for players
    // are read from the command zone: anything else, such as a replacement effect, would do
    // nothing, so it is refused.
    if abilities.clone().any(|ability| match ability.kind() {
        AbilityKind::Triggered | AbilityKind::Activated => false,
        AbilityKind::Static => ability.layer().is_none() && ability.rule().is_none(),
        AbilityKind::Spell
        | AbilityKind::Mana
        | AbilityKind::Replacement
        | AbilityKind::ManaChange => true,
    }) {
        return Err(Unapplied::EmblemAbility);
    }
    for spec in abilities
        .filter(|ability| ability.kind() == AbilityKind::Static)
        .filter_map(vellum_card::Ability::layer)
    {
        if !matches!(
            spec.affected,
            Objects::All {
                zone: Zone::Battlefield,
                ..
            }
        ) {
            return Err(Unapplied::EmblemAffected);
        }
        if spec.condition.is_some() {
            return Err(Unapplied::EmblemCondition);
        }
        if spec.modifications.len() != 1 {
            return Err(Unapplied::EmblemParts);
        }
        if !spec.modifications.iter().all(|&m| {
            // A protection the layer results have no bit for is read through the permanent or
            // the resolved effect that gives it, and an emblem is neither.
            if let Modification::AddProtection(from) = m {
                return !crate::protection::needs_a_row(from);
            }
            matches!(
                m,
                Modification::ModifyPt(..)
                    | Modification::ModifyPtLarge(..)
                    | Modification::SetBasePt(Amount::Fixed(_), Amount::Fixed(_))
                    | Modification::AddKeywords(_)
                    | Modification::AddSupertypes(_)
            )
        }) {
            return Err(Unapplied::EmblemModification);
        }
        if super::Inputs::of_effect(spec) != super::Inputs::NONE {
            return Err(Unapplied::Unwatched);
        }
    }
    for ability in emblem
        .faces
        .iter()
        .flat_map(|face| face.abilities)
        .filter(|ability| ability.kind() == AbilityKind::Static)
    {
        let Some(rule) = ability.rule() else {
            continue;
        };
        // A rule for players, one about the creatures a filter accepts that the combat
        // declarations read from the emblems (the Ring's "Your Ring-bearer ... can't be blocked
        // by creatures with greater power"), or a spell-cost rule with no condition and a fixed
        // change ("Artifact spells you cast cost {1} less to cast."), which `spell_cost` reads
        // from the emblems.
        let about_creatures = matches!(
            rule.what,
            vellum_card::Governed::BlockedBy {
                attackers: Objects::All {
                    zone: Zone::Battlefield,
                    ..
                },
                ..
            } | vellum_card::Governed::AttackDespiteDefender(Objects::All {
                zone: Zone::Battlefield,
                ..
            })
        );
        let spell_cost = ability.condition().is_none()
            && crate::rule_changes::RuleKind::of(rule)
                == Ok(crate::rule_changes::RuleKind::SpellCost)
            && matches!(
                rule.what,
                vellum_card::Governed::SpellCosts {
                    spells,
                    change: vellum_card::SpellCost::Less(_)
                        | vellum_card::SpellCost::More(_)
                        | vellum_card::SpellCost::LessMana(_)
                        | vellum_card::SpellCost::AtLeast(_),
                    ..
                } if !spells.reads_spell_targets() && !spells.reads_chosen()
            );
        if !about_creatures
            && !spell_cost
            && !crate::rule_changes::RuleKind::of(rule)
                .is_ok_and(crate::rule_changes::RuleKind::of_players)
        {
            return Err(Unapplied::EmblemAbility);
        }
    }
    Ok(())
}

/// Whether `emblem` has a static ability: a continuous effect or a rule change for players,
/// which the layers and the player rules read from the emblems of each player.
pub(crate) fn has_static(emblem: &CardDef) -> bool {
    (emblem.faces.iter().flat_map(|face| face.abilities)).any(|ability| {
        ability.kind() == AbilityKind::Static
            && (ability.layer().is_some() || ability.rule().is_some())
    })
}
