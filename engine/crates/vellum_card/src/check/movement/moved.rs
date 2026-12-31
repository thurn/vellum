//! What the instructions before one may have moved, and what can still be read of it.

use super::super::{Checked, Malformed, Scope};
use super::moved_by;
use crate::cost::{Cost, CostAction, CostPart};
use crate::effect::{ChoiceEffect, Effect, Objects};

/// The objects named one at a time that the instructions before the one being read may have
/// moved: a target by its place, the ability's source, what that is attached to, what the
/// ability triggered on and what a delayed ability carries. A set named by what is in it ([`Objects::All`] and the like) is
/// read anew each time, and [`Objects::Those`] follows what moved. This also records whether
/// an earlier instruction may have filled the group that [`Objects::LookedAt`] reads, whether
/// one rolled a die and whether one may have sacrificed something.
#[derive(Clone, Copy)]
pub(in crate::check) struct Moved(u64);

impl Moved {
    pub(in crate::check) const NONE: Moved = Moved(0);
    const LOOKED: Moved = Moved(1 << 32);
    const ROLLED: Moved = Moved(1 << 33);
    pub(in crate::check) const SACRIFICED: Moved = Moved(1 << 34);
    const THIS: u64 = 1 << 31;
    const ATTACHED_TO: u64 = 1 << 30;
    const TRIGGERED_ON: u64 = 1 << 29;
    const CARRIED: u64 = 1 << 28;

    /// The bit of `objects`, if it is such a name. A target past the bits is not followed.
    const fn bit(objects: &Objects) -> u64 {
        match objects {
            Objects::Target(target) if target.index() < 28 => 1 << target.index(),
            Objects::This | Objects::ThisIn(_) => Moved::THIS,
            Objects::AttachedTo => Moved::ATTACHED_TO,
            Objects::TriggeredOn | Objects::TriggeredOnIn(_) | Objects::TriggeringSpellTarget => {
                Moved::TRIGGERED_ON
            }
            Objects::Carried | Objects::CarriedYouControl => Moved::CARRIED,
            Objects::And(one, other) => Moved::bit(one) | Moved::bit(other),
            Objects::AttachedToOf(inner) => Moved::bit(inner),
            Objects::Target(_)
            | Objects::CarriedPart(_)
            | Objects::Those
            | Objects::VoteLeaders
            | Objects::Each
            | Objects::LastOfThose
            | Objects::GotCounters
            | Objects::LookedAt
            | Objects::Granter
            | Objects::TriggeredDealer
            | Objects::Creator
            | Objects::Sacrificed
            | Objects::DestroyedBySpell
            | Objects::CounteredSources
            | Objects::SourcesToCounter
            | Objects::Tapped
            | Objects::CreatedThisWay
            | Objects::Milled
            | Objects::Discarded
            | Objects::DiscardedBy(_)
            | Objects::MovedForPlayer(_)
            | Objects::ExiledThisWay
            | Objects::ExiledForThisCost
            | Objects::PutIntoGraveyardThisWay
            | Objects::ExiledWithThis
            | Objects::LastExiledCreatureWithThis
            | Objects::ChosenPermanent
            | Objects::Pair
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
            | Objects::All { .. }
            | Objects::InZoneOf { .. }
            | Objects::CardsIn { .. }
            | Objects::Everywhere(_)
            | Objects::Paid(_)
            | Objects::Other(_) => 0,
        }
    }

    /// These and `objects`. A source that left is attached to nothing ([`Objects::AttachedTo`]).
    pub(in crate::check) const fn with(self, objects: &Objects) -> Moved {
        let attached = match objects {
            Objects::And(one, other) => return self.with(one).with(other),
            Objects::This => Moved::ATTACHED_TO,
            Objects::Target(_)
            | Objects::AttachedTo
            | Objects::AttachedToOf(_)
            | Objects::Those
            | Objects::VoteLeaders
            | Objects::Each
            | Objects::LastOfThose
            | Objects::GotCounters
            | Objects::LookedAt
            | Objects::Sacrificed
            | Objects::DestroyedBySpell
            | Objects::CounteredSources
            | Objects::SourcesToCounter
            | Objects::Tapped
            | Objects::CreatedThisWay
            | Objects::Milled
            | Objects::Discarded
            | Objects::DiscardedBy(_)
            | Objects::MovedForPlayer(_)
            | Objects::ExiledThisWay
            | Objects::ExiledForThisCost
            | Objects::PutIntoGraveyardThisWay
            | Objects::TriggeredOn
            | Objects::TriggeredOnIn(_)
            | Objects::TriggeringSpellTarget
            | Objects::TriggeredDealer
            | Objects::ThisIn(_)
            | Objects::Granter
            | Objects::Creator
            | Objects::ExiledWithThis
            | Objects::LastExiledCreatureWithThis
            | Objects::ChosenPermanent
            | Objects::Pair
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
            | Objects::Paid(_)
            | Objects::Other(_) => 0,
        };
        Moved(self.0 | Moved::bit(objects) | attached)
    }

    /// What either of two ways through an effect may have moved.
    pub(in crate::check) const fn or(self, other: Moved) -> Moved {
        Moved(self.0 | other.0)
    }

    /// The references available after a single instruction and which of them it moved.
    pub(in crate::check) const fn after(self, effect: &Effect) -> Moved {
        // Revealing from the top of a library shows cards that "the rest" then reads, as does
        // revealing until a card that leaves them there.
        if matches!(
            effect,
            Effect::LookAt { .. }
                | Effect::Reveal(Objects::LibraryTop { .. })
                | Effect::RevealUntil { then: None, .. }
        ) {
            return self.or(Moved::LOOKED);
        }
        // One die leaves its result for `Amount::DieResult`.
        if matches!(effect, Effect::RollDie(crate::Roll { dice: None, .. })) {
            return self.or(Moved::ROLLED);
        }
        match moved_by(effect) {
            Some(objects) => self.with(objects),
            None => self,
        }
    }

    pub(in crate::check) const fn has(self, objects: &Objects) -> bool {
        self.0 & Moved::bit(objects) != 0
    }

    pub(in crate::check) const fn has_rolled(self) -> bool {
        self.0 & Moved::ROLLED.0 != 0
    }

    pub(in crate::check) const fn has_looked(self) -> bool {
        self.0 & Moved::LOOKED.0 != 0
    }

    pub(in crate::check) const fn has_sacrificed(self) -> bool {
        self.0 & Moved::SACRIFICED.0 != 0
    }
}

/// Whether this instruction, apart from any inside it, may sacrifice something that
/// [`Objects::Sacrificed`] then names. A cost paid to stop an [`Effect::Unless`] keeps nothing
/// of what it sacrificed, except one of permanents with a total power.
pub(in crate::check) const fn may_sacrifice(effect: &Effect) -> bool {
    if let Effect::MayPay { cost, .. } | Effect::MayPayAnyTimes { cost, .. } = effect {
        return sacrifices(cost);
    }
    if let Effect::Unless { cost, .. } = effect {
        return cost.sacrifices_total_power().is_some();
    }
    matches!(
        effect,
        Effect::Sacrifice(_)
            | Effect::SacrificeChosen { .. }
            | Effect::Keep(_)
            | Effect::Keyword(crate::KeywordEffect::Champion { .. })
            | Effect::Choice(
                ChoiceEffect::SeparatePermanentsRandom { .. }
                    | ChoiceEffect::SacrificeByFilters { .. }
                    | ChoiceEffect::SacrificeInChosenOrder { .. }
                    | ChoiceEffect::ChooseByTypeSacrificeRest { .. }
                    | ChoiceEffect::PayItsManaCostOrSacrifice { .. }
                    | ChoiceEffect::PayItsReducedManaCostOrSacrifice { .. }
                    | ChoiceEffect::DiscardOrSacrifice { .. }
                    | ChoiceEffect::UnlessSacrifices { .. }
                    | ChoiceEffect::SacrificeFromHitThenReveal
                    | ChoiceEffect::KeepSharingWithChosen
                    | ChoiceEffect::KeepAmountSacrificeRest { .. }
                    | ChoiceEffect::ChooseParty(_)
                    | ChoiceEffect::BalanceToFewest
                    | ChoiceEffect::Joint(crate::JointChoice::BalanceDiscardingFirst)
                    | ChoiceEffect::Counters(
                        crate::effect::CounterChoice::PutCounterSacrificeRest { .. }
                    )
            )
    )
}

/// Whether paying `cost` as an instruction resolves may sacrifice something.
#[allow(clippy::wildcard_enum_match_arm, reason = "only these parts sacrifice")]
const fn sacrifices(cost: &Cost) -> bool {
    let parts = cost.parts();
    let mut i = 0;
    while i < parts.len() {
        match parts[i] {
            CostPart::This(CostAction::Sacrifice) | CostPart::Chosen(CostAction::Sacrifice, _) => {
                return true;
            }
            CostPart::OneOf(ways) => {
                let mut way = 0;
                while way < ways.len() {
                    if sacrifices(&ways[way]) {
                        return true;
                    }
                    way += 1;
                }
            }
            _ => {}
        }
        i += 1;
    }
    false
}

impl Scope<'_> {
    /// Refuses [`Objects::Sacrificed`] where no instruction before can have sacrificed: it
    /// would name nothing, and every number of it would read as 0. A delayed or reflexive
    /// ability starts with nothing sacrificed: it is given [`Objects::Carried`].
    pub(in crate::check) const fn anything_sacrificed(self) -> Checked {
        if self.moved.has_sacrificed() {
            Ok(())
        } else {
            Err(Malformed::NothingSacrificed)
        }
    }

    /// Whether no instruction before has moved `objects`: what it was is then asked where it is.
    pub(in crate::check) const fn unmoved(self, objects: &Objects) -> Checked {
        if self.moved.has(objects) {
            Err(Malformed::LastKnown)
        } else {
            Ok(())
        }
    }

    /// Whether its controller, its owner and its numbers can be read: of a target they are
    /// kept through a move (`vellum_rules`' `Known`), and of anything else only while no
    /// instruction before has moved it. [`super::super::departed`] has the power and toughness of what
    /// the ability triggered on.
    pub(in crate::check) const fn kept(self, objects: &Objects) -> Checked {
        match objects {
            Objects::Target(_) => Ok(()),
            Objects::This
            | Objects::AttachedTo
            | Objects::AttachedToOf(_)
            | Objects::Those
            | Objects::VoteLeaders
            | Objects::Each
            | Objects::LastOfThose
            | Objects::GotCounters
            | Objects::LookedAt
            | Objects::Sacrificed
            | Objects::DestroyedBySpell
            | Objects::CounteredSources
            | Objects::SourcesToCounter
            | Objects::Tapped
            | Objects::CreatedThisWay
            | Objects::Milled
            | Objects::Discarded
            | Objects::DiscardedBy(_)
            | Objects::MovedForPlayer(_)
            | Objects::ExiledThisWay
            | Objects::ExiledForThisCost
            | Objects::PutIntoGraveyardThisWay
            | Objects::TriggeredOn
            | Objects::TriggeredOnIn(_)
            | Objects::TriggeringSpellTarget
            | Objects::TriggeredDealer
            | Objects::ThisIn(_)
            | Objects::Granter
            | Objects::Creator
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
            | Objects::Paid(_)
            | Objects::Other(_) => self.unmoved(objects),
        }
    }
}
