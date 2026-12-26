//! Which abilities the engine reads when another object grants them to a permanent.
//!
//! Implements: none. Says what the rules find among the abilities a permanent has.

use vellum_card::{
    Ability, AbilityKind, Designation, Filter, Governed, Objects, Players, Recipients, Replaced,
    Rewrite, SpellCost, When, ZoneSet,
};

use super::granted_kind;
#[cfg(doc)]
use super::of;
use crate::rule_changes::RuleKind;

/// Whether the engine reads `ability` when another object grants it to a permanent
/// (see [CR 613.1f]): "Layer 6: Ability-adding effects, keyword counters, ability-removing
/// effects, and effects that say an object can't have an ability are applied." An activated
/// ability, a plain mana ability (`table::is_simple`), one with a mana price
/// (`table::is_granted_with_mana_price`), one that pays life
/// (`table::is_granted_with_life_price`), one whose mana is restricted
/// (`table::is_restricted_grant`) or one that also sacrifices the permanent
/// (`table::is_granted_consumed`) is offered from the abilities the permanent has ([`crate::State::abilities`]), a static ability's continuous effect is
/// applied by the layers, and a triggered ability of [`granted_kind`] is matched from the rows
/// of the table of grants each permanent has. Every other kind is found only through what the
/// card table records of each face's own abilities, so a granted one would silently do
/// nothing: another triggered ability is matched only from the listeners of the faces' own
/// abilities ([`of`]), and a replacement effect or a rule change only through the faces'
/// replacement and rule masks. Six of those are read of the permanent instead: the choice of
/// an additional counter as it enters, a counter removed instead of untapping, a replacement of
/// damage by or to the permanent ([`replaces_own_damage`]), a rule about itself that the rules
/// read of the permanent, a rule about players ([`changes_player_rules`]), and a change to what
/// the spells that target the permanent cost ([`prices_spells_that_target_it`]).
///
/// [CR 613.1f]: https://yawgatog.com/resources/magic-rules/#R6131f
pub fn read_when_granted(ability: &Ability) -> bool {
    match ability.kind() {
        AbilityKind::Activated => ability.works_where_its_kind_does(),
        AbilityKind::Static if ability.rule().is_some() => {
            rule_of_its_own(ability)
                || changes_player_rules(ability)
                || prices_spells_that_target_it(ability)
                || super::classify::triggers_again(ability)
        }
        // A granted effect on objects in every zone would leave the battlefield's layers for
        // reads the kernel makes from the face of the permanent with it (`crate::query::zone_characteristics`),
        // and the granted one is on no face.
        // Toxic is read from the abilities a creature has (`crate::State::abilities`) as its
        // combat damage is dealt. See CR 702.164c: "Combat damage dealt to a player by a
        // creature with toxic causes that creature's controller to give the player a number of
        // poison counters equal to that creature's total toxic value, in addition to the
        // damage's other results."
        AbilityKind::Static if ability.toxic_value().is_some() => true,
        AbilityKind::Static => {
            ability
                .layer()
                .is_some_and(|spec| !matches!(spec.affected, vellum_card::Objects::Everywhere(_)))
                && ability.replacement().is_none()
        }
        // An Aura's enchant ability is what its spell ability targets. See CR 702.5a:
        // "The enchant ability restricts what an Aura spell can target and what an Aura can
        // enchant." The rules read the enchant abilities an Aura has through the query of its
        // abilities (`State::abilities`), as Animate Dead gains "enchant creature put onto the
        // battlefield with this Aura".
        AbilityKind::Spell => !ability.targets().is_empty(),
        AbilityKind::Mana => {
            crate::table::is_simple(ability)
                || crate::table::is_granted_with_mana_price(ability)
                || crate::table::is_granted_with_life_price(ability)
                || crate::table::is_restricted_grant(ability)
                || crate::table::is_granted_consumed(ability)
        }
        AbilityKind::Triggered => granted_kind(ability).is_some(),
        // Riot, and any other "you may have this enter with an additional counter", is found
        // among the abilities the entering permanent would have on the battlefield (see
        // CR 614.12). An untap replaced by removing a counter is read of each tapped permanent in
        // its controller's untap step.
        AbilityKind::Replacement => {
            replaces_own_damage(ability)
                || ability.removes_to_untap().is_some()
                || ability.replacement().is_some_and(|r| {
                    matches!(
                        (r.replaces, r.rewrite),
                        (Replaced::ThisEnters, Rewrite::MayAddCounter { .. })
                    )
                })
        }
        AbilityKind::ManaChange => false,
    }
}

/// Whether `ability` replaces or prevents damage that the permanent with it would deal or be
/// dealt, under no condition of its own, as "Prevent all damage that would be dealt to this
/// creature." does. When another object grants it to a permanent, it is that permanent's own
/// ability (see [CR 113.10]): "An effect that adds an ability will state that the object “gains”
/// or “has” that ability, or similar." The rules find it among the abilities the permanent has
/// (`vellum_rules`' `replacement`). One about other damage is refused.
///
/// [CR 113.10]: https://yawgatog.com/resources/magic-rules/#R11310
pub fn replaces_own_damage(ability: &Ability) -> bool {
    ability.kind() == AbilityKind::Replacement
        && ability.condition().is_none()
        && ability.replacement().is_some_and(|r| {
            matches!(
                r.replaces,
                Replaced::DamageToThis | Replaced::NoncombatDamageToThis
            ) || matches!(r.replaces, Replaced::Damage(matching)
                    if matching.source == Filter::OneOf(&Objects::This)
                        || matching.to == Some(Recipients::Permanents(Objects::This)))
        })
}

/// Whether `ability` is a static ability that changes a rule for players and says nothing more, as
/// "You can't lose the game" and "You may look at the top card of your library any time." do. When
/// another object grants it to a permanent, the layers read it of that permanent once they have
/// settled who controls it (`vellum_rules`' `continuous::layers::player_rules`), so "you" is the
/// permanent's controller (see [CR 109.5]): "The words “you” and “your” on an object refer to the
/// object’s controller". One with a condition is refused.
///
/// [CR 109.5]: https://yawgatog.com/resources/magic-rules/#R1095
pub fn changes_player_rules(ability: &Ability) -> bool {
    ability.kind() == AbilityKind::Static
        && ability.rule().is_some_and(|rule| {
            matches!(
                rule.what,
                Governed::Player(_) | Governed::PlayerProtection(_)
            ) && matches!(
                rule.players,
                Players::You | Players::EachOpponent | Players::EachPlayer
            ) && rule.when == When::AsUsual
        })
        && ability.condition().is_none()
        && ability.designation() == Designation::None
        && ability.layer().is_none()
        && ability.replacement().is_none()
}

/// Whether `ability` is a static ability that adds a fixed amount to what the spells that target the
/// permanent with it cost, or takes one off, as "Spells your opponents cast that target this
/// permanent cost {1} more to cast." does. When another object grants it to a permanent, each
/// instance the permanent has changes the cost on its own (see [CR 113.2c]): "If an object has
/// multiple instances of the same ability, each instance functions independently." The rules find
/// it among the abilities granted to each permanent (`vellum_rules`' `continuous::spell_cost`), and read "you"
/// for that permanent's controller. One that reads anything else of the spell or its maker, or has
/// a condition, is refused.
///
/// [CR 113.2c]: https://yawgatog.com/resources/magic-rules/#R1132c
pub fn prices_spells_that_target_it(ability: &Ability) -> bool {
    ability.kind() == AbilityKind::Static
        && ability.rule().is_some_and(|rule| {
            matches!(
                rule.what,
                Governed::SpellCosts {
                    spells: Filter::Targets {
                        what: Recipients::Permanents(Objects::This),
                        ..
                    },
                    change: SpellCost::More(_) | SpellCost::Less(_) | SpellCost::Life(_),
                    nth: None,
                }
            ) && matches!(
                rule.players,
                Players::You | Players::EachOpponent | Players::EachPlayer
            )
        })
        && ability.zones() == ZoneSet::BATTLEFIELD
        && ability.condition().is_none()
        && ability.designation() == Designation::None
        && ability.layer().is_none()
        && ability.replacement().is_none()
}

/// Whether `ability` is a static ability that only changes a combat rule for the creature with
/// it, as "This creature attacks each combat if able." does, or keeps its permanent from being
/// sacrificed, becoming suspected or crewing, or gives its Aura umbra armor. The declarations of attackers and blockers, and whatever sacrifices or destroys a
/// permanent, read such a rule from the abilities the permanent has, granted ones among them (the rules'
/// `object_rules`).
fn rule_of_its_own(ability: &Ability) -> bool {
    let of_this = ability.rule().is_some_and(|rule| {
        rule.what.about() == Some(Objects::This)
            && RuleKind::of(rule).is_ok_and(|kind| {
                matches!(
                    kind,
                    RuleKind::CantBeSacrificed
                        | RuleKind::CantBeAttacked
                        | RuleKind::AttackersLimited
                        | RuleKind::CantBecomeSuspected
                        | RuleKind::CantCrew
                        | RuleKind::UmbraArmor
                ) || RuleKind::OF_A_CREATURE_IN_COMBAT.contains(&kind)
            })
    });
    of_this && ability.layer().is_none() && ability.replacement().is_none()
}
