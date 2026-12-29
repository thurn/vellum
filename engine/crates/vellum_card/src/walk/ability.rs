//! Walking an [`Ability`] and the cost and continuous-effect parts it holds.

use crate::ability::{Ability, Behavior};
use crate::continuous::{AbilitySources, Governed, Replaced, Rewrite};
use crate::counter::CounterKind;
use crate::effect::Objects;
use crate::filter::Filter;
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

    /// Calls `visit` with every filter, amount and condition of the ability: what it may
    /// target, what pays its cost, what triggers it, what it needs to be activated, its
    /// conditions, its continuous effect, what it replaces, the rule change it names, the
    /// amounts of what a mana ability makes and its effect data. A Rust body holds none
    /// anything can read.
    #[allow(clippy::too_many_lines)]
    pub fn walk(&self, visit: Visit) {
        for spec in self.targets() {
            spec.walk(visit);
        }
        if let Some(amount) = self.cost_reduction() {
            amount.walk(visit);
        }
        if let Some(play) = self.graveyard_play() {
            play.spells.walk(visit);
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
            if let Subject::A(filter) | Subject::Another(filter) | Subject::ThisOr(filter) =
                &trigger.subject
            {
                filter.walk(visit);
            }
            if let crate::TriggerEvent::ControlChanges { from } = trigger.event {
                from.walk(visit);
            }
            if let crate::TriggerEvent::AttacksWithOther(filter)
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
            trigger.whose.walk(visit);
        }
        let state = self.trigger().and_then(crate::Trigger::state_condition);
        for condition in self.condition().into_iter().chain(state) {
            condition.walk(visit);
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
                | Replaced::SearchLibrary(players)
                | Replaced::CoinFlips { players, .. }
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
                | Replaced::Enters {
                    objects: filter, ..
                },
            ) => {
                filter.walk(visit);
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
            Some(
                Replaced::None
                | Replaced::ThisEnters
                | Replaced::Learn
                | Replaced::GainLifeByOwnSpellOrAbility
                | Replaced::LifeReducedToZeroOrLess
                | Replaced::ThisTransforms
                | Replaced::ThisTurnedFaceUp
                | Replaced::BeginTurn
                | Replaced::ThisUntapsInUntapStep
                | Replaced::DamageToThis
                | Replaced::NoncombatDamageToThis
                | Replaced::Discarded
                | Replaced::DiscardedByOpponent
                | Replaced::ControllerDiscardsByOpponent
                | Replaced::ThisPutInto(_)
                | Replaced::ThisDies
                | Replaced::CounteredByYou,
            )
            | None => {}
        }
        if let Some(replacement) = self.replacement() {
            match &replacement.rewrite {
                Rewrite::EntersWithCounters(kind, amount)
                | Rewrite::EntersWithCountersAs(kind, amount, _)
                | Rewrite::EntersWithCountersAnd(kind, amount, _) => {
                    visit(Node::PlacedCounter(*kind));
                    amount.walk(visit);
                }
                Rewrite::ExileSourceAndSetLife(amount)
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
                | Rewrite::EnterAsCopyWithCopiedCounters { of: filter, .. }
                | Rewrite::ChoosePermanent { among: filter, .. }
                | Rewrite::EntersAttachedToChosen(filter)
                | Rewrite::EntersTappedUnlessRevealOrControl(filter)
                | Rewrite::EntersTappedUnlessReveal(filter) => filter.walk(visit),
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
                | Rewrite::EnterAsCopyOf(of) => of.walk(visit),
                Rewrite::RevealOrControlCounter { filter, kind, .. } => {
                    visit(Node::PlacedCounter(*kind));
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
                | Rewrite::AsCountersOnThis(kind) => {
                    visit(Node::PlacedCounter(*kind));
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
                | Rewrite::EntersTapped
                | Rewrite::EntersTappedAndAttacking
                | Rewrite::EntersUntapped
                | Rewrite::EntersTappedUnlessFewLands(_)
                | Rewrite::EntersTappedUnlessYouControl(..)
                | Rewrite::EntersUnless { .. }
                | Rewrite::EntersAsFlippedForm(_)
                | Rewrite::EntersAsForm(_)
                | Rewrite::EntersTappedUnlessPayLife(_)
                | Rewrite::ReturnToBattlefield
                | Rewrite::MaySkipTurnToUntap
                | Rewrite::SkipExtraTurn
                | Rewrite::ExileAndTakeTurn
                | Rewrite::RemoveCounterToUntap(_)
                | Rewrite::Instead
                | Rewrite::MayInstead
                | Rewrite::ToLibraryBottom
                | Rewrite::MayToLibraryTop
                | Rewrite::Also
                | Rewrite::Dredge(_)
                | Rewrite::Choose(..)
                | Rewrite::ChooseByOpponent(_)
                | Rewrite::ChooseRandomNumber { .. }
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
                | Rewrite::ExtraDieIgnoreLowest
                | Rewrite::AttachToChosenPlayer
                | Rewrite::ScryFirst(_)
                | Rewrite::DrawFirst(_)
                | Rewrite::NoteLifeTotal
                | Rewrite::TransformAndSetLifeOrLose(_)
                | Rewrite::DrawInstead
                | Rewrite::LoseThatMuchLife
                | Rewrite::GainNoLife
                | Rewrite::EntersPrepared
                | Rewrite::EntersUnderChosenOpponent
                | Rewrite::EntersUnder(_)
                | Rewrite::BecomesDay
                | Rewrite::Compleated
                | Rewrite::Madness
                | Rewrite::DealtTo(_)
                | Rewrite::RedirectNext { .. }
                | Rewrite::RedirectNextEvent { .. }
                | Rewrite::RedirectAllFrom { .. }
                | Rewrite::RedirectNextToController
                | Rewrite::SetDamage(_)
                | Rewrite::MultiplyNext { .. }
                | Rewrite::DestroyInsteadOnce
                | Rewrite::PreventAll
                | Rewrite::PreventAndBothDrawHalf
                | Rewrite::PreventAndSourceControllerDraws
                | Rewrite::Regenerate
                | Rewrite::PreventHalfRoundedUp
                | Rewrite::PreventAndExileTop
                | Rewrite::ExileGraveyardOrLose
                | Rewrite::PreventAndExileFromGraveyard
                | Rewrite::PreventAndGainLife
                | Rewrite::PreventAndCreateTokens(_)
                | Rewrite::ExileAndMayPlayFree
                | Rewrite::LeaveOneLoyalty
                | Rewrite::Prevent(_)
                | Rewrite::PreventAllBut(_)
                | Rewrite::CreateUnder(_)
                | Rewrite::HalveRoundedDown
                | Rewrite::PreventAndRemoveOneCounter(_)
                | Rewrite::PreventAlwaysAndRemoveOneCounter(_)
                | Rewrite::InsteadDamagedPlayerMills
                | Rewrite::InsteadSacrificePermanents
                | Rewrite::DealAndClearPriorDamage
                | Rewrite::DamageLifeFloor(_)
                | Rewrite::Minus(_)
                | Rewrite::SearchTop(_)
                | Rewrite::MayRevealToLibraryTop
                | Rewrite::PreventAndRemoveCounters(..)
                | Rewrite::PreventAndRemoveUpTo(_)
                | Rewrite::PreventRemoveAndCreateTokens(..)
                | Rewrite::PreventAndTrigger(_)
                | Rewrite::RevealAndPutOnBottom
                | Rewrite::RevealAndShuffleIntoLibrary => {}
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

impl crate::RuleChange {
    #[allow(clippy::too_many_lines)] // One arm per rule a card may change.
    pub fn walk(&self, visit: Visit) {
        self.players.walk(visit);
        match &self.what {
            Governed::SpellCosts { spells, change, .. } => {
                spells.walk(visit);
                change.walk(visit);
            }
            Governed::BlockAdditionalAmount(objects, amount)
            | Governed::CombatCostOnBy(objects, amount) => {
                objects.walk(visit);
                amount.walk(visit);
            }
            Governed::CastFromLibraryTopWithParts { spells, parts } => {
                spells.walk(visit);
                for part in *parts {
                    part.walk(visit);
                }
            }
            Governed::LinkedCast(linked) => {
                linked.filter.walk(visit);
                for part in linked.extra {
                    part.walk(visit);
                }
                if let Some(max) = linked.max {
                    max.walk(visit);
                }
            }
            Governed::CastTopWithCounter { spells, counter } => {
                spells.walk(visit);
                visit(Node::PlacedCounter(*counter));
            }
            Governed::CastFromGraveyard {
                spells,
                parts,
                enters_with,
            } => {
                spells.walk(visit);
                for part in *parts {
                    part.walk(visit);
                }
                if let Some(kind) = enters_with {
                    visit(Node::PlacedCounter(*kind));
                }
            }
            Governed::CastOwnedExiledWithThis {
                spells,
                enters_with,
            } => {
                spells.walk(visit);
                if let Some((kind, _)) = enters_with {
                    visit(Node::PlacedCounter(*kind));
                }
            }
            Governed::CastOnceFromGraveyard {
                spells,
                enters_with,
                changed,
            } => {
                spells.walk(visit);
                for modification in *changed {
                    modification.walk(visit);
                }
                if let Some(kind) = enters_with {
                    visit(Node::PlacedCounter(*kind));
                }
            }
            Governed::CastFromOwnGraveyardExiling(spells)
            | Governed::CastFromGraveyardForLife(spells)
            | Governed::CastFromAnyGraveyard { spells, .. } => spells.walk(visit),
            Governed::AttackCostWithPlaneswalkersBy(amount)
            | Governed::MaximumHandSize(
                crate::HandSize::SevenMinus(amount) | crate::HandSize::SetTo(amount),
            ) => amount.walk(visit),
            Governed::TriggersAgain { sources, cause, .. } => {
                if let Some(filter) = sources.filter() {
                    filter.walk(visit);
                }
                if let crate::TriggerSources::Object(objects) = sources {
                    objects.walk(visit);
                }
                if let Some(filter) = cause.filter() {
                    filter.walk(visit);
                }
            }
            Governed::EnteringCausesNoTriggersOf { entering, sources } => {
                entering.walk(visit);
                sources.walk(visit);
            }
            Governed::CastSpells(filter)
            | Governed::PlayMatchingLandsFrom { lands: filter, .. }
            | Governed::CastFromLibraryTop { spells: filter, .. }
            | Governed::CastFromLibraryTopOnceEachTurn { spells: filter }
            | Governed::CastFromLibraryTopWithHaste(filter)
            | Governed::GraveyardKeyed { cards: filter, .. }
            | Governed::CastFromZone { spells: filter, .. }
            | Governed::EnterFromZone {
                objects: filter, ..
            }
            | Governed::SpellCap { spells: filter, .. }
            | Governed::PreventDamageBy { source: filter, .. }
            | Governed::SpendAsAnyColor(filter)
            | Governed::IgnoreOpponentHexproofFor(filter)
            | Governed::UntapAtMost {
                permanents: filter, ..
            }
            | Governed::EnteringCausesNoTriggers(filter)
            | Governed::DyingCausesNoTriggers(filter)
            | Governed::SpendAnyTypeToCast(filter)
            | Governed::SpendAsAnyColorToCast(filter)
            | Governed::PlayFromExile { cards: filter, .. }
            | Governed::CastFromExile { cards: filter, .. }
            | Governed::PlayFromExileOnceEachTurn { cards: filter, .. }
            | Governed::AlternativeCost { spells: filter, .. }
            | Governed::KeyedCost { spells: filter, .. }
            | Governed::GrantWarp { cards: filter, .. }
            | Governed::GrantEvoke { filter, .. }
            | Governed::GrantOffspring { spells: filter, .. }
            | Governed::CastFreeOnceEachTurn { spells: filter, .. }
            | Governed::LifeForManaValueOnce { spells: filter, .. }
            | Governed::CollectEvidenceInstead { spells: filter, .. }
            | Governed::GrantPayment { spells: filter, .. }
            | Governed::GrantCastAbility { spells: filter, .. }
            | Governed::LifeForLess { spells: filter, .. }
            | Governed::CantTargetWhenCasting(filter)
            | Governed::GrantMadness(filter)
            | Governed::GrantRebound(filter)
            | Governed::GrantSplitSecond(filter)
            | Governed::GrantConspire(filter)
            | Governed::PayMoreForCounters { spells: filter, .. }
            | Governed::GrantReplicate(filter)
            | Governed::GrantReplicateCost { spells: filter, .. }
            | Governed::GrantEmerge { spells: filter }
            | Governed::PayManaValueInstead(filter) => {
                filter.walk(visit);
            }
            Governed::ReachAgainst(creatures, filter) => {
                creatures.walk(visit);
                filter.walk(visit);
            }
            Governed::AttackCostPart { creatures, cost } => {
                creatures.walk(visit);
                cost.walk(visit);
            }
            Governed::OfPermanents {
                permanents: objects,
                rule: crate::PermanentRule::AttachedOnlyTo(hosts),
            } => {
                objects.walk(visit);
                hosts.walk(visit);
            }
            Governed::ActivateLoyaltyAbilities(objects)
            | Governed::ActivateAbilitiesOf(objects)
            | Governed::Attack(objects)
            | Governed::Block(objects)
            | Governed::UntapInUntapStep(objects)
            | Governed::LegendRule(objects)
            | Governed::RemoveDamageInCleanup(objects)
            | Governed::BeSacrificed(objects)
            | Governed::Regenerate(objects)
            | Governed::CantPhaseIn(objects)
            | Governed::CantUntap(objects)
            | Governed::RemoveCounters { on: objects, .. }
            | Governed::BecomeSuspected(objects)
            | Governed::Crew(objects)
            | Governed::Transform(objects)
            | Governed::ManaAbilitiesCostLife { of: objects, .. }
            | Governed::UmbraArmor(objects)
            | Governed::TurnFaceUp(objects)
            | Governed::IgnoreHexproof(objects)
            | Governed::TriggerWard(objects)
            | Governed::BeAttacked(objects)
            | Governed::OfPermanents {
                permanents: objects,
                ..
            }
            | Governed::StationsWith {
                creatures: objects, ..
            }
            | Governed::CrewsWith {
                creatures: objects, ..
            }
            | Governed::StationsWithPowerTimes {
                creatures: objects, ..
            }
            | Governed::BlockAnyNumber(objects)
            | Governed::BlockAdditional(objects, _)
            | Governed::BlockThoughTapped(objects)
            | Governed::SpendAnyTypeToActivate(objects)
            | Governed::Counter(objects)
            | Governed::MustBlock(objects)
            | Governed::MustBeBlocked(objects)
            | Governed::BeBlocked(objects)
            | Governed::BlocksShadow(objects)
            | Governed::BlockDespiteLandwalk(objects)
            | Governed::AttackDespiteDefender(objects)
            | Governed::GoadedMatching(objects)
            | Governed::MustAttack(objects)
            | Governed::BlocksAnyIfAble(objects)
            | Governed::AttacksPlayerIfAble(objects)
            | Governed::PlayersCreaturesAttackPermanentIfAble(objects)
            | Governed::AttacksOthersIfAble(objects)
            | Governed::OnlyAttacksAlone(objects)
            | Governed::AssignsCombatDamage {
                creatures: objects, ..
            }
            | Governed::Alone {
                creatures: objects, ..
            }
            | Governed::UnlessGreaterPower {
                creatures: objects, ..
            }
            | Governed::AttackOrBlock(objects)
            | Governed::CombatCostOn(objects, _)
            | Governed::SpendColorAsAnyColor(_, objects)
            | Governed::AttackYouOrYourPlaneswalkers(objects)
            | Governed::AttackYou(objects)
            | Governed::AttackItsOwner(objects)
            | Governed::AttackItsOwnerOrPlaneswalkers(objects)
            | Governed::CastOncePerType(objects)
            | Governed::CantBeTargetedByOpponents(objects)
            | Governed::CantTargetWithAbilities(objects) => objects.walk(visit),
            Governed::AttackLimitAgainst(players, _)
            | Governed::AttackDespiteDefenderAgainst(players) => players.walk(visit),
            Governed::SpellXAtMost(max) => max.walk(visit),
            Governed::UntapDuringUntapStepOf { objects, players } => {
                objects.walk(visit);
                players.walk(visit);
            }
            Governed::DrawDuringDrawStepOf(players)
            | Governed::ChooseBlocks(players)
            | Governed::ChooseAttackers(players)
            | Governed::CantAttackMatchingPlaneswalkers {
                attackers: players, ..
            } => {
                players.walk(visit);
            }
            Governed::BlockedBy { attackers, by } => {
                attackers.walk(visit);
                if let Some(filter) = by.filter() {
                    filter.walk(visit);
                }
            }
            Governed::RequireBlock { attackers, blockers } => {
                attackers.walk(visit);
                blockers.walk(visit);
            }
            Governed::BlocksIfAble {
                blockers: first,
                attackers: second,
            }
            | Governed::AttacksPermanentIfAble(first, second) => {
                first.walk(visit);
                second.walk(visit);
            }
            Governed::BlocksOnly {
                blockers,
                attackers,
            } => {
                blockers.walk(visit);
                attackers.walk(visit);
            }
            Governed::ActivateAbilities {
                sources: AbilitySources::Matching(filter) | AbilitySources::Others(filter),
                ..
            }
            | Governed::ActivateAbilitiesExceptManaAndLoyalty(
                AbilitySources::Matching(filter) | AbilitySources::Others(filter),
            ) => filter.walk(visit),
            Governed::ActivateAbilities {
                sources: AbilitySources::GraveyardMatching(filter),
                ..
            } => filter.walk(visit),
            Governed::AbilityCosts(crate::AbilityCost {
                sources, targeting, ..
            })
            | Governed::AbilityCostsBy {
                cost:
                    crate::AbilityCost {
                        sources, targeting, ..
                    },
                ..
            } => {
                if let Governed::AbilityCostsBy { less, .. } = &self.what {
                    less.walk(visit);
                }
                if let AbilitySources::Matching(filter) | AbilitySources::Others(filter) = sources {
                    filter.walk(visit);
                } else if let AbilitySources::GraveyardMatching(filter) = sources {
                    filter.walk(visit);
                }
                if let Some(filter) = targeting {
                    filter.walk(visit);
                }
            }
            Governed::PlayerProtection(protection) => protection.walk(visit),
            Governed::CantBeTargetedByOpponentsSpells { objects, spells }
            | Governed::CantBeTargetedByOpponentsAbilities {
                objects,
                sources: spells,
            }
            | Governed::CantBeTargetedBySpells { objects, spells }
            | Governed::CounterBy {
                objects,
                by: spells,
            }
            | Governed::TargetedBySource(objects, spells) => {
                objects.walk(visit);
                spells.walk(visit);
            }
            Governed::ActivateAbilities {
                sources: AbilitySources::Named(_) | AbilitySources::AttachedTo | AbilitySources::ChosenPermanent | AbilitySources::InZone(_) | AbilitySources::Any | AbilitySources::PowerUp,
                ..
            }
            | Governed::ActivateAbilitiesExceptManaAndLoyalty(_)
            | Governed::CastNamed(_)
            | Governed::CastExiledWithThis { .. }
            | Governed::PlayExiledFreeOnceOnYourTurn
            | Governed::PlayLinkedOneSpellPerTurn
            | Governed::PlayExiledWithThis
            | Governed::PlayExiledWithThisForLess(_)
            | Governed::PlayOneExiledWithThis
            | Governed::PlayOwnExiledWithThis
            | Governed::PlayOwnExiledThisTurn
            | Governed::LookAtExiledWithThis
            | Governed::Player(_)
            | Governed::LoyaltyCosts(_)
            | Governed::MorphCost(_)
            | Governed::ExtraLoyaltyActivations(_)
            | Governed::ExtraPowerUpActivations(_)
            | Governed::ExtraDevotion(_)
            | Governed::CounterAny
            | Governed::TargetGraveyardCards
            | Governed::CantSearchLibraryByOpponents
            | Governed::SearchLibraries
            | Governed::ControlSearchAndExileFound
            | Governed::UntapOnlyChosenType(_)
            | Governed::BlockSameSector
            | Governed::CycleCards
            | Governed::EchoCostZero
            | Governed::LandDuringCascade
            | Governed::CountedAsNamedBySpell { .. }
            | Governed::Ignored
            | Governed::SpendAsAnyColorForAnything
            | Governed::CantCauseDiscardOrSacrifice
            | Governed::CantCauseSacrifice
            | Governed::IgnoreOpponentHexproof
            | Governed::BeAttackedWithPlaneswalkers
            | Governed::PlayerBeAttacked
            | Governed::LifeForMana(_)
            | Governed::PayLifeForMana { .. }
            | Governed::PayLifeToCastOrActivate
            | Governed::ForbidManaLifeAndNonlandSacrifice
            | Governed::ForbidLifeAndCreatureSacrifice
            | Governed::PreventDamage { .. }
            | Governed::TakeStep(_)
            | Governed::TakePhase(_)
            | Governed::Goaded
            | Governed::Equip(_)
            | Governed::CombatLimit { .. }
            | Governed::GetCounters(_)
            | Governed::GetAnyCounters
            | Governed::VentureCap(_)
            | Governed::MustAttackYouOrPlaneswalkers
            | Governed::AttackTaxPerCounter
            | Governed::AttackHighestLifeOpponent
            | Governed::AllAttackIfAnyDoes
            | Governed::MoreSpellsThisTurn(_)
            | Governed::AttackCost(_)
            | Governed::AttackCostWithPlaneswalkers(_)
            | Governed::BlockCost(_)
            | Governed::MaximumHandSize(crate::HandSize::Plus(_) | crate::HandSize::Set(_))
            | Governed::ExtraLandPlays(_)
            | Governed::PlayLandsNamed(_)
            | Governed::PlayLands
            | Governed::PayLifeFromLibrary
            | Governed::PlayLandsFrom(_)
            | Governed::PlayFromZone { .. }
            | Governed::PlotFromLibraryTop
            | Governed::PlayOtherGraveyardsAsYours
            | Governed::PlayFromHandOf { .. }
            | Governed::PlayOpponentLibraryTop { .. }
            // The check accepts only fixed amounts, which hold nothing to visit.
            | Governed::UnlockCosts(_) => {}
        }
    }
}
