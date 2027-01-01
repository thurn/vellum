//! Converting an [`Event`] into a [`MatchedEvent`] for trigger matching.
//!
//! Implements: none. Classifies events for trigger matching.

use vellum_card::Zone;

use super::{Event, MatchedEvent};
use crate::event::{DoorChange, Reason};
use crate::layout::{Layout, Number as _};

impl<L: Layout> Event<L> {
    /// Classifies this event for trigger matching, returning `None` if no trigger listens to it.
    ///
    /// A card discarded into a graveyard is classified as [`MatchedEvent::Discard`] here and is
    /// also matched as [`MatchedEvent::PutIntoGraveyard`] via [`Self::as_put_into_graveyard`]. A
    /// card leaving a graveyard is matched before it moves, not through this method.
    #[inline]
    pub fn matched(&self) -> Option<MatchedEvent<L>> {
        Some(match self {
            &Event::ZoneChange {
                object,
                to: Zone::Battlefield,
                from,
                reason,
                multiplicity,
                ..
            } => MatchedEvent::Enters {
                from,
                object,
                reason,
                multiplicity,
            },
            &Event::ZoneChange {
                object,
                reason: Reason::Discard | Reason::RandomDiscard,
                multiplicity,
                ..
            } => MatchedEvent::Discard {
                object,
                multiplicity,
            },
            &Event::ZoneChange {
                object,
                from,
                to: Zone::Graveyard,
                multiplicity,
                ..
            } => MatchedEvent::PutIntoGraveyard {
                object,
                from,
                multiplicity,
            },
            &Event::Attack { player, attackers } => MatchedEvent::Attack { player, attackers },
            &Event::Block { blocker, block, .. } => MatchedEvent::Block { blocker, block },
            &Event::Damage {
                source,
                to,
                amount,
                excess,
                combat,
                dealers,
            } => MatchedEvent::Damage {
                source,
                to,
                amount,
                excess,
                combat,
                dealers,
            },
            &Event::StepBegins { step, active, .. } => MatchedEvent::Step { step, active },
            &Event::TokensCreated { controller, tokens } => {
                MatchedEvent::Tokens { controller, tokens }
            }
            &Event::Cast {
                spell,
                controller,
                costs,
                from,
                replicates,
                ..
            } => MatchedEvent::Cast {
                spell,
                controller,
                costs,
                from,
                replicates,
            },
            &Event::Draw { player, cards } => MatchedEvent::Draw { player, cards },
            &Event::Targeted {
                object,
                controller,
                spell,
                place,
            } => MatchedEvent::Targeted {
                object,
                controller,
                spell,
                place,
            },
            &Event::Mutated { object, controller } => MatchedEvent::Mutated { object, controller },
            &Event::TurnedFaceUp { object, by } => MatchedEvent::TurnedFaceUp { object, by },
            &Event::Transformed { object } => MatchedEvent::Transformed { object },
            &Event::DoorChanged {
                object,
                player,
                door,
                change: change @ (DoorChange::Unlocked | DoorChange::FullyUnlocked),
            } => MatchedEvent::DoorUnlocked {
                object,
                player,
                door,
                fully: change == DoorChange::FullyUnlocked,
            },
            &Event::ClassLevel { object, level } => MatchedEvent::ClassLevel { object, level },
            &Event::BecomesMonstrous { object, count } => {
                MatchedEvent::BecomesMonstrous { object, count }
            }
            &Event::DesignationTaken {
                player,
                designation,
            } => MatchedEvent::DesignationTaken {
                player,
                designation,
            },
            &Event::CombatDamageBatch {
                controller,
                player,
                battle,
                sources,
            } => MatchedEvent::CombatDamageBatch {
                controller,
                player,
                battle,
                sources,
            },
            &Event::Blocked {
                attacker,
                blocker,
                first_for_attacker,
                first_for_blocker,
                block,
            } => MatchedEvent::Blocked {
                attacker,
                blocker,
                first_for_attacker,
                first_for_blocker,
                block,
            },
            &Event::Unblocked { attacker } => MatchedEvent::Unblocked { attacker },
            &Event::CountersRemoved {
                object,
                kind,
                amount,
                by,
            } => MatchedEvent::CountersRemoved {
                object,
                kind,
                amount,
                by,
            },
            &Event::Cycled { player, card, x } => MatchedEvent::Cycled { player, card, x },
            &Event::BecomesPlotted { card } => MatchedEvent::BecomesPlotted { card },
            &Event::Crime { player } => MatchedEvent::Crime { player },
            &Event::RingTempted { player, bearer } => MatchedEvent::RingTempted { player, bearer },
            &Event::SpellCopied { copy, controller } => MatchedEvent::Copied {
                spell: copy,
                controller,
                cast: false,
                copies: L::Count::ONE,
            },
            Event::DoorChanged {
                change: DoorChange::Locked,
                ..
            }
            | Event::ZoneChange { .. }
            | Event::DrawCard { .. }
            | Event::Scry { .. }
            | Event::Surveil { .. }
            | Event::TopOrBottom { .. }
            | Event::ValueChosen { .. }
            | Event::WordsChosen { .. }
            | Event::PileChosen { .. }
            | Event::PrizeClaimed { .. }
            | Event::DiceAssigned { .. }
            | Event::Voted { .. }
            | Event::JoinedPayment { .. }
            | Event::BlocksChanged { .. }
            | Event::PermanentAffected { .. }
            | Event::SpeedChanged { .. }
            | Event::Attached { .. }
            | Event::LibraryShuffled { .. }
            | Event::LibraryCardPlacedOnTop { .. }
            | Event::Reveal { .. }
            | Event::LookedAt(_)
            | Event::LifeGain { .. }
            | Event::LifeLoss { .. }
            | Event::CountersAdded { .. }
            | Event::PlayerCounters { .. }
            | Event::Tap { .. }
            | Event::Untap { .. }
            | Event::Mana { .. }
            | Event::ManaTapPayment { .. }
            | Event::ResolutionPayment { .. }
            | Event::AbilityFinished
            | Event::GameRestarted
            | Event::TokenStackSplit { .. }
            | Event::StackArrival { .. }
            | Event::StackDeparture { .. }
            | Event::Ability { .. }
            | Event::TurnPlanChanged(_)
            | Event::GainControl { .. }
            | Event::CoinFlip { .. }
            | Event::CoinFace { .. }
            | Event::DieRolled { .. }
            | Event::Lose { .. }
            | Event::LeftGame { .. }
            | Event::Win { .. } => return None,
        })
    }

    /// Classifies the events [`Self::matched`] returns `None` for that a trigger may still
    /// listen to ([`super::Listens::SECONDARY`]): a permanent tapping or untapping, a player gaining
    /// life, counters put on an object, a player getting counters, a player rolling a die and a player
    /// winning a coin flip. Out of line, as the trigger matcher asks it only in a game whose cards listen to one of those kinds.
    #[cold]
    pub fn matched_secondary(&self) -> Option<MatchedEvent<L>> {
        Some(match *self {
            Event::Tap { object, by } => MatchedEvent::Tapped { object, by },
            Event::Untap { object } => MatchedEvent::Untapped { object },
            Event::LifeGain { player, amount } => MatchedEvent::LifeGained {
                player,
                amount,
                events: L::Count::ONE,
                first: false,
                spell: None,
            },
            Event::LifeLoss { player, amount } => MatchedEvent::LifeLost { player, amount },
            // A payment adds nothing, and so is no event of getting counters.
            Event::PlayerCounters {
                player,
                kind,
                added,
                ..
            } if !added.is_zero() => MatchedEvent::CountersGotten {
                player,
                kind,
                amount: added,
            },
            Event::CountersAdded {
                object,
                kind,
                amount,
                by,
                ..
            } => MatchedEvent::CountersPut {
                object,
                kind,
                count: amount,
                by,
            },
            Event::CoinFlip {
                player,
                won,
                source,
            } => MatchedEvent::CoinFlip {
                player,
                won,
                source,
            },
            Event::DieRolled {
                player,
                sides,
                result,
                natural,
                source,
                leads,
                ..
            } => MatchedEvent::DieRolled {
                player,
                sides,
                result,
                natural,
                source,
                leads,
            },
            Event::ZoneChange { .. }
            | Event::Damage { .. }
            | Event::Draw { .. }
            | Event::DrawCard { .. }
            | Event::Scry { .. }
            | Event::Surveil { .. }
            | Event::TopOrBottom { .. }
            | Event::ValueChosen { .. }
            | Event::WordsChosen { .. }
            | Event::PileChosen { .. }
            | Event::PrizeClaimed { .. }
            | Event::DiceAssigned { .. }
            | Event::Voted { .. }
            | Event::JoinedPayment { .. }
            | Event::BlocksChanged { .. }
            | Event::PermanentAffected { .. }
            | Event::SpeedChanged { .. }
            | Event::Attached { .. }
            | Event::LibraryShuffled { .. }
            | Event::Reveal { .. }
            | Event::LookedAt(_)
            | Event::PlayerCounters { .. }
            | Event::CountersRemoved { .. }
            | Event::Mana { .. }
            | Event::ManaTapPayment { .. }
            | Event::ResolutionPayment { .. }
            | Event::AbilityFinished
            | Event::TokenStackSplit { .. }
            | Event::StackArrival { .. }
            | Event::StackDeparture { .. }
            | Event::TokensCreated { .. }
            | Event::Cast { .. }
            | Event::Ability { .. }
            | Event::Attack { .. }
            | Event::Block { .. }
            | Event::StepBegins { .. }
            | Event::TurnPlanChanged(_)
            | Event::GainControl { .. }
            | Event::CoinFace { .. }
            | Event::Lose { .. }
            | Event::LeftGame { .. }
            | Event::Targeted { .. }
            | Event::Win { .. }
            | Event::Mutated { .. }
            | Event::TurnedFaceUp { .. }
            | Event::Transformed { .. }
            | Event::DoorChanged { .. }
            | Event::ClassLevel { .. }
            | Event::BecomesMonstrous { .. }
            | Event::BecomesPlotted { .. }
            | Event::DesignationTaken { .. }
            | Event::CombatDamageBatch { .. }
            | Event::GameRestarted
            | Event::LibraryCardPlacedOnTop { .. }
            | Event::Blocked { .. }
            | Event::Unblocked { .. }
            | Event::Cycled { .. }
            | Event::Crime { .. }
            | Event::RingTempted { .. }
            | Event::SpellCopied { .. } => return None,
        })
    }

    /// A spell cast ([`Event::Cast`]) as [`MatchedEvent::Copied`] with `cast` set, for a
    /// trigger on a spell cast or copied, which [`Self::matched`] classified as
    /// [`MatchedEvent::Cast`] first.
    #[inline]
    pub const fn as_cast_or_copy(&self) -> Option<MatchedEvent<L>> {
        if let Event::Cast {
            spell, controller, ..
        } = *self
        {
            Some(MatchedEvent::Copied {
                spell,
                controller,
                cast: true,
                copies: L::Count::ONE,
            })
        } else {
            None
        }
    }

    /// A damage event as its recipient sees it, [`MatchedEvent::DealtDamage`], for the
    /// triggers [`Self::matched`] does not classify it for.
    #[inline]
    pub const fn as_dealt_damage(&self) -> Option<MatchedEvent<L>> {
        if let Event::Damage {
            source,
            to,
            amount,
            combat,
            dealers,
            ..
        } = *self
        {
            Some(MatchedEvent::DealtDamage {
                source,
                to,
                amount,
                combat,
                dealers,
            })
        } else {
            None
        }
    }

    /// Classifies a zone change into a graveyard as [`MatchedEvent::PutIntoGraveyard`], even when
    /// [`Self::matched`] classified it as [`MatchedEvent::Discard`] first.
    #[inline]
    pub const fn as_put_into_graveyard(&self) -> Option<MatchedEvent<L>> {
        if let Event::ZoneChange {
            object,
            from,
            to: Zone::Graveyard,
            multiplicity,
            ..
        } = *self
        {
            Some(MatchedEvent::PutIntoGraveyard {
                object,
                from,
                multiplicity,
            })
        } else {
            None
        }
    }
}
