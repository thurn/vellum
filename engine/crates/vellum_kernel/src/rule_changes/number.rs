//! Numbering the rule changes named by a card and its mana riders.

use vellum_card::{
    Ability, AbilityKind, CANT_BE_COUNTERED, CardDef, Filter, Governed, Objects, RuleChange,
    SpellCost, ZoneSet,
};

use crate::event::Replaces;

use super::filters::{of_a_permanent, reads_block_rule_source};
use super::{RuleChanges, RuleKind, Unchecked};

/// Numbers the rule changes the abilities of a card's faces name, or of the abilities they
/// grant, and gives [`Replaces::PLAYER_RULE_CHANGE`] if a static ability of it makes one for
/// players. Or the first of them the rules cannot check.
pub(crate) fn number(def: &CardDef, rules: &mut RuleChanges) -> Result<Replaces, Unchecked> {
    let mut mask = Replaces::NONE;
    for face in def.faces {
        for ability in face.abilities.iter().chain(face.grants) {
            mask |= named_by(ability, rules)?;
            // A land card's permission to be played from another zone, and a permanent's to play
            // a card of each permanent type from a graveyard, is no rule change, but
            // the land plays read it in the same place (see CR 116.2a).
            rules.changes_land_plays |=
                ability.self_play_zone().is_some() || ability.grants_each_type_from_graveyard();
            if let Some(vellum_card::Rider::Rule(rule)) = ability.spend().and_then(|r| r.rider) {
                number_rider(rule, rules)?;
            }
        }
    }
    Ok(mask)
}

/// Numbers the rider of a mana ability's restriction, a rule change the mana starts on the
/// spell it is spent on (see [CR 106.6]): "Some spells or abilities that produce mana ... have an
/// additional effect that affects the spell or ability that mana is spent on". So it is one
/// asked of an object.
///
/// [CR 106.6]: https://yawgatog.com/resources/magic-rules/#R1066
fn number_rider(rider: &'static RuleChange, rules: &mut RuleChanges) -> Result<(), Unchecked> {
    if RuleKind::of(rider)?.of_players() {
        return Err(Unchecked::Rule);
    }
    rules.number(rider)?;
    Ok(())
}

/// Numbers the rule changes `ability` names and gives [`Replaces::PLAYER_RULE_CHANGE`]
/// if it is a static ability's rule for players.
pub(super) fn named_by(ability: &Ability, rules: &mut RuleChanges) -> Result<Replaces, Unchecked> {
    let mut replaces = Replaces::NONE;
    ability.try_for_each_rule(|rule| {
        replaces |= number_for(ability, rule, rules)?;
        Ok(())
    })?;
    Ok(replaces)
}

/// Whether `rule` says that the creatures a filter accepts can't attack or can't block, by a
/// filter that a resolved effect can read as creatures are declared: one with no value of the
/// object that started it.
fn bans_a_group(rule: &RuleChange) -> bool {
    matches!(rule.what.group_banned_from_combat(), Some(filter) if of_a_permanent(filter))
}

/// Whether a change to what spells cost says all of it by itself, so that a resolved effect may
/// start it: a target or a value chosen is read for the permanent that makes the rule. A
/// reduction by an amount is started with the amount as it is then
/// ([`crate::effects::Continuous::RuleBy`]).
fn prices_without_its_maker(rule: &RuleChange) -> bool {
    matches!(
        rule.what,
        Governed::SpellCosts {
            spells,
            change: SpellCost::More(_)
                | SpellCost::Less(_)
                | SpellCost::LessBy(_)
                | SpellCost::AtLeast(_)
                | SpellCost::LessMana(_),
            ..
        } if !spells.reads_spell_targets() && !spells.reads_chosen()
    )
}

#[allow(clippy::too_many_lines)] // One arm per shape of rule change.
fn number_for(
    ability: &Ability,
    rule: &'static RuleChange,
    rules: &mut RuleChanges,
) -> Result<Replaces, Unchecked> {
    let first = rules.id(rule).is_none();
    let id = rules.number(rule)?;
    let kind = RuleKind::of(rule)?;
    let of_players = kind.of_players();
    let is_static = ability.kind() == AbilityKind::Static;
    // A static ability of the blocker, or of what is attached to it, is still there to read its
    // controller and words from. An effect that has resolved leaves only the rule's number.
    if let Governed::BlocksOnly {
        blockers,
        attackers,
    } = rule.what
        && !(is_static && matches!(blockers, Objects::This | Objects::AttachedTo))
        && reads_block_rule_source(*attackers)
    {
        return Err(Unchecked::Filter);
    }
    match (is_static, of_players) {
        // A static ability has no target, and no event names a player for it.
        (true, _)
            if matches!(
                rule.players,
                vellum_card::Players::Target(_) | vellum_card::Players::ThatPlayer
            ) =>
        {
            Err(Unchecked::Players)
        }
        // "As long as [this] attacked this turn, you may play ...": kept, as the condition of a
        // rule change asked of a permanent is, for whoever reads the permission.
        (true, true)
            if kind.permits_playing()
                && (ability.condition()).is_some_and(crate::static_ability::reads_as_asked) =>
        {
            rules.keep_condition(id, ability.condition(), first);
            Ok(Replaces::PLAYER_RULE_CHANGE)
        }
        // "This spell costs {3} less to cast if you've sacrificed an artifact this turn.": only the
        // spell with it reads it, as its cost is determined, and asks whatever condition a
        // resolving ability may (the rules' `continuous::spell_cost`). No layer reads it.
        (true, true)
            if matches!(rule.what, Governed::SpellCosts { .. })
                && ability.zones() == ZoneSet::STACK =>
        {
            Ok(Replaces::PLAYER_RULE_CHANGE)
        }
        (true, true)
            if ability
                .condition()
                .is_some_and(|condition| !crate::static_ability::supports_condition(condition)) =>
        {
            Err(Unchecked::Condition)
        }
        // A resolved effect has no permanent whose chosen value it could read, or whose enchanted
        // player, and starts its rule for the players it finds then, not for those who attack later.
        (false, _)
            if kind.reads_its_maker()
                || matches!(
                    rule.players,
                    vellum_card::Players::Enchanted | vellum_card::Players::OpponentsWhoAttackedYou
                )
                || matches!(
                    rule.what,
                    Governed::SpellCosts {
                        spells: Filter::Chosen(_),
                        ..
                    }
                ) =>
        {
            Err(Unchecked::Rule)
        }
        // A requirement to attack some players reads them for the creature's owner, and one to
        // block an attacker names a pair of creatures, which only a resolved effect says.
        (true, false)
            if matches!(
                rule.what,
                Governed::AttacksPlayerIfAble(_) | Governed::BlocksIfAble { .. }
            ) =>
        {
            Err(Unchecked::Rule)
        }
        // A lock on the permanents it names is found by the entries of the effects that started
        // it, and a permission for one cast is an entry that the cast uses up.
        (true, _)
            if kind == RuleKind::CantActivateOn
                || matches!(rule.what, Governed::CastOnceFromGraveyard { .. }) =>
        {
            Err(Unchecked::Rule)
        }
        // The players found with the layers are read for an effect's entries alone, one for each
        // time an effect started the requirements.
        (true, true) if kind == RuleKind::AttacksOthers => Err(Unchecked::Rule),
        // A static ability's combat rule is found on the creature with it or the one it is
        // attached to, never on a creature another object names. "Can't be blocked by ...",
        // "except by ..." and "by more than ..." may be said of the creatures a filter accepts
        // too ("Creatures you control can't be blocked by Walls."): the declaration of blockers
        // reads the permanents and emblems that say it (the rules' `blocked_by_rules`). So may
        // "Each creature assigns combat damage equal to its toughness rather than its power.",
        // which combat damage reads from the permanents that say it.
        (true, false)
            if kind.started_on_a_permanent()
                && !matches!(rule.what.about(), Some(Objects::This | Objects::AttachedTo))
                && !matches!(
                    rule.what,
                    Governed::BlockedBy {
                        attackers: Objects::All {
                            zone: vellum_card::Zone::Battlefield,
                            ..
                        },
                        ..
                    } | Governed::AttackDespiteDefender(Objects::All {
                        zone: vellum_card::Zone::Battlefield,
                        ..
                    }) | Governed::AssignsCombatDamage {
                        creatures: Objects::All {
                            zone: vellum_card::Zone::Battlefield,
                            ..
                        },
                        ..
                    }
                ) =>
        {
            Err(Unchecked::Rule)
        }
        (true, true) => {
            if kind.costs_in_combat() {
                rules.keep_condition(id, ability.condition(), first);
            }
            Ok(Replaces::PLAYER_RULE_CHANGE)
        }
        // Asked of the permanent, with its condition, as the rule is applied.
        (true, false) => {
            rules.keep_condition(id, ability.condition(), first);
            Ok(Replaces::NONE)
        }
        // Started by the ability's effect, on the players it names as it resolves.
        (false, true) => Ok(Replaces::NONE),
        // Started by the ability's effect, as an Effects entry on each creature it is about,
        // which the combat declarations find (the rules' `combat_rules_on`).
        (false, false) if matches!(kind, RuleKind::CantAttack) => {
            if matches!(
                rule.what,
                Governed::Attack {
                    attackers: Objects::Target(_),
                    unless_defender_controls: None
                }
            ) {
                Ok(Replaces::NONE)
            } else {
                Err(Unchecked::Rule)
            }
        }
        // "Target creature can't block this turn.": of the creature the effect targeted, never of
        // the ability's own source or what it is attached to, which only a static ability says. Or
        // "Creatures without flying can't block this turn.": started on the player whose spell or
        // ability says it (the rules' `banned_with_a_group`).
        (false, false) if matches!(kind, RuleKind::CantBlock) => {
            if matches!(rule.what, Governed::Block(Objects::Target(_))) || bans_a_group(rule) {
                Ok(Replaces::NONE)
            } else {
                Err(Unchecked::Rule)
            }
        }
        // "Only land creatures can attack during that combat phase": a restriction that comes with
        // a phase the ability adds, which the declaration of attackers reads for that phase. Or
        // "Creatures can't attack this turn.", started on a player as such a ban on blocking is.
        (false, false)
            if kind.started_on_a_permanent()
                || (kind == RuleKind::CreaturesCantAttack && bans_a_group(rule)) =>
        {
            Ok(Replaces::NONE)
        }
        // "Face-down spells you cast this turn cost {1} less to cast.": started on the players it
        // names, as an Effects entry each, which the rules' `spell_cost` adds up.
        (false, false) if kind == RuleKind::SpellCost && prices_without_its_maker(rule) => {
            Ok(Replaces::NONE)
        }
        // "The next spell you cast this turn can't be countered": started on that spell as it
        // becomes cast (the rules' `interpret::protect_next_spell`).
        (false, false) if std::ptr::eq(rule, &raw const CANT_BE_COUNTERED) => Ok(Replaces::NONE),
        (false, false) => Err(Unchecked::Rule),
    }
}
