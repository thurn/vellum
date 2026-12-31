//! Possessive references to objects named by an effect or a trigger.

use super::super::{Ctx, acts, words};
use super::mentions_owner;
use crate::characteristics::Types;
use crate::effect::Objects;
use crate::filter::Filter;
use crate::trigger::{Subject, TriggerEvent};

impl Ctx {
    /// Whose they are: "its", "this creature's", "target creature's".
    pub(in crate::render) fn objects_possessive(&mut self, objects: Objects) -> String {
        let said = self.possessive_named(objects);
        self.naming(objects, said)
    }

    #[allow(clippy::too_many_lines, reason = "one arm per kind of objects")]
    fn possessive_named(&mut self, objects: Objects) -> String {
        if let Some(named) = self.possessive_by_kind(objects) {
            return named;
        }
        match objects {
            Objects::Those if self.revealed_card => "that card's".to_owned(),
            // "Instead exile it and put a number of +1/+1 counters equal to that creature's power on
            // this creature".
            Objects::Carried if let Some(what) = &self.carried_sacrificed => {
                format!("that {what}'s")
            }
            // "Less than or equal to the tapped creature's power".
            Objects::Carried if self.tapped_for_each => "the tapped creature's".to_owned(),
            Objects::Those if self.amassed => "the amassed Army's".to_owned(),
            Objects::Those => if self.plural { "their" } else { "its" }.to_owned(),
            Objects::TriggeredOn
                if self.trigger.is_some_and(|trigger| {
                    trigger.event.is_cast()
                        || matches!(
                            trigger.event,
                            TriggerEvent::CastsOrCopies
                                | TriggerEvent::Copies
                                | TriggerEvent::BecomesTargetOfSpell
                                | TriggerEvent::BecomesTargetOfSpellOf(_)
                        )
                }) =>
            {
                "that spell's".to_owned()
            }
            Objects::TriggeredOn
                if self.trigger.is_some_and(|trigger| {
                    matches!(trigger.event, TriggerEvent::BecomesTargetOfSpellOrAbility)
                }) =>
            {
                "that spell or ability's".to_owned()
            }
            // "That creature's controller loses 2 life": the opposing creature of a block, or
            // "another creature" that entered.
            Objects::TriggeredOn
                if self.trigger.is_some_and(|trigger| {
                    matches!(trigger.event, TriggerEvent::BlocksOrBecomesBlocked { .. })
                        || matches!(trigger.event, TriggerEvent::BecomesBlocked { by: Some(_) })
                            && !trigger.batched
                        || matches!(
                            (trigger.event, trigger.subject),
                            (TriggerEvent::Dies, Subject::A(filter)) if mentions_owner(filter)
                        )
                        || matches!(
                            (trigger.event, trigger.subject),
                            (
                                TriggerEvent::Enters | TriggerEvent::Dies,
                                Subject::Another(_) | Subject::ThisOr(_)
                            )
                        )
                        || matches!(
                            (trigger.event, trigger.subject),
                            (TriggerEvent::Enters, Subject::Another(Filter::Types(types)))
                                if types == Types::CREATURE
                        )
                }) =>
            {
                "that creature's".to_owned()
            }
            Objects::Paid(action) => format!("{}'s", self.paid_noun(action)),
            // "That Vehicle's": the Vehicle or Mount a creature crewed or saddled.
            Objects::TriggeredOn if let Some(its) = acts::act_possessive(self.trigger) => its,
            Objects::TriggeredOn if let Some(damaged) = self.damaged_possessive() => damaged,
            Objects::TriggeredDealer => format!("{}'s", self.damage_dealer()),
            Objects::TriggeredOn | Objects::TriggeredOnIn(_) | Objects::TriggeringSpellTarget => {
                "its".to_owned()
            }
            Objects::This if self.this_possessive_is_its() => "its".to_owned(),
            Objects::Target(n)
                if let Some((target, possessive)) = &self.named_condition_target
                    && n == *target =>
            {
                possessive.clone()
            }
            Objects::Target(n) => match self.target(n) {
                Some(phrase) => format!("{phrase}'s"),
                None if self.target_is_plural(n) => "their".to_owned(),
                None => "its".to_owned(),
            },
            Objects::Each => words::possessive(&self.objects(Objects::Each)),
            other @ (Objects::This
            | Objects::AttachedTo
            | Objects::LastOfThose
            | Objects::GotCounters
            | Objects::LookedAt
            | Objects::ThisIn(_)
            | Objects::Granter
            | Objects::Creator
            | Objects::AttachedToOf(_)
            | Objects::Sacrificed
            | Objects::DestroyedBySpell
            | Objects::CounteredSources
            | Objects::SourcesToCounter
            | Objects::Tapped
            | Objects::Milled
            | Objects::VoteLeaders
            | Objects::Discarded
            | Objects::DiscardedBy(_)
            | Objects::MovedForPlayer(_)
            | Objects::ExiledThisWay
            | Objects::ExiledForThisCost
            | Objects::CreatedThisWay
            | Objects::PutIntoGraveyardThisWay
            | Objects::ExiledWithThis
            | Objects::LastExiledCreatureWithThis
            | Objects::ChosenPermanent
            | Objects::Pair
            | Objects::And(..)
            | Objects::LibraryTop { .. }
            | Objects::LibraryBottom { .. }
            | Objects::AllButLibraryBottom { .. }
            | Objects::TopOfYourGraveyard(_)
            | Objects::GraveyardTop { .. }
            | Objects::GraveyardBottom(_)
            | Objects::Matching(..)
            | Objects::ExceptThose(_)
            | Objects::BandedWith(_)
            | Objects::BlockedEarlierBy(_)
            | Objects::BlockedThisTurnBy(_)
            | Objects::BlockedOrWasBlockedByThisTurn(_)
            | Objects::ExceptThoseOf(..)
            | Objects::PutOntoBattlefieldWithThis
            | Objects::AssimilatedWithThis
            | Objects::DiedThisTurnDamagedByThis
            | Objects::NotedByThisStill(_)
            | Objects::Convoked
            | Objects::WasAttachedToThis(_)
            | Objects::WasAttachedToTarget(..)
            | Objects::HostOfTarget(_)
            | Objects::OtherExiledWithThis
            | Objects::RevealedBy(_)
            | Objects::RevealedAsNamed
            | Objects::DrawnThisTurn(_)
            | Objects::Carried
            | Objects::CarriedPart(_)
            | Objects::CarriedYouControl
            | Objects::All { .. }
            | Objects::InZoneOf { .. }
            | Objects::CardsIn { .. }
            | Objects::Everywhere(_)
            | Objects::Other(_)) => super::super::words::possessive(&self.objects(other)),
        }
    }
}
