//! Which abilities the engine reads when another object grants them to a permanent.
//!
//! Implements: none. Says what the rules find among the abilities a permanent has.

use vellum_card::{
    Ability, AbilityKind, Designation, Governed, Objects, PlayerRules, Players, Replaced, Rewrite,
    Subject, TriggerEvent, When, ZoneSet,
};

use super::listens_to;
#[cfg(doc)]
use super::of;
use crate::event::EventKind;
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
/// replacement and rule masks. Three of those are read of the permanent instead: the choice of
/// an additional counter as it enters, a rule about itself that the rules read of the
/// permanent, and its controller's look at the top card of their library ([`is_look_at_top`]).
///
/// [CR 613.1f]: https://yawgatog.com/resources/magic-rules/#R6131f
pub fn read_when_granted(ability: &Ability) -> bool {
    match ability.kind() {
        AbilityKind::Activated => ability.works_where_its_kind_does(),
        AbilityKind::Static if ability.rule().is_some() => {
            rule_of_its_own(ability)
                || is_look_at_top(ability)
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
        // CR 614.12).
        AbilityKind::Replacement => ability.replacement().is_some_and(|r| {
            matches!(
                (r.replaces, r.rewrite),
                (Replaced::ThisEnters, Rewrite::MayAddCounter { .. })
            )
        }),
        AbilityKind::ManaChange => false,
    }
}

/// Whether `ability` is "You may look at the top card of your library any time." and nothing
/// more. When another object grants it to a permanent, the rules read it of that permanent
/// (`vellum_rules`' `library_top`), so "you" is the permanent's controller (see [CR 109.5]):
/// "The words “you” and “your” on an object refer to the object’s controller". No other rule
/// change about a player is read when granted: those are found through each face's own.
///
/// [CR 109.5]: https://yawgatog.com/resources/magic-rules/#R1095
pub fn is_look_at_top(ability: &Ability) -> bool {
    ability.kind() == AbilityKind::Static
        && ability.rule().is_some_and(|rule| {
            matches!(
                rule.what,
                Governed::Player(PlayerRules::LOOK_AT_TOP_OF_LIBRARY)
            ) && rule.players == Players::You
                && rule.when == When::AsUsual
        })
        && ability.condition().is_none()
        && ability.designation() == Designation::None
        && ability.layer().is_none()
        && ability.replacement().is_none()
}

/// The kind of event a triggered ability that another object grants to a permanent listens
/// to, if the engine matches it as a granted one (`vellum_rules`' `trigger`): one that works on
/// the battlefield and listens to an event matched against each permanent as the event happens
/// (see [CR 603.2]): "Whenever a game event or game state matches a triggered ability's trigger
/// event, that ability automatically triggers." Every matcher of such an event walks the rows
/// of the table of grants as well as the faces' own abilities (`vellum_rules`' `visit_kind`),
/// so an ability that an object gains (see [CR 113.2c]): "An object may also be granted
/// additional abilities by a spell or ability.") triggers as a printed one does.
///
/// A trigger that looks back in time, "dies", "leaves the battlefield" or "is sacrificed", is
/// matched against the permanents of the event just before they leave (see [CR 603.10a]),
/// while the table of grants still says what each was granted (`vellum_rules`'
/// `look_back_granted`). Of those, one about "one or more" of them is matched on a path of its
/// own that reads only a face's own abilities, and so is a sacrifice of anything but the
/// permanent with the ability, and exploit, which shares the sacrifice's kind: each is
/// refused. So are the abilities only an object's own rules text has (a state trigger, a
/// chapter ability, a Class level, a mutation, becoming monstrous), and a counter removed and
/// a card becoming plotted, which are matched in exile, where no grant applies. The kinds that other
/// paths raise (an act, a mana ability's tap, a batch of discards) are accepted, because each
/// of those paths walks the table of grants too.
///
/// [CR 113.2c]: https://yawgatog.com/resources/magic-rules/#R1132c
/// [CR 603.2]: https://yawgatog.com/resources/magic-rules/#R6032
/// [CR 603.10a]: https://yawgatog.com/resources/magic-rules/#R60310a
pub fn granted_kind(ability: &Ability) -> Option<EventKind> {
    let trigger = ability.trigger()?;
    if ability.zones() != ZoneSet::BATTLEFIELD {
        return None;
    }
    match listens_to(trigger, ability.zones()) {
        Ok(Some(
            kind @ (EventKind::Enters
            | EventKind::Attack
            | EventKind::Block
            | EventKind::Damage
            | EventKind::Step
            | EventKind::Tokens
            | EventKind::Cast
            | EventKind::Discard
            | EventKind::Draw
            | EventKind::Targeted
            | EventKind::TurnedFaceUp
            | EventKind::Blocked
            | EventKind::Acted
            | EventKind::DealtDamage
            | EventKind::Tapped
            | EventKind::Untapped
            | EventKind::LifeGained
            | EventKind::LifeLost
            | EventKind::PlayerLost
            | EventKind::CountersPut
            | EventKind::Crime
            | EventKind::SpellCopied
            | EventKind::Cycled
            | EventKind::CombatDamageBatch
            | EventKind::PutIntoGraveyard
            | EventKind::LeavesGraveyard
            | EventKind::PutIntoExile
            | EventKind::Transformed
            | EventKind::DoorUnlocked
            | EventKind::RingTempted
            | EventKind::DesignationTaken
            | EventKind::DealtTotal
            | EventKind::DiscardBatch
            | EventKind::TappedForMana
            | EventKind::ControlChanged
            | EventKind::BecomesAttached
            | EventKind::TappedTogether
            | EventKind::ExcessDamage
            | EventKind::UntappedInStep
            | EventKind::Played),
        )) => Some(kind),
        Ok(Some(kind @ (EventKind::Dies | EventKind::Leaves))) if !trigger.batched => Some(kind),
        Ok(Some(kind @ EventKind::Sacrificed))
            if trigger.event == TriggerEvent::Sacrifices
                && matches!(trigger.subject, Subject::This)
                && !trigger.batched =>
        {
            Some(kind)
        }
        Ok(
            Some(
                EventKind::Dies
                | EventKind::Leaves
                | EventKind::Sacrificed
                | EventKind::State
                | EventKind::Mutated
                | EventKind::Chapter
                | EventKind::ClassLevel
                | EventKind::BecomesMonstrous
                | EventKind::BecomesPlotted
                | EventKind::CountersRemoved,
            )
            | None,
        )
        | Err(_) => None,
    }
}

/// Whether `ability` is a static ability that only changes a combat rule for the creature with
/// it, as "This creature attacks each combat if able." does, or keeps its permanent from being
/// sacrificed, or gives its Aura umbra armor. The declarations of attackers and blockers, and whatever sacrifices or destroys a
/// permanent, read such a rule from the abilities the permanent has, granted ones among them (the rules'
/// `object_rules`).
fn rule_of_its_own(ability: &Ability) -> bool {
    let of_this = ability.rule().is_some_and(|rule| {
        rule.what.about() == Some(Objects::This)
            && RuleKind::of(rule).is_ok_and(|kind| {
                matches!(
                    kind,
                    RuleKind::CantBeSacrificed | RuleKind::CantBeAttacked | RuleKind::UmbraArmor
                ) || RuleKind::OF_A_CREATURE_IN_COMBAT.contains(&kind)
            })
    });
    of_this && ability.layer().is_none() && ability.replacement().is_none()
}
