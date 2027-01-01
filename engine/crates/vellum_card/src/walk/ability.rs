//! Walking an [`Ability`] and the cost and continuous-effect parts it holds.

use crate::ability::{Ability, Behavior};
use crate::continuous::{ManaChange, Replaced, Rewrite};
use crate::counter::CounterKind;
use crate::effect::Objects;
use crate::filter::Filter;
use crate::ids::Zone;
use crate::trigger::Subject;

use super::filter_ix::FilterIx;
use super::{Node, Visit};

impl Ability {
    /// Whether a trigger needs its resolution count, even if the source leaves play.
    pub fn counts_resolutions(&self) -> bool {
        let mut counts = false;
        self.walk(&mut |node| {
            counts |= matches!(node, Node::Amount(crate::Amount::TimesResolvedThisTurn));
        });
        counts
    }

    /// Whether the ability says "each other" or "no other" of its source ([`Objects::Other`]), or
    /// "another target" of it.
    pub fn names_others_than_source(&self) -> bool {
        let mut names = self.targets().iter().any(|spec| spec.other);
        self.walk(&mut |node| names |= matches!(node, Node::Objects(Objects::Other(_))));
        names
    }

    /// Whether the ability says "another" or "each other" of what it triggered on, as "return
    /// another permanent you control" does.
    pub fn names_others_than_triggered_on(&self) -> bool {
        let mut names = false;
        self.filters(&mut |filter| names |= filter.is_other_than_triggered_on());
        names
    }

    /// Whether the ability names what it triggered on: "put a +1/+1 counter on that creature", or
    /// "each other creature" than that one.
    pub fn names_triggered_on(&self) -> bool {
        let mut names = false;
        self.walk(&mut |node| {
            names |= matches!(
                node,
                Node::Objects(Objects::TriggeredOn | Objects::TriggeredOnIn(_))
            );
        });
        names
    }

    /// Whether the ability reads the life its source's controller paid as it entered
    /// ([`PaidAmount::EntryLifePaid`]).
    pub fn reads_entry_life(&self) -> bool {
        let mut reads = false;
        self.walk(&mut |node| {
            reads |= matches!(
                node,
                Node::Amount(crate::Amount::Paid(crate::PaidAmount::EntryLifePaid(_)))
            );
        });
        reads
    }

    /// The most times that an instruction of the ability asks whether it was activated this turn
    /// ([`crate::Condition::ActivatedAtLeastThisTurn`]), or none if no instruction asks.
    pub fn counts_activations(&self) -> Option<u8> {
        let mut most = None;
        self.walk(&mut |node| {
            if let Node::Condition(&crate::Condition::ActivatedAtLeastThisTurn(n)) = node {
                most = most.max(Some(n));
            }
        });
        most
    }

    /// The place of `filter` among the ability's filters, if the ability has it and it says
    /// more than "a card" ([`Filter::Any`]).
    pub fn filter_index(&self, filter: Filter) -> Option<FilterIx> {
        if filter == Filter::Any {
            return None;
        }
        let (mut at, mut found) = (0u8, None);
        self.filters(&mut |each| {
            if found.is_none()
                && *each == filter
                && let Some(one_based) = at.checked_add(1).and_then(core::num::NonZeroU8::new)
                && one_based.get() < FilterIx::LOOKED_AT
            {
                found = Some(FilterIx(one_based));
            }
            at = at.saturating_add(1);
        });
        found
    }

    /// The filter at `ix` among the ability's filters ([`Ability::filter_index`]).
    pub fn filter_at(&self, ix: FilterIx) -> Option<Filter> {
        let target = ix.0.get() - 1;
        let (mut at, mut found) = (0u8, None);
        self.filters(&mut |each| {
            if at == target && found.is_none() {
                found = Some(*each);
            }
            at = at.saturating_add(1);
        });
        found
    }

    /// Calls `visit` with every filter of the ability ([`Ability::walk`]).
    pub fn filters(&self, visit: &mut dyn FnMut(&Filter)) {
        self.walk(&mut |node| {
            if let Node::Filter(filter) = node {
                visit(filter);
            }
        });
    }

    /// The amount a "where X is" ability calls X, if it counts its source's counters.
    #[must_use]
    pub fn counted_x(&self) -> Option<crate::Amount> {
        if !self.says_where_x() {
            return None;
        }
        let mut x = None;
        // An amount is visited before those it is made of, so the first match is all of X.
        self.walk(&mut |node| {
            if let Node::Amount(amount) = node
                && x.is_none()
            {
                let mut counts = false;
                amount.walk(&mut |part| {
                    counts |= matches!(
                        part,
                        Node::Amount(crate::Amount::Counters(crate::Objects::This, _))
                    );
                });
                x = counts.then_some(*amount);
            }
        });
        x
    }

    /// Calls `visit` with every filter, amount and condition of the ability: what it may
    /// target, what pays its cost, what triggers it, what it needs to be activated, its
    /// conditions, its continuous effect, what it replaces, the rule change it names, the
    /// amounts of what a mana ability makes and its effect data. A Rust body holds none
    /// anything can read.
    pub fn walk(&self, visit: Visit) {
        for spec in self.targets() {
            spec.walk(visit);
        }
        if let Some(amount) = self.cost_reduction() {
            amount.walk(visit);
        }
        if let Some(play) = self.graveyard_play() {
            play.spells.walk(visit);
            if let Some(lands) = self.graveyard_play_lands() {
                lands.walk(visit);
            }
        }
        if let Some((_, filter)) = self.target_reduction() {
            filter.walk(visit);
        }
        if let Some(reduction) = self.mana_reduction() {
            reduction.condition.walk(visit);
        }
        for part in self.cost().parts() {
            part.walk(visit);
        }
        if let crate::EachTurnSays::Among(cards) = self.graveyard_cast_says() {
            cards.walk(visit);
        }
        if let Some(terms) = self.graveyard_cast_terms() {
            terms.spells.walk(visit);
            for part in terms.parts {
                part.walk(visit);
            }
        }
        // What a mana ability makes: an amount a term counts, or a filter whose kinds it reads.
        for term in self.product() {
            if let crate::mana::Kinds::CouldProduce(filter)
            | crate::mana::Kinds::ColorsCouldProduce(filter)
            | crate::mana::Kinds::ColorsOfMatchingInGraveyard(filter)
            | crate::mana::Kinds::ColorsAmong(filter) = term.kinds
            {
                filter.walk(visit);
            }
            term.amount.walk(visit);
        }
        for trigger in self.trigger().into_iter().flat_map(crate::Trigger::events) {
            walk_event(trigger, visit);
        }
        let state = self.trigger().and_then(crate::Trigger::state_condition);
        for condition in self.condition().into_iter().chain(state) {
            condition.walk(visit);
        }
        if let Some(amount) = self.limit_amount() {
            amount.walk(visit);
        }
        if let Some(layer) = self.layer() {
            layer.walk(visit);
        }
        if let Some(change) = self.changes_mana() {
            for filter in change.filter().into_iter().chain(change.namesakes()) {
                filter.walk(visit);
            }
            if let Some(amount) = change.counted() {
                amount.walk(visit);
            }
            if let ManaChange::MayAddRestricted {
                instead: Some((filter, _)),
                ..
            } = change
            {
                filter.walk(visit);
            }
            if let Some(restriction) = change.spend() {
                restriction.walk(visit);
            }
        }
        match self.replacement().map(|r| &r.replaces) {
            Some(
                Replaced::Draw(players, _)
                | Replaced::DrawOfAny(players)
                | Replaced::DamageTo(players)
                | Replaced::Tokens { players, .. }
                | Replaced::Mill(players)
                | Replaced::GainLife(players)
                | Replaced::BeginExtraTurn(players)
                | Replaced::LosingGame(players)
                | Replaced::LoseLife(players)
                | Replaced::Proliferate(players)
                | Replaced::Surveil(players)
                | Replaced::Scry(players)
                | Replaced::SearchLibrary(players)
                | Replaced::CoinFlips { players, .. }
                | Replaced::VillainousChoice(players)
                | Replaced::CopySpell(players)
                | Replaced::RollDie(players),
            ) => {
                players.walk(visit);
            }
            Some(
                Replaced::PutInto(filter, _)
                | Replaced::PutIntoNotCycled(filter, _)
                | Replaced::Dies(filter)
                | Replaced::OtherDies(filter)
                | Replaced::Explore(filter)
                | Replaced::Connive(filter)
                | Replaced::AllLoyaltyFromDamage(filter)
                | Replaced::NextEnter(filter)
                | Replaced::DestroyedMatching(filter)
                | Replaced::UntapsInUntapStep(filter)
                | Replaced::Enters {
                    objects: filter, ..
                }
                | Replaced::EntersNotCastFromHand(filter)
                | Replaced::EntersPlayed(filter)
                | Replaced::EntersFromExile(filter),
            ) => {
                filter.walk(visit);
            }
            Some(Replaced::EntersFor { objects, players }) => {
                objects.walk(visit);
                players.walk(visit);
            }
            // The subtype is one the game numbers, as one a filter names is.
            Some(Replaced::TokensOfSubtype { players, subtype }) => {
                players.walk(visit);
                Filter::Subtype(*subtype).walk(visit);
            }
            Some(Replaced::Destroyed(objects)) => objects.walk(visit),
            Some(Replaced::TokensOfSubtypes(subtypes)) => {
                for &subtype in *subtypes {
                    Filter::Subtype(subtype).walk(visit);
                }
            }
            Some(Replaced::ModularCounters(filter)) => filter.walk(visit),
            Some(Replaced::Counters {
                objects,
                by,
                players,
                ..
            }) => {
                objects.walk(visit);
                for players in [by, players].into_iter().flatten() {
                    players.walk(visit);
                }
            }
            Some(Replaced::Damage(matching)) => {
                matching.source.walk(visit);
                match matching.to {
                    Some(crate::Recipients::Players(players)) => players.walk(visit),
                    Some(
                        crate::Recipients::Permanents(objects)
                        | crate::Recipients::AttackedBy(objects),
                    ) => objects.walk(visit),
                    Some(crate::Recipients::PlayersWho(players, condition)) => {
                        players.walk(visit);
                        condition.walk(visit);
                    }
                    Some(crate::Recipients::Both(players, objects)) => {
                        players.walk(visit);
                        objects.walk(visit);
                    }
                    Some(crate::Recipients::TargetAndCreatures(spec)) => {
                        crate::Players::Target(spec).walk(visit);
                        Objects::Target(spec).walk(visit);
                    }
                    Some(crate::Recipients::RandomOpponent) | None => {}
                }
            }
            Some(Replaced::ThisAttaches(to)) => to.walk(visit),
            Some(
                Replaced::None
                | Replaced::ThisEnters
                | Replaced::Learn
                | Replaced::Planeswalk
                | Replaced::GainLifeByOwnSpellOrAbility
                | Replaced::LifeReducedToZeroOrLess
                | Replaced::RadiationLoss
                | Replaced::ThisTransforms
                | Replaced::ThisTurnedFaceUp
                | Replaced::BeginStep(_)
                | Replaced::BeginTurn
                | Replaced::ThisUntapsInUntapStep
                | Replaced::DamageToThis
                | Replaced::NoncombatDamageToThis
                | Replaced::Discarded
                | Replaced::DiscardedByOpponent
                | Replaced::ControllerDiscardsByOpponent
                | Replaced::ControllerDiscardsByEffect
                | Replaced::ThisPutInto(_)
                | Replaced::ThisEntersUnpaid
                | Replaced::ThisDies
                | Replaced::ThisLeaves
                | Replaced::CounteredByYou,
            )
            | None => {}
        }
        if let Some(replacement) = self.replacement() {
            match &replacement.rewrite {
                Rewrite::EnterModified(changes) => {
                    for change in *changes {
                        change.walk(visit);
                    }
                }
                Rewrite::EntersWithCounters(kind, amount)
                | Rewrite::EntersWithCountersAs(kind, amount, _)
                | Rewrite::EntersWithCountersAnd(kind, amount, _)
                | Rewrite::EntersWithCountersAndAbility(kind, amount, _) => {
                    visit(Node::PlacedCounter(*kind));
                    amount.walk(visit);
                }
                Rewrite::EnterWithRolledCounters(roll) => {
                    visit(Node::PlacedCounter(crate::CounterKind::PlusOne));
                    roll.count.walk(visit);
                }
                Rewrite::LoseLifeAsEnters(amount)
                | Rewrite::PayLifeAsEntersUpTo(amount)
                | Rewrite::ExileSourceAndSetLife(amount)
                | Rewrite::PlusAmount(amount)
                | Rewrite::PreventCounted(amount)
                | Rewrite::PreventCountedPerSource(amount)
                | Rewrite::MayPreventCounted(amount)
                | Rewrite::AtLeast(amount) => amount.walk(visit),
                Rewrite::LookAtHand(players)
                | Rewrite::PreventAndMill(players)
                | Rewrite::PreventAndMillTimes { players, .. } => {
                    players.walk(visit);
                }
                Rewrite::NameFromHands(players, among) => {
                    players.walk(visit);
                    among.walk(visit);
                }
                // The creature types offered are among those the game numbers.
                Rewrite::Choose(crate::ChosenKind::CreatureType, Some(filter))
                | Rewrite::EnterAsCopy { of: filter, .. }
                | Rewrite::EnterAsCopyGaining { of: filter, .. }
                | Rewrite::EnterAsCopyThenGain { of: filter, .. }
                | Rewrite::EnterAsCopyWithCopiedCounters { of: filter, .. }
                | Rewrite::CopyOneExilePair { filter }
                | Rewrite::ChoosePermanent { among: filter, .. }
                | Rewrite::EntersAttachedToChosen(filter)
                | Rewrite::ExchangeRulesTextWithChosen(filter)
                | Rewrite::MayAttachTo(filter)
                | Rewrite::FirstTokensAsChosenCopies(filter)
                | Rewrite::EntersTappedUnlessRevealOrControl(filter)
                | Rewrite::EntersTappedUnlessReveal(filter)
                | Rewrite::ThenSacrifice(filter) => filter.walk(visit),
                Rewrite::PutCounterOnControlled { among, kind } => {
                    among.walk(visit);
                    visit(Node::PlacedCounter(*kind));
                }
                Rewrite::EnterAsCopyWithCounters { of, kind, count } => {
                    of.walk(visit);
                    visit(Node::PlacedCounter(*kind));
                    count.walk(visit);
                }
                Rewrite::EnterAsCopyWithCounter {
                    of,
                    counter,
                    if_copied,
                } => {
                    of.walk(visit);
                    visit(Node::PlacedCounter(*counter));
                    if_copied.walk(visit);
                }
                Rewrite::MayCreateCopiesOf(of)
                | Rewrite::BecomeCopyOf { of, .. }
                | Rewrite::WithEachCounterKindOn(of)
                | Rewrite::ChooseCard(of)
                | Rewrite::EnterAsCopyOf(of) => of.walk(visit),
                Rewrite::RevealOrControlCounter { filter, kind, .. } => {
                    visit(Node::PlacedCounter(*kind));
                    filter.walk(visit);
                }
                Rewrite::ForEach {
                    action: crate::EntryAction::DiscardForCounters(kinds),
                    filter,
                    ..
                } => {
                    for &kind in *kinds {
                        visit(Node::PlacedCounter(kind));
                    }
                    filter.walk(visit);
                }
                Rewrite::ForEach { filter, .. } => {
                    visit(Node::PlacedCounter(CounterKind::PlusOne));
                    filter.walk(visit);
                }
                Rewrite::Tribute(_) => visit(Node::PlacedCounter(CounterKind::PlusOne)),
                Rewrite::MayAddCounter { kind, .. }
                | Rewrite::PreventAndAddCounters(kind)
                | Rewrite::PreventAndAddCountersToDamaged(kind)
                | Rewrite::PreventAndPutCounter(kind)
                | Rewrite::CountersOnThisAndDamagedPlayerMills(kind)
                | Rewrite::AsCounters(kind)
                | Rewrite::AsCountersOnThis(kind)
                | Rewrite::PreventRemoveAndDistribute { give: kind, .. }
                // "Put it onto the battlefield with two +1/+1 counters on it instead".
                | Rewrite::ToZoneWithCounters(Zone::Battlefield, kind, _) => {
                    visit(Node::PlacedCounter(*kind));
                }
                Rewrite::EntersWithChosenCounters { kinds, count } => {
                    for &kind in *kinds {
                        visit(Node::PlacedCounter(kind));
                    }
                    count.walk(visit);
                }
                Rewrite::Sunburst => {
                    visit(Node::PlacedCounter(CounterKind::PlusOne));
                    visit(Node::PlacedCounter(CounterKind::Charge));
                }
                Rewrite::EntersWithChoiceOfCounters(kinds)
                | Rewrite::EntersWithCounterChoice { kinds, .. } => {
                    for &kind in *kinds {
                        visit(Node::PlacedCounter(kind));
                    }
                }
                Rewrite::None
                | Rewrite::ToZone(_)
                | Rewrite::ToZoneWithCounter(..)
                | Rewrite::ToZoneWithCounters(..)
                | Rewrite::ExileLinked
                | Rewrite::ExileThenTrigger(_)
                | Rewrite::ExileUntilNextEndStep(_)
                | Rewrite::EntersTapped
                | Rewrite::EntersTappedAndAttacking
                | Rewrite::EntersUntapped
                | Rewrite::EntersTappedUnlessFewLands(_)
                | Rewrite::EntersTappedUnlessYouControl(..)
                | Rewrite::EntersUnless { .. }
                | Rewrite::SacrificeAllFirst(_)
                | Rewrite::EntersAsFlippedForm(_)
                | Rewrite::EntersAsForm(_)
                | Rewrite::EntersTappedUnlessPayLife(_)
                | Rewrite::EnterTappedForCounters(..)
                | Rewrite::ReturnToBattlefield
                | Rewrite::MaySkipTurnToUntap
                | Rewrite::SkipExtraTurn
                | Rewrite::SplitOpponentDraw
                | Rewrite::DrawFromBottom
                | Rewrite::ExileAndTakeTurn
                | Rewrite::RemoveCounterToUntap(_)
                | Rewrite::RemoveAllCountersInsteadOfUntapping(_)
                | Rewrite::Instead
                | Rewrite::MaySkipStepForLife(_)
                | Rewrite::ToHandRevealedUnplayable
                | Rewrite::MayInstead
                | Rewrite::ToLibraryBottom
                | Rewrite::MayToLibraryTop
                | Rewrite::Also
                | Rewrite::Dredge(_)
                | Rewrite::Choose(..)
                | Rewrite::ChooseByOpponent(_)
                | Rewrite::ChooseOpponentSecretly
                | Rewrite::ChooseNamesWithOpponent { .. }
                | Rewrite::ChooseRandomNumber { .. }
                | Rewrite::ChooseSharedCardType(_)
                | Rewrite::ChooseKeywords { .. }
                | Rewrite::Multiply(_)
                | Rewrite::Plus(_)
                | Rewrite::OneThenChangeRule
                | Rewrite::PlusToken(_)
                | Rewrite::PlusTokenTo(..)
                | Rewrite::PlusTokenEach(_)
                | Rewrite::ReplaceWithTokens(_)
                | Rewrite::MayCreateInstead(_)
                | Rewrite::CreateInstead(_)
                | Rewrite::WinFlips
                | Rewrite::FlipTwoIgnoreOne
                | Rewrite::AdditionalVillainousChoice
                | Rewrite::ExtraSpellCopy
                | Rewrite::ExtraDieIgnoreLowest
                | Rewrite::ExtraDieChooseIgnored
                | Rewrite::AdjustDie { .. }
                | Rewrite::PaidRerollOnce(_)
                | Rewrite::EnterWithRolledBasePt { .. }
                | Rewrite::ExchangeDieWithBasePt { .. }
                | Rewrite::ExtraPlanarDie
                | Rewrite::AttachToChosenPlayer
                | Rewrite::ScryFirst(_)
                | Rewrite::ExploreTwice
                | Rewrite::DrawFirst(_)
                | Rewrite::NoteLifeTotal
                | Rewrite::PayLifeAsEnters
                | Rewrite::TransformAndSetLifeOrLose(_)
                | Rewrite::DrawInstead
                | Rewrite::LoseThatMuchLife
                | Rewrite::GainNoLife
                | Rewrite::GainThatMuchLife
                | Rewrite::EntersPrepared
                | Rewrite::EntersUnderChosenOpponent
                | Rewrite::EntersUnder(_)
                | Rewrite::BecomesDay
                | Rewrite::Compleated
                | Rewrite::OrderPlanarTopTwo
                | Rewrite::Madness
                | Rewrite::DealtTo(_)
                | Rewrite::DealtToItsController
                | Rewrite::RedirectNext { .. }
                | Rewrite::RedirectNextEvent { .. }
                | Rewrite::RedirectAllFrom { .. }
                | Rewrite::RedirectNextToController { .. }
                | Rewrite::RedirectAllToController
                | Rewrite::DealtToPlayer(_)
                | Rewrite::AlsoDealtToController
                | Rewrite::RemoveCountersInstead(_)
                | Rewrite::MayBeDealtToYou
                | Rewrite::SetDamage(_)
                | Rewrite::MultiplyNext { .. }
                | Rewrite::DestroyInsteadOnce
                | Rewrite::PreventAll
                | Rewrite::PreventAndBothDrawHalf
                | Rewrite::PreventAndSourceControllerDraws
                | Rewrite::PreventAndGiveToOpponent
                | Rewrite::Regenerate
                | Rewrite::PreventHalfRoundedUp
                | Rewrite::PreventAndExileTop
                | Rewrite::ExileGraveyardOrLose
                | Rewrite::PreventAndExileFromGraveyard
                | Rewrite::PreventAndGainLife
                | Rewrite::PreventAndCreateTokens(_)
                | Rewrite::PreventAndShuffleIntoLibrary
                | Rewrite::ExileAndMayPlayFree
                | Rewrite::LeaveOneLoyalty
                | Rewrite::Prevent(_)
                | Rewrite::PreventAllBut(_)
                | Rewrite::PreventAllIfAtMost(_)
                | Rewrite::AtMost(_)
                | Rewrite::DealtToSourceController
                | Rewrite::PreventAllIfSharesColor
                | Rewrite::CreateUnder(_)
                | Rewrite::HalveRoundedDown
                | Rewrite::PreventAndRemoveOneCounter(_)
                | Rewrite::PreventAlwaysAndRemoveOneCounter(_)
                | Rewrite::InsteadDamagedPlayerMills
                | Rewrite::InsteadDamagedPlayerExiles
                | Rewrite::InsteadSacrificePermanents
                | Rewrite::DealAndClearPriorDamage
                | Rewrite::DamageLifeFloor(_)
                | Rewrite::Minus(_)
                | Rewrite::SearchTop(_)
                | Rewrite::MayRevealToLibraryTop
                | Rewrite::EffectDiscardToTop
                | Rewrite::PreventAndRemoveCounters(..)
                | Rewrite::PreventAndRemoveUpTo(_)
| Rewrite::PreventOnePerCounterRemoved(_)
                | Rewrite::PreventRemoveAndCreateTokens(..)
                | Rewrite::PreventAndTrigger(_)
                | Rewrite::RevealAndPutOnBottom
                | Rewrite::RevealAndShuffleIntoLibrary
                | Rewrite::ShuffleIntoLibrary => {}
            }
        }
        let Ok(()) = self.try_for_each_rule(|rule| {
            rule.walk(visit);
            Ok::<(), core::convert::Infallible>(())
        });
        if let Some(filter) = &self.only_if_you_control() {
            filter.walk(visit);
        }
        if let Some(restriction) = self.spend() {
            restriction.walk(visit);
        }
        if let Behavior::Data(effect) = self.body() {
            effect.walk(visit);
        }
        if let Some(modal) = self.modes() {
            if let Some(part) = self.escalation_part() {
                part.walk(visit);
            }
            if let Some(extra) = modal.extra {
                extra.condition.walk(visit);
            }
            if let Some(amount) = modal.choose.up_to {
                amount.walk(visit);
            }
            if let Some(shared) = modal.shared {
                shared.walk(visit);
            }
            for mode in modal.modes {
                for spec in mode.targets {
                    spec.filter.walk(visit);
                }
                mode.effect.walk(visit);
            }
        }
    }
}

/// The filters that one event of a trigger reads.
fn walk_event(trigger: &crate::Trigger, visit: Visit) {
    if let Subject::A(filter) | Subject::Another(filter) | Subject::ThisOr(filter) =
        &trigger.subject
    {
        filter.walk(visit);
    }
    if let crate::TriggerEvent::ControlChanges { from }
    | crate::TriggerEvent::DamagePreventedTo(from) = trigger.event
    {
        from.walk(visit);
    }
    if let crate::TriggerEvent::AttacksWithOther(filter)
    | crate::TriggerEvent::AttacksWithAtLeast(_, filter)
    | crate::TriggerEvent::ExploitsMatching(filter)
    | crate::TriggerEvent::BecomesTargetOfSpellOf(filter)
    | crate::TriggerEvent::BecomesTargetOfSpellPermanentOf(filter)
    | crate::TriggerEvent::BecomesTargetOfAbilityOf(filter)
    | crate::TriggerEvent::GainsLifeFromSpell(filter)
    | crate::TriggerEvent::EntersAttached(filter)
    | crate::TriggerEvent::BecomesAttached { to: filter, .. } = trigger.event
    {
        filter.walk(visit);
    }
    if let crate::TriggerEvent::IsDealtDamage {
        to: crate::DamageTaker::PermanentByMatching(filter),
        ..
    } = trigger.event
    {
        filter.walk(visit);
    }
    trigger.whose.walk(visit);
}
