//! The characteristics a static ability's continuous effect reads of the layer results:
//! to find whether it exists and what it applies to, and to get the amounts it changes by.
//!
//! Implements: none. Read sets for the dependency and simultaneous-entry checks.

use vellum_kernel::static_ability::{self, GraveyardScope};

use vellum_card::{Amount, PaidAmount, Stat};

use super::filter_reads;
use crate::card::Objects;
use crate::layout::Layout;
use crate::state::{Characteristics, LayerChange};

/// The characteristics finding whether a static ability with the continuous effect `spec`
/// exists, and what it applies to, read of the layer results: whether its permanent has lost
/// it, which only a removal of abilities changes; what its filter reads, for a set "each
/// other" or not; and, for an "as long as" that reads the results, what filters read. The
/// test of what may depend on what ([`super::dependency`]) and of whether the order of
/// permanents entering together matters ([`super::together`]) both ask it, so the two never
/// disagree.
pub(in crate::continuous::layers) fn existence_reads(
    spec: &vellum_card::LayerSpec,
) -> Characteristics {
    let mut reads = Characteristics::REMOVES_ABILITIES;
    if let Objects::All { filter, .. }
    | Objects::Everywhere(filter)
    | Objects::Other(&Objects::All { filter, .. }) = spec.affected
    {
        reads = reads.union(filter_reads(filter));
    }
    if let Some(condition) = spec.condition.as_ref()
        && static_ability::reads_results(condition)
    {
        // A devotion reads who controls each permanent, and their mana costs, which only copy
        // effects change, and those apply before every layer.
        reads = reads.union(if static_ability::reads_only_controller(condition) {
            Characteristics::CONTROLLER
        } else {
            Characteristics::FILTERED
        });
        // "As long as it has defender", of an effect that begins in layer 6 or after it.
        if static_ability::reads_keywords(condition) {
            reads = reads.union(Characteristics::ADDS_ABILITIES);
        }
    }
    reads
}

/// The characteristics a static ability's change reads to get its amounts as the layer applies,
/// or the player it names.
#[allow(
    clippy::match_wildcard_for_single_variants,
    reason = "the guards pick amounts by shape"
)]
pub(in crate::continuous::layers) fn amount_reads<L: Layout>(
    spec: &vellum_card::LayerSpec,
    change: LayerChange<L>,
) -> Characteristics {
    fn of(amount: &Amount) -> Characteristics {
        match *amount {
            // Whose opponents are asked for "the highest life total among your opponents".
            _ if vellum_kernel::query::reads_opponents_life(amount) => Characteristics::CONTROLLER,
            Amount::Distinct(vellum_card::Quality::CardType, objects) => {
                match GraveyardScope::of(objects) {
                    Some(
                        GraveyardScope::Controller
                        | GraveyardScope::Opponents
                        | GraveyardScope::AttachedController,
                    ) => Characteristics::CONTROLLER,
                    Some(GraveyardScope::All | GraveyardScope::Chosen) | None => {
                        Characteristics::NONE
                    }
                }
            }
            // "During your turn": whose turn it is depends on who controls the permanent.
            Amount::If { then, otherwise, .. } if static_ability::by_turn(amount).is_some() => {
                (of(then).union(of(otherwise))).union(Characteristics::CONTROLLER)
            }
            // The number that the permanent chose, which no layer changes.
            Amount::ChosenNumber | Amount::Difference(_, Amount::ChosenNumber) => {
                Characteristics::NONE
            }
            // The counters on the permanent with the ability, which no layer changes.
            // The X an X/X token remembers, which no layer changes.
            Amount::Fixed(_)
            | Amount::X
            | Amount::ManaValue(Objects::This | Objects::Those | Objects::ExiledWithThis)
            // The cards exiled with the permanent, which no layer changes. What a power defined
            // by one of those cards counts is settled before layer 7a, where this is read.
            | Amount::Power(
                Objects::ExiledWithThis
                | Objects::LastExiledCreatureWithThis
                | Objects::Matching(&Objects::ExiledWithThis, _),
            )
            | Amount::Toughness(
                Objects::ExiledWithThis
                | Objects::LastExiledCreatureWithThis
                | Objects::Matching(&Objects::ExiledWithThis, _),
            )
            | Amount::Distinct(vellum_card::Quality::Color, Objects::ExiledWithThis)
            | Amount::Count(
                &(Objects::ExiledWithThis
                | Objects::LastExiledCreatureWithThis
                | Objects::Matching(&Objects::ExiledWithThis, _)),
            )
            // The counters on the permanent with the ability or the one it is attached to.
            | Amount::AllCounters(Objects::This | Objects::AttachedTo)
            | Amount::AttacksThisTurn(Objects::Those)
            | Amount::GreatestExiledThisTurn(Objects::This)
            | Amount::LargestStoredResultGroup(Objects::This)
            | Amount::NameStickers { on: Some(Objects::This), .. }
            | Amount::Devoured(Objects::This)
            | Amount::Paid(PaidAmount::EntryLifePaid(Objects::This))
            | Amount::ManaSymbols { objects: Objects::Those, .. }
            | Amount::Counters(Objects::This | Objects::Those | Objects::Creator, _) => Characteristics::NONE,
            Amount::Times(_, amount)
            | Amount::Plus(_, amount)
            | Amount::AtMost(_, amount)
            | Amount::DividedBy { of: amount, .. }
            | Amount::Half { of: amount, .. } | Amount::Fraction { of: amount, .. } => of(amount),
            Amount::Sum(a, b) | Amount::Difference(a, b) => of(a).union(of(b)),
            Amount::Toughness(Objects::Those) => Characteristics::PT,
            // Either count is of what one player controls.
            _ if let Some((theirs, controlled)) = static_ability::host_attacking(amount) => {
                (filter_reads(theirs).union(filter_reads(controlled)))
                    .union(Characteristics::CONTROLLER)
            }
            // Either count, and who controls the planeswalker that it may be attacking.
            _ if let Some((attacking, otherwise)) = static_ability::while_attacking(amount) => {
                of(attacking).union(of(otherwise)).union(Characteristics::CONTROLLER)
            }
            Amount::Count(
                &(Objects::All { filter, .. }
                | Objects::Other(&Objects::All { filter, .. })
                | Objects::ExceptThose(&Objects::All { filter, .. })),
            )
            | Amount::UnlockedDoors(&Objects::All { filter, .. })
            | Amount::Counters(
                Objects::All { filter, .. } | Objects::ExceptThose(&Objects::All { filter, .. }),
                _,
            )
            | Amount::Greatest(
                Stat::ManaValue,
                &(Objects::All { filter, .. } | Objects::Other(&Objects::All { filter, .. })),
            )
            | Amount::ManaValue(
                Objects::All { filter, .. } | Objects::Other(&Objects::All { filter, .. }),
            )
            | Amount::ManaSymbols {
                objects: Objects::All { filter, .. } | Objects::Other(&Objects::All { filter, .. }),
                ..
            } => filter_reads(filter),
            Amount::Distinct(
                vellum_card::Quality::Color,
                &(Objects::All { filter, .. } | Objects::Other(&Objects::All { filter, .. })),
            ) => filter_reads(filter).union(Characteristics::COLORS),
            Amount::CreatureTypesOf(Objects::Those) => Characteristics::SUBTYPES,
            Amount::ColorsOf(Objects::AttachedTo | Objects::Those) => Characteristics::COLORS,
            // The creatures you control, by their creature types.
            Amount::Party(vellum_card::Players::You) => Characteristics::CONTROLLER
                .union(Characteristics::TYPES)
                .union(Characteristics::SUBTYPES),
            // Whose life "your life total" is, or whose speed "your speed" is: a change of
            // control changes it. A devotion
            // reads who controls each permanent, and their mana costs, which only copy effects
            // change, and those apply before every layer. Whose tally "the life you've lost this
            // turn" is, and whose opponents "your opponents" are: a change of control changes them too.
            Amount::Life(vellum_card::Players::You)
            | Amount::Speed(vellum_card::Players::You)
            | Amount::PlayerCounters(
                vellum_card::Players::You | vellum_card::Players::EachOpponent,
                _,
            )
            | Amount::CompletedDungeonsDistinct(vellum_card::Players::You)
            | Amount::PlayerCount(vellum_card::Players::EachOpponent)
            | Amount::PlayersLost | Amount::RemovedFromDraft(_) | Amount::HighestNotedInDraft(_)
            | Amount::CommanderCasts(vellum_card::Players::You)
            | Amount::GreatestCommanderManaValue(vellum_card::Players::You)
            | Amount::Devotion {
                players: vellum_card::Players::You,
                ..
            }
            | Amount::Tally(..) => Characteristics::CONTROLLER,
            Amount::Greatest(Stat::ManaValue, &Objects::And(a, b)) => {
                of(&Amount::Greatest(Stat::ManaValue, a))
                    .union(of(&Amount::Greatest(Stat::ManaValue, b)))
            }
            Amount::Count(objects) | Amount::Greatest(Stat::ManaValue | Stat::Power, objects)
                if matches!(
                    static_ability::graveyard_cards(objects),
                    Some((
                        GraveyardScope::Controller
                            | GraveyardScope::Opponents
                            | GraveyardScope::AttachedController,
                        _,
                    ))
                ) =>
            {
                Characteristics::CONTROLLER
            }
            Amount::Count(objects)
                if matches!(
                    static_ability::other_graveyard_cards(objects),
                    Some((
                        GraveyardScope::Controller
                            | GraveyardScope::Opponents
                            | GraveyardScope::AttachedController,
                        _,
                    ))
                ) =>
            {
                Characteristics::CONTROLLER
            }
            ref most if static_ability::most_in_an_opponents_hand(most) => {
                Characteristics::CONTROLLER
            }
            // Whose opponents those players are.
            ref counted if static_ability::LifeThreshold::of(counted).is_some() => {
                Characteristics::CONTROLLER
            }
            // Whose opponents' graveyards those are.
            ref graveyards if static_ability::graveyards_with(graveyards).is_some() => {
                Characteristics::CONTROLLER
            }
            Amount::ManaSymbols { ref objects, .. }
                if static_ability::graveyard_cards(objects).is_some() =>
            {
                Characteristics::CONTROLLER
            }
            Amount::Count(objects)
                if static_ability::exiled_owned(objects).is_some()
                    || crate::filter::foretold_you_own(objects) =>
            {
                Characteristics::CONTROLLER
            }
            Amount::ThatMany
            | Amount::Paid(PaidAmount::CountersPaid
            | PaidAmount::TotalPowerPaid
            | PaidAmount::CrewPaymentCount
            | PaidAmount::LifePaidToActivate(_)
            | PaidAmount::EntryLifePaid(_)
            | PaidAmount::TimesReplicated
            | PaidAmount::SacrificedForSpell
            | PaidAmount::EmergeToughness
            | PaidAmount::TimesPaid(_)
            | PaidAmount::TimesKicked
            | PaidAmount::TimesKickedOf(_)
            | PaidAmount::CrewersThisTurn
            | PaidAmount::ColorsSpent
            | PaidAmount::ColorsSpentOf(_)
            | PaidAmount::ActivationColorsSpent
            | PaidAmount::ActivationManaFrom(_)
            | PaidAmount::ManaSpentFrom { .. }
            | PaidAmount::ManaSpentFromType { .. }
            | PaidAmount::SnowManaSpent
            | PaidAmount::UpkeepManaSpent(_)
            | PaidAmount::ManaSpentOnEntrants
            | PaidAmount::ColorSpentOnX(_)
            | PaidAmount::ColorSpent(..)
            | PaidAmount::ManaSpent(_))
            | Amount::KeptOnTop
            | Amount::DistinctDieResults
            | Amount::ChosenBefore
            | Amount::NontokensExiledThisWay
            | Amount::CountersPutThisWay
            | Amount::GreatestMovedManaValue
            | Amount::DestroyedMatching(_)
            | Amount::SacrificedMatching(_)
            | Amount::PowerExiledMatching(_)
            | Amount::Votes(_)
            | Amount::VotesReceived
            | Amount::DestroyedThisWay | Amount::ManaValueDestroyed
            | Amount::Carried
            | Amount::ThoseOf(_)
            | Amount::ShuffledFor(_)
            | Amount::DiscardedThisWayBy(_)
            | Amount::LifePaidThisWayBy(_)
            | Amount::ManaPaidThisWayBy(_)
            | Amount::Count(_)
            | Amount::Power(_)
            | Amount::Toughness(_)
            | Amount::Devoured(_)
            | Amount::DevouredMatching(..)
            | Amount::TimesMutated(_)
            | Amount::CastsOfCommander(_)
            | Amount::Divided { .. }
            | Amount::DividedEvenly { .. }
            | Amount::Quotient(..)
            | Amount::PlayersAttacked
            | Amount::UnspentMana(_)
            | Amount::UnspentManaOf(..)
            | Amount::ExcessDamage(_)
            | Amount::GreatestSharingCreatureType(_)
            | Amount::AbilitiesAmong(..)
            | Amount::UnlockedDoors(_)
            | Amount::ManaValue(_)
            | Amount::TotalToxic(_)
            | Amount::StickerTotal { .. }
            | Amount::ColorsOf(_)
            | Amount::ChosenColorsOf(_)
            | Amount::CreatureTypesOf(_)
            | Amount::NotedTypes(_)
            | Amount::NameStickers { .. }
            | Amount::TypeWordCount(_)
            | Amount::GenericInCost(_)
            | Amount::Counters(..)
            | Amount::AllCounters(_)
            | Amount::MatchingManaValues(_)
            | Amount::AllPlayerCounters(_)
            | Amount::BasePower(_)
            | Amount::OfEach(_)
            | Amount::PlayerCounters(..)
            | Amount::Life(_)
            | Amount::Most(..)
            | Amount::Fewest(..)
            | Amount::PlayersWithMore(..)
            | Amount::PlayersWithAtLeastMore(..)
            | Amount::PlayersWho(..)
            | Amount::Devotion { .. }
            | Amount::ManaSymbols { .. }
            | Amount::If { .. }
            | Amount::Speed(_)
            | Amount::CompletedDungeonsDistinct(_)
            | Amount::PlayerCount(_)
            | Amount::NotedLifeTotal(_)
            | Amount::StartingLife(_)
            | Amount::LifeAsTurnBegan(_)
            | Amount::UntappedLandsAsTurnBegan(_)
            | Amount::LandsPlayedThisTurn(_)
            | Amount::CommanderCasts(_)
            | Amount::GreatestCommanderManaValue(_)
            | Amount::IdentityColors(_)
            | Amount::TimesResolvedThisTurn
            | Amount::SpellsCastBefore
            | Amount::YourInstantsAndSorceriesCastBefore
            | Amount::InstantsAndSorceriesCastBefore
            | Amount::GreatestDamageThisTurn
            | Amount::ModesChosen
            | Amount::TriggeringX
            | Amount::TriggeringTargets
            | Amount::PermanentAndSpellColorsThisTurn
            | Amount::NotedOnSpell(_)
            | Amount::TwoToTheX
            | Amount::DamageTakenThisTurn(_)
            | Amount::TimesRegeneratedThisTurn(_)
            | Amount::DamageTakenFromThisTurn { .. }
            | Amount::DamageTakenThisTurnFrom(..)
            | Amount::DamageBySourceThisTurn(_)
            | Amount::AttacksThisTurn(_)
            | Amount::GreatestExiledThisTurn(_)
            | Amount::LargestStoredResultGroup(_)
            | Amount::DamageDealtByThisToPlayerThisTurn(_)
            | Amount::AsCast(_)
            | Amount::AbsoluteDifference(..)
            | Amount::DieResult
            | Amount::AttachedToRecipient(_)
            | Amount::WereAttached(_)
            | Amount::WerePermanents(_)
            | Amount::BushidoPoints(_)
            | Amount::Party(_) => Characteristics::FILTERED,
            // Powers and toughnesses are layer 7's results; the card table refuses any other
            // greatest or distinct value in a layer's amount.
            Amount::Greatest(..) | Amount::Least(..) | Amount::Distinct(..) => {
                Characteristics::FILTERED.union(Characteristics::PT)
            }
        }
    }
    let part = match change {
        LayerChange::Read { part, .. } => part,
        // What a permanent has to lend may be lent to it. A card away from the battlefield lends
        // what it prints.
        LayerChange::Lend { part, .. } => {
            let permanents = if let vellum_card::Modification::Lend(lent) =
                spec.modifications[usize::from(part)]
            {
                lent.from.takes_from_permanents()
            } else {
                false
            };
            return if permanents {
                Characteristics::LENDS_ABILITIES
            } else {
                Characteristics::NONE
            };
        }
        // A static "you control" reads its own permanent's controller ([`settle`]).
        LayerChange::Control(_) => return Characteristics::CONTROLLER,
        LayerChange::AddTypes(_)
        | LayerChange::AddSupertypes(_)
        | LayerChange::RemoveSupertypes(_)
        | LayerChange::RemoveSubtype(_)
        | LayerChange::RemoveTypes(_)
        | LayerChange::SetTypes(_)
        | LayerChange::AddSubtype(_)
        | LayerChange::SetLandTypes(_)
        | LayerChange::AddKeywords(_)
        | LayerChange::Grant(..)
        | LayerChange::GrantAbout { .. }
        | LayerChange::SetColors(_)
        | LayerChange::AddColors(_)
        | LayerChange::LoseAllAbilities
        | LayerChange::LoseNonManaAbilities
        | LayerChange::LoseLandTypes
        | LayerChange::LoseAbility(_)
        | LayerChange::LoseThisAbility(_)
        | LayerChange::LoseKeywords(_)
        | LayerChange::LoseProtectionFrom(_)
        | LayerChange::LoseProtection
        | LayerChange::LoseBandsWithOther
        | LayerChange::LoseWard
        | LayerChange::LoseLandwalk
        | LayerChange::ForbidKeywords(_)
        | LayerChange::DefinedPower(_)
        | LayerChange::DefinedToughness(_)
        | LayerChange::SetBasePt(..)
        | LayerChange::SetBasePower(_)
        | LayerChange::SetStickerPt(..)
        | LayerChange::SetBaseToughness(_)
        | LayerChange::ModifyPt(..)
        | LayerChange::SwitchPt
        | LayerChange::SetSubtype(_)
        | LayerChange::LoseCreatureTypes
        | LayerChange::DefinedPt(..)
        | LayerChange::AddProtection(_)
        | LayerChange::ProtectChosen { .. }
        | LayerChange::Protect { .. }
        | LayerChange::GrantEscape
        | LayerChange::GrantRetrace
        | LayerChange::GrantJumpStart
        | LayerChange::GrantBeamMeUp
        | LayerChange::GrantMiracle
        | LayerChange::GrantDredge
        | LayerChange::GrantMayhem
        | LayerChange::AddEveryBasicLandType
        | LayerChange::AddEveryNonbasicLandType
        | LayerChange::AddEveryLandType
        | LayerChange::GrantFlashback
        | LayerChange::GrantToCards
        | LayerChange::GrantEncoreForManaValue
        | LayerChange::AddEveryCreatureType
        // It lends what a card prints, and which card it is was settled as it began.
        | LayerChange::LendCard { .. }
        | LayerChange::SetName(_) => return Characteristics::NONE,
    };
    // The keywords and the protection of those permanents, which only layer 6 gives and takes.
    if let Some(filter) =
        static_ability::borrowed_from_permanents(&spec.modifications[usize::from(part)])
    {
        return filter_reads(filter)
            .union(Characteristics::ADDS_ABILITIES)
            .union(Characteristics::REMOVES_ABILITIES);
    }
    if let vellum_card::Modification::BorrowKeywords { from, .. }
    | vellum_card::Modification::BorrowProtection(from) = spec.modifications[usize::from(part)]
    {
        return match *from {
            vellum_card::LentFrom::ExiledWithThis(filter)
            | vellum_card::LentFrom::Graveyards(filter)
            | vellum_card::LentFrom::Exile(filter)
            | vellum_card::LentFrom::LibraryTop(filter)
            | vellum_card::LentFrom::Battlefield(filter) => filter_reads(filter),
            vellum_card::LentFrom::ChosenPermanent
            | vellum_card::LentFrom::LastChosen
            | vellum_card::LentFrom::Carried
            | vellum_card::LentFrom::Target(_)
            | vellum_card::LentFrom::DelvePayment
            | vellum_card::LentFrom::RemovedFromDraft(_) => Characteristics::NONE,
        };
    }
    if let vellum_card::Modification::HexproofFromOwnColors = spec.modifications[usize::from(part)]
    {
        return Characteristics::COLORS;
    }
    // The cards exiled with the permanent and the stickers on what "you" own, which no layer changes
    // but the one for control, done before any of these applies.
    if let vellum_card::Modification::CopyCreatureTypesFrom(_)
    | vellum_card::Modification::StickerAbilities(_) = spec.modifications[usize::from(part)]
    {
        return Characteristics::NONE;
    }
    let (power, toughness) = static_ability::amounts_of(spec, part);
    [power, toughness]
        .into_iter()
        .flatten()
        .fold(Characteristics::NONE, |reads, amount| {
            reads.union(of(amount))
        })
}
