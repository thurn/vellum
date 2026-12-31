//! Which abilities the engine reads when another object grants them to a permanent.
//!
//! Implements: none. Says what the rules find among the abilities a permanent has.

use vellum_card::{
    Ability, AbilityKind, Amount, Designation, Filter, Governed, Objects, Players, Recipients,
    Replaced, Rewrite, When, Zone,
};

use super::granted_kind;
#[cfg(doc)]
use super::of;
use crate::event::ReplacementKind;
use crate::rule_changes::{RuleKind, bans_regenerating_a_group};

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
/// replacement and rule masks. Nine of those are read of the permanent instead: the choice of
/// an additional counter as it enters, a fixed number of counters it enters with
/// ([`super::enters_with_fixed_counters`]), a counter removed instead of untapping, a replacement of
/// damage by or to the permanent ([`replaces_own_damage`]), one of its being put into a graveyard
/// ([`replaces_own_death`]), one of its leaving the battlefield ([`replaces_own_leaving`]), one of its
/// controller's draws or of how others enter ([`replaces_another_event`]), a rule about itself that the rules
/// read of the permanent, and a rule about players ([`changes_player_rules`]).
///
/// [CR 613.1f]: https://yawgatog.com/resources/magic-rules/#R6131f
pub fn read_when_granted(ability: &Ability) -> bool {
    match ability.kind() {
        AbilityKind::Activated => ability.works_where_its_kind_does(),
        AbilityKind::Static if ability.rule().is_some() => {
            rule_of_its_own(ability)
                || taxes_targeting(ability)
                || reduces_your_costs(ability)
                || goads_a_group(ability)
                || bans_regeneration(ability)
                || changes_player_rules(ability)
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
        // "Bands with other" is read from the abilities a creature has as attackers are declared
        // and as combat damage is assigned. See CR 702.22c: "They may also declare that one or more
        // attacking [quality] creatures with “bands with other [quality]” and any number of other
        // attacking [quality] creatures are all in a band."
        AbilityKind::Static if ability.bands_with().is_some() => true,
        // Casting finds a sticker's permission to cast its own card from a graveyard among the
        // abilities that card was given ([`crate::State::card_grants`]).
        AbilityKind::Static if ability.cast_this_from_graveyard().is_some() => true,
        // Casting finds a permission for one spell each turn from its controller's graveyard among
        // the abilities the permanent has, too.
        AbilityKind::Static
            if ability.graveyard_cast_paying().is_some()
                || ability.graveyard_cast().is_some() && ability.graveyard_play().is_none() =>
        {
            true
        }
        AbilityKind::Static => {
            ability
                .layer()
                .is_some_and(|spec| !matches!(spec.affected, vellum_card::Objects::Everywhere(_)))
                && ability.replacement().is_none()
                // Only an ability of the permanent's own face outlasts it.
                && !ability.lingers()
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
        // Modular's counters, and any other fixed number that a permanent enters with, are read of
        // the grants it would have on the battlefield (see CR 614.12).
        //
        // Riot, and any other "you may have this enter with an additional counter", is found
        // among the abilities the entering permanent would have on the battlefield (see
        // CR 614.12). An untap replaced by removing a counter is read of each tapped permanent in
        // its controller's untap step.
        AbilityKind::Replacement => {
            replaces_for_itself(ability)
                || replaces_another_event(ability).is_some()
                || super::enters_with_fixed_counters(ability)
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

/// Whether `ability` is a replacement effect about the permanent with it that the rules find among
/// the abilities the permanent has when another object grants it: of damage
/// ([`replaces_own_damage`]), of its being put into a graveyard ([`replaces_own_death`]) or of its
/// leaving the battlefield ([`replaces_own_leaving`]).
pub fn replaces_for_itself(ability: &Ability) -> bool {
    replaces_own_damage(ability) || replaces_own_death(ability) || replaces_own_leaving(ability)
}

/// The kind of event that `ability`, under no condition of its own, replaces for the player who
/// controls the permanent with it, if the rules find such a replacement among the abilities that
/// another object grants the permanent: a card they would draw ("The first time you would draw a card
/// each turn, instead ..."), or how other permanents enter ("Other creatures you control enter with an
/// additional +1/+1 counter on them."). "You" is the controller of the permanent that has the ability
/// (see CR 109.5), and "other" is of that permanent.
pub fn replaces_another_event(ability: &Ability) -> Option<ReplacementKind> {
    if ability.kind() != AbilityKind::Replacement || ability.condition().is_some() {
        return None;
    }
    let replacement = ability.replacement()?;
    match (replacement.replaces, replacement.rewrite) {
        (Replaced::Draw(..), Rewrite::Instead) => Some(ReplacementKind::Draw),
        (
            Replaced::Enters {
                not_cast: false, ..
            },
            Rewrite::EntersWithCounters(_, Amount::Fixed(1..)),
        ) => Some(ReplacementKind::Counters),
        _ => None,
    }
}

/// Whether `ability`, under no condition of its own, exiles the permanent with it rather than let it
/// leave the battlefield for another zone ([`vellum_card::Replacement::THIS_LEAVES_EXILED`]).
pub fn replaces_own_leaving(ability: &Ability) -> bool {
    ability.kind() == AbilityKind::Replacement
        && ability.condition().is_none()
        && (ability.replacement()).is_some_and(|r| r.replaces == Replaced::ThisLeaves)
}

/// Whether `ability`, under no condition of its own, lets the controller of the permanent with it
/// put that permanent on top of its owner's library rather than into a graveyard
/// ([`Rewrite::MayToLibraryTop`]).
pub fn replaces_own_death(ability: &Ability) -> bool {
    ability.kind() == AbilityKind::Replacement
        && ability.condition().is_none()
        && ability.replacement().is_some_and(|r| {
            r.replaces == Replaced::ThisDies && r.rewrite == Rewrite::MayToLibraryTop
        })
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
/// "You can't lose the game", "You may look at the top card of your library any time.", "You may
/// play lands from your graveyard" and "You may play an additional land on each of your turns" do. When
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
                Governed::Player(_)
                    | Governed::PlayerProtection(_)
                    | Governed::ExtraLandPlays(_)
                    | Governed::PlayLandsFrom(Zone::Graveyard)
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

/// Whether `ability` is a static ability that only changes a combat rule for the creature with
/// it, as "This creature attacks each combat if able." or "This creature can't block." or "This creature can't attack unless defending player controls an Island." does, or keeps its permanent from being
/// sacrificed, becoming suspected, crewing or transforming, or gives its Aura umbra armor, or untaps
/// it during each other player's untap step, or keeps it tapped in its controller's. The declarations of attackers and blockers, the untap
/// step, and whatever sacrifices or destroys a permanent, read such a rule from the abilities the permanent has, granted ones among them (the rules'
/// `object_rules`).
pub(super) fn rule_of_its_own(ability: &Ability) -> bool {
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
                        | RuleKind::CantTransform
                        | RuleKind::UmbraArmor
                        | RuleKind::UntapsInOthersStep
                        | RuleKind::StaysTapped
                        | RuleKind::CantBlock
                        // A ban with a condition (see CR 508.1c): "effects that say a creature
                        // can't attack, or that it can't attack unless some condition is met".
                        | RuleKind::CantAttack
                ) || RuleKind::OF_A_CREATURE_IN_COMBAT.contains(&kind)
                    // "This creature can't attack its owner.": whom a creature can't attack is
                    // read of its own abilities too (see CR 508.1c).
                    || matches!(
                        rule.what,
                        Governed::AttackItsOwner(_) | Governed::AttackItsOwnerOrPlaneswalkers(_)
                    )
            })
    });
    of_this && ability.layer().is_none() && ability.replacement().is_none()
}

/// A granted reduction of what spells its controller casts cost, as "The first Dragon spell you
/// cast each turn costs {2} less to cast." Each permanent that has one applies it once, and the
/// spell cost reads it from the permanent's grants. See CR 601.2f: "The total cost is the mana cost
/// or alternative cost (as determined in rule 601.2b), plus all additional costs and cost
/// increases, and minus all cost reductions."
fn reduces_your_costs(ability: &Ability) -> bool {
    ability.condition().is_none()
        && ability.layer().is_none()
        && ability.replacement().is_none()
        && ability.rule().is_some_and(|rule| {
            matches!(
                rule.what,
                Governed::SpellCosts {
                    change: vellum_card::SpellCost::Less(_),
                    ..
                }
            ) && rule.when == When::AsUsual
                && rule.players == Players::You
        })
}

/// A granted tax on a spell targeting this permanent. Each instance applies once,
/// regardless of how many times the spell targets the permanent (see CR 601.2f).
fn taxes_targeting(ability: &Ability) -> bool {
    ability.condition().is_none()
        && ability.layer().is_none()
        && ability.replacement().is_none()
        && ability.rule().is_some_and(|rule| {
            matches!(
                rule.what,
                Governed::SpellCosts {
                    spells: Filter::Targets {
                        what: &Recipients::Permanents(Objects::This),
                        only: false
                    },
                    change: vellum_card::SpellCost::More(_),
                    nth: None
                }
            ) && rule.when == When::AsUsual
                && rule.players == Players::EachOpponent
        })
}

/// Whether `ability` is a static ability that only keeps the permanents a filter accepts from being
/// regenerated, as "Creatures dealt damage by this creature this turn can't be regenerated this turn."
/// does. A destruction reads the abilities each permanent has, granted ones among them (the rules'
/// `object_rules`).
fn bans_regeneration(ability: &Ability) -> bool {
    (ability.rule()).is_some_and(|rule| {
        bans_regenerating_a_group(rule) && RuleKind::of(rule) == Ok(RuleKind::CantBeRegenerated)
    }) && ability.layer().is_none()
        && ability.replacement().is_none()
}

/// Whether `ability` is a static ability that only goads the creatures a filter accepts, as "Other
/// creatures with the same name as this creature are goaded." does. [`crate::State::goaders_of`]
/// reads the abilities each permanent has, granted ones among them, and the permanent's controller
/// is who goads (see [CR 701.15b]).
///
/// [CR 701.15b]: https://yawgatog.com/resources/magic-rules/#R70115b
pub(super) fn goads_a_group(ability: &Ability) -> bool {
    (ability.rule()).is_some_and(|rule| {
        rule.what.group().is_some() && RuleKind::of(rule) == Ok(RuleKind::Goaded)
    }) && ability.condition().is_none()
        && ability.layer().is_none()
        && ability.replacement().is_none()
}
