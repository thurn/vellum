//! Where a "spell that targets" filter ([`Filter::Targets`]) can be read: only where a reader
//! passes it the source, which it compares the spell's targets with.

use crate::ability::Ability;
use crate::effect::{Objects, Players, Recipients};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::trigger::{Subject, TriggerEvent};

use super::{Checked, Malformed, Scope};

impl Scope<'_> {
    /// Checks `filter` where it is read of a spell being cast or on the stack, with its
    /// source passed to it: a spell target's filter or the spells of a rule that changes spell
    /// costs. A [`Filter::Targets`] is allowed here and nowhere [`Scope::filter`] is asked.
    pub(super) const fn spell_filter(self, filter: &Filter) -> Checked {
        match filter {
            Filter::Targets { what, .. } => what_read(what),
            Filter::Not(inner) => self.spell_filter(inner),
            Filter::All(filters) | Filter::AnyOf(filters) if filter.reads_spell_targets() => {
                if filter.chosen_values() > 0 {
                    return Err(Malformed::ChosenValues);
                }
                if filter.stat_values() > 1 {
                    return Err(Malformed::TwoStatValues);
                }
                let mut i = 0;
                while i < filters.len() {
                    if let Err(malformed) = self.spell_filter(&filters[i]) {
                        return Err(malformed);
                    }
                    i += 1;
                }
                Ok(())
            }
            Filter::All(_)
            | Filter::AnyOf(_)
            | Filter::Any
            | Filter::Types(_)
            | Filter::Supertypes(_)
            | Filter::SubtypeWord(_)
            | Filter::ColorWords(_)
            | Filter::Colorless
            | Filter::SharesColorWithThis
            | Filter::Colored
            | Filter::Whose(_)
            | Filter::Owned(_)
            | Filter::OwnedByController
            | Filter::Tapped
            | Filter::Attacking
            | Filter::AttackingYouOrYourPlaneswalkers
            | Filter::Unblocked
            | Filter::Blocking
            | Filter::Blocked
            | Filter::EnteredThisTurn
            | Filter::PutIntoGraveyardThisTurn
            | Filter::DealtDamageThisTurn
            | Filter::HasDealtDamage
            | Filter::AttackedThisTurn
            | Filter::WithCounter(_)
            | Filter::Token
            | Filter::Commander
            | Filter::Named(_)
            | Filter::SameNameAs(_)
            | Filter::AttachedTo(_)
            | Filter::OneOf(_)
            | Filter::Chosen(_)
            | Filter::Stat { .. }
            | Filter::ManaCostIs(_)
            | Filter::ManaCostHasX
            | Filter::Keywords(_)
            | Filter::HasWarp
            | Filter::Warped
            | Filter::Renowned
            | Filter::GreatestOfController(..)
            | Filter::Unpaired
            | Filter::RingBearer(_)
            | Filter::FaceDown
            | Filter::Saddled
            | Filter::HasFlashback
            | Filter::Modal
            | Filter::CrewedByThisThisTurn
            | Filter::CrewedOrSaddledThisThisTurn
            | Filter::DealtDamageByThisThisTurn
            | Filter::Modified
            | Filter::Equipped
            | Filter::Enchanted { .. }
            | Filter::EnchantedByYou
            | Filter::Multicolored
            | Filter::SharesCreatureTypeWithThis
            | Filter::InZone(_) => self.filter(filter),
        }
    }
}

/// Whether a triggered ability's subject asks what a spell targets only where its matcher
/// passes the source: as the subject of a cast trigger, "whenever you cast a spell that
/// targets this creature".
pub(super) const fn trigger_subject(ability: &Ability) -> Checked {
    let Some(trigger) = ability.trigger() else {
        return Ok(());
    };
    let filter = match trigger.subject {
        Subject::A(filter) | Subject::Another(filter) | Subject::ThisOr(filter) => filter,
        Subject::This
        | Subject::AttachedTo
        | Subject::AttackingYouOrYourPlaneswalkers
        | Subject::Carried(_) => return Ok(()),
    };
    // Only the matcher of declared attackers passes the source that crewed.
    if filter.reads_crewed_by()
        && !matches!(
            (trigger.event, trigger.subject, trigger.delayed),
            (
                TriggerEvent::Attacks,
                Subject::A(_) | Subject::Another(_),
                false
            )
        )
    {
        return Err(Malformed::NotYet(
            "a Vehicle crewed by this in a trigger other than \"attacks\"",
        ));
    }
    if filter.reads_mounted_by() {
        return Err(Malformed::NotYet(
            "what crewed or saddled this in a trigger's subject",
        ));
    }
    // Only the matcher of a permanent about to die passes the source that dealt the damage, as
    // X, so nothing else in the filter may read X.
    if filter.reads_damaged_by()
        && (!matches!(
            (trigger.event, trigger.subject),
            (TriggerEvent::Dies, Subject::A(_) | Subject::Another(_))
        ) || trigger.delayed
            || trigger.batched
            || filter.chosen_values() > 0
            || filter.stat_values() > 0
            || filter.reads_spell_targets())
    {
        return Err(Malformed::NotYet(
            "a creature dealt damage by this in a trigger other than \"dies\"",
        ));
    }
    if !filter.reads_spell_targets() {
        return Ok(());
    }
    let cast = matches!(
        trigger.event,
        TriggerEvent::Casts
            | TriggerEvent::CastsFrom(_)
            | TriggerEvent::PlaysFrom { lands: false, .. }
    );
    if !cast || trigger.delayed || matches!(trigger.subject, Subject::ThisOr(_)) {
        return Err(Malformed::SpellTargets);
    }
    if filter.chosen_values() > 0 {
        return Err(Malformed::ChosenValues);
    }
    if filter.stat_values() > 1 {
        return Err(Malformed::TwoStatValues);
    }
    whats_read(&filter)
}

/// Whether each [`Filter::Targets`] in `filter` names what its evaluator reads.
const fn whats_read(filter: &Filter) -> Checked {
    match filter {
        Filter::Targets { what, .. } => what_read(what),
        Filter::Not(inner) => whats_read(inner),
        Filter::All(filters) | Filter::AnyOf(filters) => {
            let mut i = 0;
            while i < filters.len() {
                if let Err(malformed) = whats_read(&filters[i]) {
                    return Err(malformed);
                }
                i += 1;
            }
            Ok(())
        }
        Filter::Any
        | Filter::Types(_)
        | Filter::Supertypes(_)
        | Filter::SubtypeWord(_)
        | Filter::ColorWords(_)
        | Filter::Colorless
        | Filter::SharesColorWithThis
        | Filter::Colored
        | Filter::Whose(_)
        | Filter::Owned(_)
        | Filter::OwnedByController
        | Filter::Tapped
        | Filter::Attacking
        | Filter::AttackingYouOrYourPlaneswalkers
        | Filter::Unblocked
        | Filter::Blocking
        | Filter::Blocked
        | Filter::EnteredThisTurn
        | Filter::PutIntoGraveyardThisTurn
        | Filter::DealtDamageThisTurn
        | Filter::HasDealtDamage
        | Filter::AttackedThisTurn
        | Filter::WithCounter(_)
        | Filter::Token
        | Filter::Commander
        | Filter::Named(_)
        | Filter::SameNameAs(_)
        | Filter::AttachedTo(_)
        | Filter::OneOf(_)
        | Filter::Chosen(_)
        | Filter::Stat { .. }
        | Filter::ManaCostIs(_)
        | Filter::ManaCostHasX
        | Filter::Keywords(_)
        | Filter::HasWarp
        | Filter::Warped
        | Filter::Renowned
        | Filter::GreatestOfController(..)
        | Filter::Unpaired
        | Filter::RingBearer(_)
        | Filter::FaceDown
        | Filter::Saddled
        | Filter::HasFlashback
        | Filter::Modal
        | Filter::CrewedByThisThisTurn
        | Filter::CrewedOrSaddledThisThisTurn
        | Filter::DealtDamageByThisThisTurn
        | Filter::Modified
        | Filter::Equipped
        | Filter::Enchanted { .. }
        | Filter::EnchantedByYou
        | Filter::Multicolored
        | Filter::SharesCreatureTypeWithThis
        | Filter::InZone(_) => Ok(()),
    }
}

/// Whether the evaluator reads what a spell targets as `what` names it: this permanent,
/// permanents a filter accepts, you or an opponent. Permanents filtered so are read on the
/// battlefield, with no target or resolution of their own to name.
const fn what_read(what: &Recipients) -> Checked {
    match what {
        Recipients::Permanents(Objects::This)
        | Recipients::Players(Players::You | Players::EachOpponent) => Ok(()),
        Recipients::Permanents(Objects::All {
            zone: Zone::Battlefield,
            filter,
        }) if !filter.reads_spell_targets()
            && filter.stat_values() == 0
            && !filter.reads_chosen()
            && !filter.needs_a_resolution() =>
        {
            Ok(())
        }
        Recipients::Permanents(_)
        | Recipients::Players(_)
        | Recipients::Both(..)
        | Recipients::PlayersWho(..) => Err(Malformed::SpellTargets),
    }
}
