//! Which effects may act on a whole stack of alike tokens at once.
//!
//! In the `Large` layout alike tokens share a slot. An effect that is not named here acts on one
//! token at a time, which is slower and right.

use crate::effect::{Arrival, Condition, Effect};
use crate::walk::Node;
use crate::{Amount, Filter, Objects, Players};

/// How an effect treats a stack of alike tokens ([`Effect::on_a_stack`]).
#[derive(Clone, Copy, Debug)]
pub enum OnAStack {
    /// It changes players, or creates tokens, and does the same whichever token of a stack is its
    /// source.
    SameForAnySource,
    /// It changes each of these permanents by itself, in a way that no other permanent enters into,
    /// so a stack changed once is each of its tokens changed.
    EachByItself(Objects),
    /// It takes these permanents off the battlefield. A stack that leaves at once is each token
    /// leaving, unless an ability tells permanents that leave together from ones that leave in turn.
    Removes(Objects),
    /// It is these effects in order.
    Steps(&'static [Effect]),
    /// It is one of these effects.
    Either {
        condition: Condition,
        then: &'static Effect,
        otherwise: Option<&'static Effect>,
    },
    /// Each token acts, or is acted on, by itself.
    OneTokenAtATime,
}

impl Effect {
    /// How this treats a stack of alike tokens. An effect is in one of the first arms because a
    /// test has a stack of three act on it both ways (`one_token_at_a_time` in
    /// `vellum_rules_tests`). A new effect belongs in the last arm until such a test exists.
    pub const fn on_a_stack(&self) -> OnAStack {
        match *self {
            Effect::GainLife { .. }
            | Effect::LoseLife { .. }
            | Effect::Draw { .. }
            | Effect::Mill { .. }
            | Effect::CreateTokens {
                arrival: Arrival::NONE,
                ..
            }
            // The copiable values of alike tokens are the same.
            | Effect::CreateCopies {
                of: Objects::This,
                arrival: &Arrival::NONE,
                ..
            } => OnAStack::SameForAnySource,
            Effect::Tap(objects)
            | Effect::Untap(objects)
            | Effect::AddCounters { objects, .. }
            | Effect::Modify { objects, .. } => OnAStack::EachByItself(objects),
            Effect::Destroy { objects, .. }
            | Effect::Exile(objects)
            | Effect::Airbend(objects)
            | Effect::Sacrifice(objects) => OnAStack::Removes(objects),
            Effect::Sequence(steps) => OnAStack::Steps(steps),
            Effect::If {
                condition,
                then,
                otherwise,
            } => OnAStack::Either {
                condition,
                then,
                otherwise,
            },
            Effect::May { .. }
            | Effect::Unless { .. }
            | Effect::UnlessAny { .. }
            | Effect::EachMayPay { .. }
            | Effect::CumulativeUpkeep
            | Effect::FirstWilling(..)
            | Effect::FirstToPay { .. }
            | Effect::ForEachPlayer { .. }
            | Effect::ForEachObject { .. }
            | Effect::ForEachTarget { .. }
            | Effect::ForEachColor(..)
            | Effect::WithSavedCount(..)
            | Effect::OneOf(..)
            | Effect::Repeat { .. }
            | Effect::Choose { .. }
            | Effect::ChooseCards { .. }
            | Effect::ChooseValue { .. }
            | Effect::Choice(..)
            | Effect::ChooseAtRandom(..)
            | Effect::ChooseRandomUpTo { .. }
            | Effect::ChooseFor(..)
            | Effect::LookAt { .. }
            | Effect::Counter(..)
            | Effect::CounterInto { .. }
            | Effect::CopySpell { .. }
            | Effect::Regenerate(..)
            | Effect::RegenerateThen(..)
            | Effect::RemoveAllDamage(..)
            | Effect::PhaseOut(..)
            | Effect::PhaseOutUntilThisLeaves { .. }
            | Effect::ExileUntil { .. }
            | Effect::Discover { .. }
            | Effect::ExileUntilThisLeaves(..)
            | Effect::ExileLinked(..)
            | Effect::SacrificeChosen { .. }
            | Effect::ReturnToHand(..)
            | Effect::PutIntoGraveyard(..)
            | Effect::ReturnToBattlefield(..)
            | Effect::PutOntoBattlefield(..)
            | Effect::PutOntoAttached { .. }
            | Effect::PutOntoAttachedToPlayer { .. }
            | Effect::ReturnTransformed { .. }
            | Effect::ReturnTransformedAttached(..)
            | Effect::Transform(..)
            | Effect::Meld(..)
            | Effect::MeldAttacking(..)
            | Effect::Flip(..)
            | Effect::BecomeBlocked(..)
            | Effect::ReturnFlipped(..)
            | Effect::ReturnWithLandsTapped(..)
            | Effect::TurnFaceUp(..)
            | Effect::TurnFaceDown(..)
            | Effect::Doors { .. }
            | Effect::Reveal(..)
            | Effect::RevealUntil { .. }
            | Effect::RevealUntilCounted { .. }
            | Effect::PutIntoLibrary { .. }
            | Effect::PutBack { .. }
            | Effect::PutAnyOnBottom { .. }
            | Effect::ShuffleInto { .. }
            | Effect::ShuffleTogether { .. }
            | Effect::Dig { .. }
            | Effect::Fateseal { .. }
            | Effect::Search { .. }
            | Effect::SearchZones { .. }
            | Effect::DrawUpTo { .. }
            | Effect::Discard { .. }
            | Effect::Scry { .. }
            | Effect::Surveil { .. }
            | Effect::Explore(..)
            | Effect::ManifestDread(..)
            | Effect::Amass { .. }
            | Effect::Assimilate(..)
            | Effect::Earthbend { .. }
            | Effect::FlipCoin(..)
            | Effect::Subgame
            | Effect::DealDamage { .. }
            | Effect::DealDamageToEach { .. }
            | Effect::DealDamageExcess { .. }
            | Effect::DealDamageUnpreventable { .. }
            | Effect::DealDamageUnstoppable { .. }
            | Effect::DealDamageFrom { .. }
            | Effect::DealDamageToThemselves(..)
            | Effect::DealDamageByEach(..)
            | Effect::DealDamageFromExcess { .. }
            | Effect::DealDamageSplit { .. }
            | Effect::DealDamageToPlayerOrPlaneswalker { .. }
            | Effect::DamageTargetAndCreatures { .. }
            | Effect::PreventDamage { .. }
            | Effect::NoteLifeTotal(..)
            | Effect::LinkPlayer(..)
            | Effect::LinkChosen
            | Effect::ForLinkedPlayer(..)
            | Effect::OwnersPut(..)
            | Effect::NoteLifeLost
            | Effect::GainLinkedLife
            | Effect::LoseLifeUnlessEach { .. }
            | Effect::SetLife { .. }
            | Effect::CreateTokens { .. }
            | Effect::CreateTokensTogether(..)
            | Effect::CreateTokensOfEach { .. }
            | Effect::CreateCopies { .. }
            | Effect::BecomeCopy { .. }
            | Effect::Mutate(..)
            | Effect::AddCounterOfChoice { .. }
            | Effect::AddRandomMissingCounter { .. }
            | Effect::AddCountersToBoth { .. }
            | Effect::AddCounterKinds { .. }
            | Effect::AddCountersUpTo { .. }
            | Effect::EntersWithAdditional { .. }
            | Effect::DistributeCounters { .. }
            | Effect::DistributeCountersBy { .. }
            | Effect::RemoveCounters { .. }
            | Effect::RemovePlayerCounters { .. }
            | Effect::RemoveAllCounters(..)
            | Effect::RemoveAllCountersFrom(..)
            | Effect::DoubleCounters { .. }
            | Effect::DoublePlayerCounters { .. }
            | Effect::MoveCounter { .. }
            | Effect::PutCountersOf { .. }
            | Effect::MoveOneOfEachMissingCounter { .. }
            | Effect::MoveSomeCounters { .. }
            | Effect::PutOneOfEachTriggeredCounterKind(..)
            | Effect::PutTriggeredCounters(..)
            | Effect::Monstrosity(..)
            | Effect::Mana(..)
            | Effect::ModifyByChoice(..)
            | Effect::ChangeText { .. }
            | Effect::ExchangeControl(..)
            | Effect::SacrificeAndReturn { .. }
            | Effect::ExchangeRulesText(..)
            | Effect::ExchangeLife { .. }
            | Effect::ExchangeLifeAndPower { .. }
            | Effect::ExchangeLifeAndToughness { .. }
            | Effect::ExchangeLifeBetween(..)
            | Effect::Attach { .. }
            | Effect::AttachToPlayer { .. }
            | Effect::EquipPlaneswalker(..)
            | Effect::ChangeRule { .. }
            | Effect::Goad(..)
            | Effect::ChangeMana { .. }
            | Effect::ReplaceDamage { .. }
            | Effect::ReplaceUntil { .. }
            | Effect::ReplaceNextDraw { .. }
            | Effect::GainGraveyardCast { .. }
            | Effect::GrantCardAbility(..)
            | Effect::PermitCast { .. }
            | Effect::PermitCastFreeFor { .. }
            | Effect::MayCast { .. }
            | Effect::MayCastUpTo { .. }
            | Effect::UntapUpTo { .. }
            | Effect::Delay { .. }
            | Effect::GrantTrigger { .. }
            | Effect::Reflexive { .. }
            | Effect::GetEmblem { .. }
            | Effect::TakeDesignation { .. }
            | Effect::VentureIntoUndercity { .. }
            | Effect::Venture { .. }
            | Effect::WinGame(..)
            | Effect::DrawGame
            | Effect::LoseGame(..)
            | Effect::ControlPlayer(..)
            | Effect::ControlPlayerBy { .. }
            | Effect::ExtraTurn(..)
            | Effect::AdditionalStep(..)
            | Effect::AdditionalStepPhases(..)
            | Effect::AdditionalPhases { .. }
            | Effect::PhasesAfterSecondMain(..)
            | Effect::EndTurn
            | Effect::ReverseTurnOrder
            | Effect::RestartGame { .. }
            | Effect::Wish { .. }
            | Effect::SetPrepared { .. }
            | Effect::DiscardCards(..)
            | Effect::DiscardUpTo { .. }
            | Effect::AddPlayerCounters { .. }
            | Effect::MayPayAnyCounters { .. }
            | Effect::MayPayAnyLife { .. }
            | Effect::MayPayUpTo { .. }
            | Effect::MayPayAnyTimes { .. }
            | Effect::MayPay { .. }
            | Effect::MayPayBoundedX { .. }
            | Effect::DiscardAtRandom { .. }
            | Effect::DiscardAnyNumberAtRandom { .. }
            | Effect::Shuffle { .. }
            | Effect::MarkAbilityUsed
            | Effect::Keep(..)
            | Effect::SkipNextUntap(..)
            | Effect::SwapTapped(..)
            | Effect::Keyword(..)
            | Effect::Proliferate
            | Effect::OnStack(..)
            | Effect::Fight(..)
            | Effect::MutualDamage { .. }
            | Effect::Adapt(..)
            | Effect::Unattach(..)
            | Effect::ReattachAura { .. }
            | Effect::ReattachEachToChosenOpponent(..)
            | Effect::ItBecomes(..)
            | Effect::ChangeSpeed { .. }
            | Effect::RingTempts(..)
            | Effect::RollDie(..)
            | Effect::RollAgain
            | Effect::CreateSizedTokens(..)
            | Effect::Bring(..)
            | Effect::CreateTokensWithCounters(..)
            | Effect::CreateTokensBlocking(..)
            | Effect::CreateTokensAttachedToPlayer { .. }
            | Effect::Manifest(..)
            | Effect::ExchangeZones(..)
            | Effect::ExiledInstead { .. }
            | Effect::Throw(..) => OnAStack::OneTokenAtATime,
        }
    }

    /// Whether carrying this out does the same whichever of several alike tokens is its source, so
    /// that an ability of a stack needs no token of its own to resolve for.
    pub fn is_same_for_any_source(&self) -> bool {
        match self.on_a_stack() {
            OnAStack::SameForAnySource => {
                // What it copies is the source, whose twins are alike.
                let copies = matches!(self, Effect::CreateCopies { .. });
                self.names_only(&|node| {
                    copies && matches!(node, Node::Objects(Objects::This)) || is_plain(node)
                })
            }
            OnAStack::Steps(steps) => steps.iter().all(Effect::is_same_for_any_source),
            OnAStack::Either {
                condition,
                then,
                otherwise,
            } => {
                let mut plain = true;
                condition.walk(&mut |node| plain &= is_plain(&node));
                plain
                    && then.is_same_for_any_source()
                    && otherwise.is_none_or(Effect::is_same_for_any_source)
            }
            OnAStack::EachByItself(_) | OnAStack::Removes(_) | OnAStack::OneTokenAtATime => false,
        }
    }

    /// Whether this, done once for [`Objects::Each`] of an [`Effect::ForEachObject`] while that is a
    /// whole stack of tokens, gives each token what a turn of its own would.
    pub fn acts_on_each_of_a_stack(&self) -> bool {
        match self.on_a_stack() {
            OnAStack::EachByItself(Objects::Each) => self
                .names_only(&|node| matches!(node, Node::Objects(Objects::Each)) || is_plain(node)),
            OnAStack::Steps(steps) => steps.iter().all(Effect::acts_on_each_of_a_stack),
            OnAStack::EachByItself(_)
            | OnAStack::SameForAnySource
            | OnAStack::Removes(_)
            | OnAStack::Either { .. }
            | OnAStack::OneTokenAtATime => false,
        }
    }

    /// Whether this only changes its own source ([`Objects::This`]), so that the abilities that a
    /// stack of tokens triggered at once may resolve together, for the whole stack.
    pub fn changes_only_its_source(&self) -> bool {
        match self.on_a_stack() {
            OnAStack::EachByItself(Objects::This) | OnAStack::Removes(Objects::This) => self
                .names_only(&|node| matches!(node, Node::Objects(Objects::This)) || is_plain(node)),
            OnAStack::Steps(steps) => {
                !steps.is_empty() && steps.iter().all(Effect::changes_only_its_source)
            }
            // "It gains haste until end of turn if it exploited that creature": the trigger carries
            // the answer, which is the same for every copy.
            OnAStack::Either {
                condition: Condition::ExploitedByThis,
                then,
                otherwise,
            } => {
                then.changes_only_its_source()
                    && otherwise.is_none_or(Effect::changes_only_its_source)
            }
            OnAStack::EachByItself(_)
            | OnAStack::Removes(_)
            | OnAStack::SameForAnySource
            | OnAStack::Either { .. }
            | OnAStack::OneTokenAtATime => false,
        }
    }

    /// Whether this takes a permanent off the battlefield ([`OnAStack::Removes`]).
    pub fn removes_a_permanent(&self) -> bool {
        self.any(&|effect| matches!(effect.on_a_stack(), OnAStack::Removes(_)))
    }

    /// Whether `accepts` holds for every expression this contains.
    fn names_only(&self, accepts: &dyn Fn(&Node<'_>) -> bool) -> bool {
        let mut only = true;
        self.walk(&mut |node| only &= accepts(&node));
        only
    }
}

/// Whether `node` is an expression that means the same to each of several alike tokens, and that
/// tapping one of them, putting counters on it or changing its power does not change. Anything else
/// is taken to tell them apart.
fn is_plain(node: &Node<'_>) -> bool {
    match node {
        Node::Filter(filter) => matches!(
            filter,
            Filter::Any
                | Filter::Types(_)
                | Filter::Supertypes(_)
                | Filter::SubtypeWord(..)
                | Filter::Whose(_)
                | Filter::Owned(_)
                | Filter::Token
                | Filter::Not(_)
                | Filter::All(_)
                | Filter::AnyOf(_)
        ),
        Node::Amount(amount) => matches!(
            amount,
            Amount::Fixed(_) | Amount::X | Amount::Carried | Amount::Count(_)
        ),
        Node::Condition(condition) => matches!(
            condition,
            Condition::Compare(..) | Condition::Not(_) | Condition::All(_) | Condition::Any(_)
        ),
        Node::Objects(objects) => matches!(objects, Objects::All { .. } | Objects::Target(_)),
        Node::Players(players) => matches!(
            players,
            Players::You
                | Players::EachOpponent
                | Players::EachPlayer
                | Players::Target(_)
                | Players::ThatPlayer
        ),
        Node::PlacedCounter(_) => true,
    }
}
