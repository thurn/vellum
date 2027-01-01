//! Which objects the ability may name in this scope.

use super::super::{Checked, Malformed, Objects, Scope, TargetKind, Zone, both, trigger};

impl Scope<'_> {
    pub(in crate::check) const fn objects(self, objects: &Objects) -> Checked {
        match objects {
            Objects::This
            | Objects::ThisIn(_)
            | Objects::AttachedTo
            | Objects::ChosenPermanent
            | Objects::Pair
            | Objects::ExiledWithThis
            | Objects::LastExiledCreatureWithThis
            | Objects::PutOntoBattlefieldWithThis
            | Objects::AssimilatedWithThis
            | Objects::DiedThisTurnDamagedByThis
            | Objects::NotedByThisStill(_)
            | Objects::Convoked
            | Objects::WasAttachedToThis(_)
            | Objects::WasAttachedToTarget(..)
            | Objects::HostOfTarget(_)
            | Objects::OtherExiledWithThis
                if self.casting() =>
            {
                Err(Malformed::CastCondition)
            }
            // An activated ability keeps one object as it is activated: what gave it, or what
            // its cost took. A granted attack or damage trigger keeps what gave it (see CR 201.5a).
            Objects::Granter => {
                if (matches!(self.ability.kind(), crate::AbilityKind::Activated)
                    && !self.ability.names_paid())
                    || self.keeps_granter()
                {
                    Ok(())
                } else {
                    Err(Malformed::Granter)
                }
            }
            // A token's own characteristic-defining ability names what created it (see CR 201.5a).
            Objects::Creator => {
                if matches!(self.ability.kind(), crate::AbilityKind::Static) && !self.casting() {
                    Ok(())
                } else {
                    Err(Malformed::Creator)
                }
            }
            Objects::LookedAt if !self.moved.has_looked() => Err(Malformed::LookedAt),
            Objects::Sacrificed => self.anything_sacrificed(),
            Objects::This
            | Objects::ThisIn(_)
            | Objects::AttachedTo
            | Objects::Those
            | Objects::VoteLeaders
            | Objects::LastOfThose
            | Objects::GotCounters
            | Objects::LookedAt
            | Objects::DestroyedBySpell
            | Objects::CounteredSources
            | Objects::SourcesToCounter
            | Objects::Tapped
            | Objects::CreatedThisWay
            | Objects::Milled
            | Objects::Discarded
            | Objects::ExiledThisWay
            | Objects::ExiledForThisCost
            | Objects::PutIntoGraveyardThisWay
            | Objects::Paid(_)
            | Objects::ExiledWithThis
            | Objects::LastExiledCreatureWithThis
            | Objects::ChosenPermanent
            | Objects::Pair
            | Objects::PutOntoBattlefieldWithThis
            | Objects::AssimilatedWithThis
            | Objects::DiedThisTurnDamagedByThis
            | Objects::NotedByThisStill(_)
            | Objects::Convoked
            | Objects::RevealedAsNamed
            | Objects::WasAttachedToThis(_)
            | Objects::TopOfYourGraveyard(1..)
            | Objects::OtherExiledWithThis => Ok(()),
            Objects::TopOfYourGraveyard(0) => Err(Malformed::ZoneOf),
            Objects::WasAttachedToTarget(target, _) | Objects::HostOfTarget(target) => {
                self.objects(&Objects::Target(*target))
            }
            Objects::And(one, other) => both(self.objects(one), self.objects(other)),
            Objects::AttachedToOf(inner) => self.objects(inner),
            Objects::Each if self.for_an_object => Ok(()),
            Objects::Each => Err(Malformed::Each),
            // The creature that attacks or deals damage is "this creature" there, and the object the trigger
            // keeps is its granter.
            // Only a spell cast "that targets only" one permanent has one to name.
            Objects::TriggeringSpellTarget => match self.ability.trigger() {
                Some(trigger) if trigger.names_one_target() => Ok(()),
                _ => Err(Malformed::TriggeredOn),
            },
            // Only damage dealt to a permanent leaves the source to be named beside it.
            Objects::TriggeredDealer => match self.ability.trigger() {
                Some(trigger) if trigger.names_dealer() => Ok(()),
                _ => Err(Malformed::TriggeredOn),
            },
            Objects::TriggeredOn | Objects::TriggeredOnIn(_) if self.keeps_granter() => {
                Err(Malformed::TriggeredOn)
            }
            // "Whenever you discard one or more cards, ... one of them": every card discarded. A
            // group of cards leaves no room for a player, so only your own discards name them.
            Objects::TriggeredOn
                if matches!(self.ability.trigger(), Some(trigger)
                    if trigger.batched
                        && trigger.event.is_discard()
                        && matches!(trigger.whose, crate::Players::You)) =>
            {
                Ok(())
            }
            Objects::TriggeredOn | Objects::TriggeredOnIn(_) => match self.ability.trigger() {
                Some(trigger)
                    if trigger.batched
                        && matches!(
                            trigger.event,
                            crate::TriggerEvent::Discards
                                | crate::TriggerEvent::DiscardedByOpponent
                                | crate::TriggerEvent::BecomesTapped
                                | crate::TriggerEvent::Taps
                                | crate::TriggerEvent::DealtExcessNoncombatDamage
                                | crate::TriggerEvent::UntapsInUntapStep
                                | crate::TriggerEvent::DiesTotalingPower
                        )
                        // It is about every source of the damage.
                        || trigger.is_batched_by_source()
                        // It is about every permanent dealt the damage.
                        || trigger.event.damages_one_or_more()
                        // It is about all the players who lost life.
                        || matches!(
                            trigger.event,
                            crate::TriggerEvent::LosesExactLife(_)
                                | crate::TriggerEvent::OpponentsLostLifeTogether
                                | crate::TriggerEvent::CombatDamageToPlayersTogether(_)
                                | crate::TriggerEvent::OpponentsHitTogether
                        )
                        // It is about every creature on the other side of the block.
                        || matches!(
                            trigger.event,
                            crate::TriggerEvent::BlocksOrBecomesBlockedOnce
                        ) =>
                {
                    Err(Malformed::TriggeredOn)
                }
                // A delayed ability that waits for a step has no event object of its own: the
                // ability that creates it hands the object over (`Effect::Delay`), and it
                // reads it as [`Objects::Carried`].
                Some(trigger)
                    if trigger.delayed && matches!(trigger.event, crate::TriggerEvent::Step(_)) =>
                {
                    Err(Malformed::TriggeredOn)
                }
                Some(_) => Ok(()),
                // "Then that land deals 1 damage to that player": the permanent tapped for mana.
                None if self.ability.after_added_mana().is_some() => Ok(()),
                // "And that land gains indestructible": what would have been destroyed.
                None if self.ability.replaces_destroyed() => Ok(()),
                // "That shares a card type with the cycled card": the card whose cycling
                // ability caused the draw.
                None if matches!(objects, Objects::TriggeredOn)
                    && matches!(
                        self.ability.replacement(),
                        Some(crate::Replacement {
                            replaces: crate::Replaced::Draw(
                                _,
                                crate::Draws::FromCyclingOtherNonland
                            ),
                            ..
                        })
                    ) =>
                {
                    Ok(())
                }
                None => Err(Malformed::TriggeredOn),
            },
            Objects::Carried | Objects::CarriedYouControl | Objects::CarriedPart(_) => {
                trigger::carried(self.ability, objects)
            }
            Objects::Target(target) => match self.target(*target) {
                None | Some(TargetKind::Player) => Err(Malformed::Target),
                Some(_) => Ok(()),
            },
            Objects::All { filter, .. } => both(self.named_set(filter), self.set_filter(filter)),
            Objects::InZoneOf {
                zone,
                players,
                filter,
            } => match zone {
                Zone::Battlefield | Zone::Library | Zone::Hand | Zone::Graveyard => both(
                    self.players(players),
                    both(self.named_set(filter), self.sourced_filter(filter)),
                ),
                Zone::Exile
                | Zone::Stack
                | Zone::Nowhere
                | Zone::Merged
                | Zone::Outside
                | Zone::Ante
                | Zone::Command => Err(Malformed::ZoneOf),
            },
            Objects::CardsIn { players, .. }
            | Objects::DrawnThisTurn(players)
            | Objects::AllButLibraryBottom { players, .. }
            | Objects::RevealedBy(players)
            | Objects::DiscardedBy(players)
            | Objects::MovedForPlayer(players)
            | Objects::GraveyardBottom(players) => self.players(players),
            Objects::GraveyardTop { players, filter } => both(
                self.players(players),
                both(self.named_set(filter), self.sourced_filter(filter)),
            ),
            Objects::LibraryTop { players, count } | Objects::LibraryBottom { players, count } => {
                both(self.players(players), self.amount(count))
            }
            Objects::Everywhere(_) => Err(Malformed::Everywhere),
            Objects::Other(objects)
            | Objects::ExceptThose(objects)
            | Objects::BandedWith(objects)
            | Objects::BlockedEarlierBy(objects)
            | Objects::BlockedOrWasBlockedByThisTurn(objects)
            | Objects::BlockedThisTurnBy(objects) => self.objects(objects),
            Objects::ExceptThoseOf(objects, players) => match self.objects(objects) {
                Ok(()) => self.players(players),
                refused => refused,
            },
            Objects::Matching(objects, filter) => both(
                self.objects(objects),
                both(self.named_set(filter), self.set_filter(filter)),
            ),
        }
    }
}
