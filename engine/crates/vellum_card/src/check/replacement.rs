//! The check of the replacement effect an ability makes: whether its rewrite is one the engine
//! carries out.

use super::{Amount, Checked, CostAction, Malformed, Objects, Rewrite, Scope, Zone};
use crate::continuous::Duration;
use crate::continuous::Replaced;
use crate::effect::DieAdjustmentPayment;
use crate::effect::PaidAmount;
use crate::filter::Filter;
use crate::{Players, Quality};

mod copies;

use copies::{damaged_by_this, gives_types};
pub(super) use copies::{keeps_colors, made_exception, plain_exception};

impl Scope<'_> {
    /// Whether the ability's replacement, if it has one, rewrites its event as the engine can.
    pub(super) const fn rewrite(self) -> Checked {
        if let Some(replacement) = self.ability.replacement()
            && let Err(malformed) = super::both(
                super::both(
                    damaged_by_this(replacement.replaces),
                    super::banded::replacement(replacement),
                ),
                targeting_source(replacement.replaces),
            )
        {
            return Err(malformed);
        }
        self.rewritten(self.ability.replacement())
    }

    /// [`Scope::rewrite`] of `replacement`, the ability's or the counters alone of one that enters
    /// with something else too.
    const fn rewritten(self, replacement: Option<&crate::Replacement>) -> Checked {
        match replacement {
            Some(replacement) if matches!(replacement.replaces, Replaced::ThisTurnedFaceUp) => {
                self.as_turned_up(replacement.rewrite)
            }
            Some(replacement) if matches!(replacement.replaces, Replaced::EntersPlayed(_)) => {
                if matches!(replacement.rewrite, Rewrite::EntersTapped) {
                    Ok(())
                } else {
                    Err(Malformed::NotYet("a played permanent entering but tapped"))
                }
            }
            Some(replacement) => match replacement.rewrite {
                Rewrite::EnterAsCopy {
                    except,
                    zone,
                    duration,
                    ..
                } => self.enters_as_copy(except, zone, duration),
                Rewrite::EnterAsCopyWithCopiedCounters { except, .. } => {
                    self.enters_as_copy(except, Zone::Battlefield, Duration::Indefinite)
                }
                Rewrite::EnterAsCopyGaining { except, .. } => {
                    self.enters_as_copy(Some(except), Zone::Battlefield, Duration::Indefinite)
                }
                Rewrite::EnterAsCopyThenGain { zone, .. } => {
                    self.enters_as_copy(None, zone, Duration::Indefinite)
                }
                Rewrite::LoseLifeAsEnters(amount) => {
                    if matches!(replacement.replaces, Replaced::ThisEnters)
                        && matches!(amount, Amount::Fixed(_) | Amount::Life(crate::Players::You))
                    {
                        Ok(())
                    } else {
                        Err(Malformed::NotYet(
                            "losing as this enters anything but a number or your life total",
                        ))
                    }
                }
                Rewrite::PayLifeAsEntersUpTo(most) => {
                    if matches!(replacement.replaces, Replaced::ThisEnters) {
                        self.amount(most)
                    } else {
                        Err(Malformed::NotYet(
                            "paying at most an amount of life but as this enters",
                        ))
                    }
                }
                // Only a permanent on the battlefield can be attached so.
                Rewrite::MayAttachTo(_) => Err(Malformed::EntersWith),
                // The filter is asked of the permanent copied, before this one enters.
                Rewrite::EnterAsCopyWithCounter { if_copied, .. } => self.filter(if_copied),
                Rewrite::EntersAsForm(forms) => self.forms(forms),
                Rewrite::EntersAsFlippedForm(forms) => self.forms(forms),
                Rewrite::BecomeCopyOf { except, .. } => {
                    if plain_exception(self.face, except) { Ok(()) } else { Err(Malformed::Copy) }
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
                | Rewrite::NoteLifeTotal
                | Rewrite::PayLifeAsEnters
                | Rewrite::TransformAndSetLifeOrLose(_)
                | Rewrite::DrawInstead
                | Rewrite::LoseThatMuchLife
                | Rewrite::GainNoLife
                | Rewrite::GainThatMuchLife
                | Rewrite::EntersPrepared
                | Rewrite::BecomesDay
                | Rewrite::Sunburst
                | Rewrite::Compleated
                | Rewrite::OrderPlanarTopTwo
                | Rewrite::EntersTappedUnlessFewLands(_)
                | Rewrite::EntersTappedUnlessYouControl(..)
                | Rewrite::EntersTappedUnlessPayLife(_)
                | Rewrite::EnterTappedForCounters(..)
                | Rewrite::RevealOrControlCounter { .. }
                | Rewrite::EntersTappedUnlessRevealOrControl(_)
                | Rewrite::EntersTappedUnlessReveal(_)
                | Rewrite::EntersWithCountersAs(_, Amount::Power(Objects::This), _)
                | Rewrite::EntersWithCounters(
                    _,
                    Amount::Fixed(_)
                    | Amount::X
                    | Amount::Count(
                        Objects::ExiledWithThis
                        | Objects::Matching(Objects::ExiledWithThis, _)
                        | Objects::All {
                            zone: Zone::Battlefield,
                            ..
                        }
                        | Objects::Other(Objects::All {
                            zone: Zone::Battlefield,
                            ..
                        })
                        // "For each creature card in your graveyard": a permanent that enters
                        // from there is still in it, and counts itself.
                        | Objects::All {
                            zone: Zone::Graveyard,
                            ..
                        }
                        | Objects::InZoneOf {
                            zone: Zone::Graveyard | Zone::Hand,
                            ..
                        },
                    )
                    // "X +1/+1 counters, where X is the greatest power among other creatures you
                    // control": counted before the permanent enters.
                    | Amount::Greatest(
                        _,
                        Objects::All {
                            zone: Zone::Battlefield,
                            ..
                        }
                        | Objects::Other(Objects::All {
                            zone: Zone::Battlefield,
                            ..
                        })
                        // "The greatest power among creatures you control and creature cards
                        // in your graveyard": both are read before the permanent enters.
                        | Objects::And(
                            Objects::All {
                                zone: Zone::Battlefield,
                                ..
                            },
                            Objects::InZoneOf {
                                zone: Zone::Graveyard,
                                ..
                            },
                        ),
                    )
                    // "For each loyalty counter on planeswalkers you control", or "for each +1/+1
                    // counter among other creatures you control".
                    | Amount::Counters(
                        Objects::All {
                            zone: Zone::Battlefield,
                            ..
                        }
                        | Objects::Other(Objects::All {
                            zone: Zone::Battlefield,
                            ..
                        }),
                        _,
                    )
                    // "For each other Zombie you control and each Zombie card in your graveyard".
                    | Amount::Sum(
                        Amount::Count(Objects::Other(Objects::All {
                            zone: Zone::Battlefield,
                            ..
                        })),
                        Amount::Count(Objects::InZoneOf {
                            zone: Zone::Graveyard,
                            ..
                        }),
                    )
                    // "For each other red creature you control and ... for each other green creature
                    // you control". A creature that is both counts twice.
                    | Amount::Sum(
                        Amount::Count(Objects::Other(Objects::All {
                            zone: Zone::Battlefield,
                            ..
                        })),
                        Amount::Count(Objects::Other(Objects::All {
                            zone: Zone::Battlefield,
                            ..
                        })),
                    )
                    // The returned permanent's mana value, or "the total mana value of instant and
                    // sorcery cards in your graveyard".
                    | Amount::ManaValue(
                        Objects::Paid(CostAction::ReturnToHand)
                        | Objects::InZoneOf {
                            zone: Zone::Graveyard,
                            ..
                        },
                    )
                    // "X is your life total".
                    | Amount::Life(crate::Players::You)
                    | Amount::Tally(
                        crate::Players::You,
                        crate::Tally::LandsEntered
                        | crate::Tally::InstantsAndSorceriesCast
                        | crate::Tally::CreaturesDied
                        // "X is the amount of life you've gained this turn".
                        | crate::Tally::LifeGained,
                        crate::Span::ThisTurn,
                    )
                    // "X +1/+1 counters, where X is the total life lost by your opponents this
                    // turn".
                    | Amount::Tally(
                        crate::Players::EachOpponent,
                        // Bloodthirst X: the total damage your opponents have been dealt.
                        crate::Tally::LifeLost | crate::Tally::DamageTaken,
                        crate::Span::ThisTurn,
                    )
                    // "For each creature that died this turn", whoever controlled it.
                    | Amount::Tally(
                        crate::Players::EachPlayer,
                        crate::Tally::CreaturesDied,
                        crate::Span::ThisTurn,
                    )
                    | Amount::Paid(PaidAmount::ManaSpent(Objects::This)
                    // "A +1/+1 counter on it for each color of mana spent to cast it".
                    | PaidAmount::ColorsSpent)
                    // "Three +1/+1 counters on it for each {G}{G} spent to cast it".
                    | Amount::DividedBy {
                        of: Amount::Paid(PaidAmount::ColorSpent(Objects::This, _)),
                        by: 1..,
                    }
                    | Amount::Times(
                        _,
                        // "Two +1/+1 counters for each creature that convoked it" (CR 702.51a).
                        Amount::Count(Objects::Convoked)
                        // "Twice X +1/+1 counters".
                        | Amount::X
                        | Amount::Paid(PaidAmount::ColorsSpent)
                        | Amount::DividedBy {
                            of: Amount::Paid(PaidAmount::ColorSpent(Objects::This, _)),
                            by: 1..,
                        },
                    )
                    // "A number of stun counters on it equal to three minus X".
                    | Amount::Difference(Amount::Fixed(_), Amount::X)
                    // "The greatest mana value among cards in exile".
                    | Amount::Greatest(
                        crate::Stat::ManaValue,
                        Objects::All {
                            zone: Zone::Exile, ..
                        },
                    ),
                )
                | Rewrite::Instead
                | Rewrite::MaySkipStepForLife(_)
                | Rewrite::ToHandRevealedUnplayable
                | Rewrite::MayInstead
                | Rewrite::ToLibraryBottom
                | Rewrite::MayToLibraryTop
                | Rewrite::Also
                | Rewrite::Dredge(_)
                | Rewrite::ReturnToBattlefield
                | Rewrite::Choose(..)
                | Rewrite::ChooseByOpponent(_)
                | Rewrite::ChooseOpponentSecretly
                | Rewrite::ChooseNamesWithOpponent { .. }
                | Rewrite::ChooseRandomNumber { .. }
                | Rewrite::ChooseCard(_)
                | Rewrite::ChooseSharedCardType(_)
                | Rewrite::ChooseKeywords { .. }
                | Rewrite::MaySkipTurnToUntap
                | Rewrite::SkipExtraTurn
                | Rewrite::SplitOpponentDraw
                | Rewrite::DrawFromBottom
                | Rewrite::ExileAndTakeTurn
                | Rewrite::RemoveCounterToUntap(_)
                | Rewrite::RemoveAllCountersInsteadOfUntapping(_)
                | Rewrite::Multiply(_)
                | Rewrite::Plus(_)
                | Rewrite::OneThenChangeRule
                | Rewrite::PlusToken(_)
                | Rewrite::PlusTokenTo(..)
                | Rewrite::PlusTokenEach(_)
                | Rewrite::ReplaceWithTokens(_)
                | Rewrite::EntersWithChoiceOfCounters(_)
                | Rewrite::WinFlips
                | Rewrite::FlipTwoIgnoreOne
                | Rewrite::AdditionalVillainousChoice
                | Rewrite::ExtraSpellCopy
                | Rewrite::ExtraDieIgnoreLowest
                | Rewrite::AdjustDie {
                    payment: DieAdjustmentPayment::Life(1..)
                        | DieAdjustmentPayment::RemoveCounter(_),
                    ..
                }
                | Rewrite::PaidRerollOnce(1..)
                | Rewrite::ExchangeDieWithBasePt { sides: 2.. }
                | Rewrite::ExtraPlanarDie
                | Rewrite::AttachToChosenPlayer
                | Rewrite::ScryFirst(_)
                | Rewrite::ExploreTwice
                | Rewrite::DrawFirst(_)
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
                | Rewrite::PreventAll
                | Rewrite::PreventAndRemoveOneCounter(_)
                | Rewrite::PreventAlwaysAndRemoveOneCounter(_)
                | Rewrite::InsteadDamagedPlayerMills
                | Rewrite::InsteadDamagedPlayerExiles
                | Rewrite::CountersOnThisAndDamagedPlayerMills(_)
                | Rewrite::DestroyInsteadOnce
                | Rewrite::InsteadSacrificePermanents
                | Rewrite::DealAndClearPriorDamage
                | Rewrite::PreventAndAddCounters(_)
                | Rewrite::PreventAndPutCounter(_)
                | Rewrite::PreventAndMill(_)
                | Rewrite::MayCreateInstead(_)
                | Rewrite::CreateInstead(_)
                | Rewrite::PreventAndMillTimes { .. }
                | Rewrite::PreventAndBothDrawHalf
                | Rewrite::PreventAndSourceControllerDraws
                | Rewrite::PreventAndGiveToOpponent
                | Rewrite::Regenerate
                | Rewrite::PreventHalfRoundedUp
                | Rewrite::PreventAndExileTop
                | Rewrite::ExileGraveyardOrLose
                | Rewrite::PreventAndExileFromGraveyard
                | Rewrite::PreventAndGainLife
                | Rewrite::PreventAndAddCountersToDamaged(_)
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
                | Rewrite::DamageLifeFloor(_)
                | Rewrite::Minus(_)
                | Rewrite::AsCounters(_)
                | Rewrite::AsCountersOnThis(_)
                | Rewrite::SearchTop(_)
                | Rewrite::MayRevealToLibraryTop
                | Rewrite::EffectDiscardToTop
                | Rewrite::EnterAsCopyWithCounters {
                    count: Amount::X | Amount::Fixed(1..),
                    ..
                }
                | Rewrite::EntersUnless { .. }
                | Rewrite::SacrificeAllFirst(_)
                | Rewrite::CopyOneExilePair { .. }
                | Rewrite::Tribute(_)
                | Rewrite::EntersUnderChosenOpponent
                | Rewrite::EntersUnder(_)
                | Rewrite::EntersAttachedToChosen(_)
                | Rewrite::ChoosePermanent { .. }
                | Rewrite::ExchangeRulesTextWithChosen(_)
                | Rewrite::PutCounterOnControlled { .. }
                | Rewrite::LookAtHand(_)
                | Rewrite::NameFromHands(..)
                | Rewrite::MayAddCounter { .. }
                | Rewrite::RevealAndPutOnBottom
                | Rewrite::RevealAndShuffleIntoLibrary
                | Rewrite::ShuffleIntoLibrary
                | Rewrite::MayCreateCopiesOf(Objects::AttachedTo) => Ok(()),
                Rewrite::ForEach { action, .. } => {
                    if let crate::EntryAction::DiscardForCounters(kinds) = action {
                        super::counters::keyword_kinds(self.face, kinds)
                    } else {
                        Ok(())
                    }
                }
                Rewrite::EntersWithCounterChoice { kinds, count } => {
                    if !matches!(replacement.replaces, Replaced::ThisEnters)
                        || count == 0
                        || count as usize > kinds.len()
                    {
                        Err(Malformed::NoCounters)
                    } else {
                        super::counters::listed_kinds(self.face, kinds)
                    }
                }
                Rewrite::ExtraDieChooseIgnored => Err(Malformed::NotYet(
                    "a die to ignore in every roll: an instruction starts it for the next one",
                )),
                Rewrite::AdjustDie { .. } => Err(Malformed::NotYet(
                    "a change to a die's result for no payment",
                )),
                Rewrite::EntersWithChosenCounters { kinds, count } => {
                    if !matches!(replacement.replaces, Replaced::ThisEnters) || kinds.is_empty() {
                        return Err(Malformed::NoCounters);
                    }
                    match super::counters::listed_kinds(self.face, kinds) {
                        Ok(()) => self.amount(count),
                        Err(error) => Err(error),
                    }
                }
                // The two halves of one sentence, so neither is read without the other.
                Rewrite::ThenSacrifice(filter) => {
                    let Replaced::EntersFor { objects, .. } = replacement.replaces else {
                        return Err(Malformed::EntersWith);
                    };
                    match self.filter(objects) {
                        Ok(()) => self.filter(filter),
                        Err(error) => Err(error),
                    }
                }
                Rewrite::PaidRerollOnce(_) => {
                    Err(Malformed::NotYet("dice rolled again for no payment"))
                }
                Rewrite::EnterWithRolledBasePt { sides: 0 | 1 }
                | Rewrite::ExchangeDieWithBasePt { .. } => Err(Malformed::DieTable),
                Rewrite::EnterAsCopyOf(of) => super::next_enter::static_copies(replacement.replaces, of),
                Rewrite::MayCreateCopiesOf(_) => Err(Malformed::Copy),
                // The one who would create the tokens chooses, for the first of their own turn.
                Rewrite::FirstTokensAsChosenCopies(among) => {
                    if matches!(
                        replacement.replaces,
                        Replaced::Tokens {
                            players: Players::You,
                            first_each_turn: true,
                            of: None,
                        }
                    ) {
                        self.filter(among)
                    } else {
                        Err(Malformed::Copy)
                    }
                }
                Rewrite::ExileSourceAndSetLife(amount)
                | Rewrite::PlusAmount(amount)
                | Rewrite::PreventCounted(amount)
                | Rewrite::AtLeast(amount) => self.amount(amount),
                // What one source deals at one time is put in order only as combat damage is dealt.
                Rewrite::PreventCountedPerSource(amount) => {
                    if let Replaced::Damage(matching) = replacement.replaces
                        && matches!(matching.combat, Some(true))
                    {
                        self.amount(amount)
                    } else {
                        Err(Malformed::PreventionRider)
                    }
                }
                // The question names the player who would be dealt the damage.
                Rewrite::MayPreventCounted(amount) => {
                    if let Replaced::Damage(matching) = replacement.replaces
                        && matches!(matching.to, Some(crate::Recipients::Players(_)))
                    {
                        self.amount(amount)
                    } else {
                        Err(Malformed::PreventionRider)
                    }
                }
                Rewrite::PreventAndRemoveCounters(_, None)
                | Rewrite::PreventAndRemoveUpTo(_)
| Rewrite::PreventOnePerCounterRemoved(_)
                | Rewrite::PreventRemoveAndCreateTokens(..)
                | Rewrite::PreventRemoveAndDistribute { .. } => {
                    if matches!(replacement.replaces, Replaced::DamageToThis) {
                        Ok(())
                    } else {
                        Err(Malformed::PreventionRider)
                    }
                }
                Rewrite::PreventAndTrigger(then)
                | Rewrite::PreventAndRemoveCounters(_, Some(then)) => {
                    if matches!(replacement.replaces, Replaced::DamageToThis)
                        && super::prevention::reflexive(self.face, then)
                    {
                        Ok(())
                    } else {
                        Err(Malformed::PreventionRider)
                    }
                }
                Rewrite::EntersWithCounters(
                    _,
                    amount @ (Amount::Times(_, Amount::Count(objects))
                    | Amount::Plus(_, Amount::Count(objects))
                    | Amount::Most(crate::Players::EachPlayer, Amount::Count(objects))),
                ) if matches!(replacement.replaces, Replaced::ThisEnters)
                    && matches!(
                        objects,
                        Objects::All { zone: Zone::Battlefield, .. }
                            | Objects::Other(Objects::All { zone: Zone::Battlefield, .. })
                    ) => self.amount(amount),
                Rewrite::EntersWithCounters(_, amount @ Amount::Toughness(objects))
                    if matches!(replacement.replaces, Replaced::ThisEnters)
                        && matches!(
                            objects,
                            Objects::All { zone: Zone::Battlefield, .. }
                                | Objects::Other(Objects::All { zone: Zone::Battlefield, .. })
                        ) =>
                {
                    self.amount(amount)
                }
                // "Two +1/+1 counters on it for each time it was kicked".
                // "Two +1/+1 counters on it for each creature sacrificed this way", and "X +1/+1
                // counters on it, where X is the total mana value of all cards revealed this way".
                Rewrite::EntersWithCounters(
                    _,
                    Amount::Paid(PaidAmount::SacrificedForSpell)
                    | Amount::Times(_, Amount::Paid(PaidAmount::SacrificedForSpell))
                    | Amount::NotedOnSpell(_)
                    // What the setup noted the permanent's controller drafted.
                    | Amount::RemovedFromDraft(_)
                    | Amount::HighestNotedInDraft(_),
                )
                // "Roll X d6. It enters with a number of +1/+1 counters on it equal to the total".
                | Rewrite::EnterWithRolledCounters(crate::ReplacementRoll {
                    count: Amount::Fixed(1..) | Amount::X,
                    sides: 2..,
                })
                // "Roll a six-sided die twice. Its base power becomes the first result".
                | Rewrite::EnterWithRolledBasePt { sides: 2.. }
                    if matches!(replacement.replaces, Replaced::ThisEnters) => Ok(()),
                Rewrite::EntersWithCounters(
                    _,
                    Amount::Paid(PaidAmount::TimesKicked) | Amount::Times(_, Amount::Paid(PaidAmount::TimesKicked)),
                ) => self.kicked_counters(),
                // "Two +1/+1 counters on it for each time you've cast your commander from the
                // command zone this game".
                Rewrite::EntersWithCounters(
                    _,
                    amount @ (Amount::CommanderCasts(Players::You)
                    | Amount::Times(_, Amount::CommanderCasts(Players::You))),
                ) if matches!(replacement.replaces, Replaced::ThisEnters) => self.amount(amount),
                // "For each other spell cast this turn" (`Amount::OTHER_SPELLS_CAST_BY_ANYONE`).
                Rewrite::EntersWithCounters(
                    _,
                    amount @ Amount::If {
                        condition: crate::Condition::Is(Objects::This, crate::Filter::WasCast),
                        then: Amount::Difference(
                            Amount::Tally(
                                Players::EachPlayer,
                                crate::Tally::SpellsCast,
                                crate::Span::ThisTurn,
                            ),
                            Amount::Fixed(1),
                        ),
                        otherwise: Amount::Tally(
                            Players::EachPlayer,
                            crate::Tally::SpellsCast,
                            crate::Span::ThisTurn,
                        ),
                    },
                ) if matches!(replacement.replaces, Replaced::ThisEnters) => self.amount(amount),
                // Count the creature types on the battlefield before the others enter.
                Rewrite::EntersWithCounters(
                    _,
                    amount @ Amount::Distinct(
                        Quality::CreatureType,
                        Objects::All { zone: Zone::Battlefield, .. },
                    ),
                ) if matches!(
                    replacement.replaces,
                    Replaced::Enters {
                        not_cast: false,
                        ..
                    } | Replaced::EntersNotCastFromHand(_)
                ) => {
                    self.amount(amount)
                }
                // "Equal to the greatest number of cards an opponent has drawn this turn".
                Rewrite::EntersWithCounters(
                    _,
                    amount @ Amount::Most(_, Amount::Tally(_, crate::Tally::CardsDrawn, _)),
                ) if matches!(replacement.replaces, Replaced::ThisEnters) => self.amount(amount),
                // "For each opponent who lost life this turn": its players and condition.
                Rewrite::EntersWithCounters(_, amount @ Amount::PlayersWho(..)) => {
                    self.amount(amount)
                }
                // "For each mana from a Treasure spent to cast them", "for each mana from an
                // artifact source spent to cast it": of the permanent entering. "Equal to this
                // creature's toughness": of the permanent that says it.
                // One of each kind of counter on this permanent.
                Rewrite::WithEachCounterKindOn(Objects::This)
                | Rewrite::EntersWithCounters(
                    _,
                    Amount::Paid(PaidAmount::ManaSpentFrom {
                        objects: Objects::Those,
                        ..
                    }
                    | PaidAmount::ManaSpentFromType {
                        objects: Objects::Those,
                        ..
                    })
                    | Amount::Power(Objects::This)
                    | Amount::Toughness(Objects::This)
                    | Amount::Counters(Objects::This, _),
                ) if matches!(
                    replacement.replaces,
                    Replaced::Enters {
                        not_cast: false,
                        ..
                    }
                ) =>
                {
                    Ok(())
                }
                // "For each different mana cost among nonland cards in your graveyard".
                Rewrite::EntersWithCounters(
                    _,
                    amount @ Amount::Distinct(
                        Quality::ManaCost,
                        Objects::InZoneOf {
                            zone: Zone::Graveyard,
                            players: Players::You,
                            ..
                        },
                    ),
                ) if matches!(replacement.replaces, Replaced::ThisEnters) => self.amount(amount),
                // "X +1/+1 counters on it, where X is the discarded card's mana value".
                Rewrite::EntersWithCounters(
                    _,
                    Amount::ManaValue(Objects::Paid(CostAction::Discard)),
                ) if matches!(replacement.replaces, Replaced::ThisEnters)
                    && self.face.discard_counted_as_it_enters().is_some() =>
                {
                    Ok(())
                }
                // The counters are any that it could enter with alone.
                Rewrite::EntersWithCountersAnd(kind, amount, _)
                    if matches!(replacement.replaces, Replaced::ThisEnters) =>
                {
                    self.rewritten(Some(&crate::Replacement::enters_with_counters(kind, amount)))
                }
                Rewrite::EntersWithCountersAndAbility(_, _, grant)
                    if grant.index() >= self.face.grants.len() =>
                {
                    Err(Malformed::Grant)
                }
                // Only a kicked permanent: one that enters as a copy of another card was not kicked,
                // so the ability is always one its own card lists.
                Rewrite::EntersWithCountersAndAbility(kind, amount, _)
                    if matches!(replacement.replaces, Replaced::ThisEnters)
                        && matches!(
                            self.ability.condition(),
                            Some(crate::Condition::Paid(
                                crate::CastingKind::Kicker | crate::CastingKind::SecondKicker
                            ))
                        ) =>
                {
                    self.rewritten(Some(&crate::Replacement::enters_with_counters(kind, amount)))
                }
                // "It becomes a 7/7 Dinosaur creature in addition to its other types."
                Rewrite::EnterModified(changes @ [_, ..])
                    if matches!(replacement.replaces, Replaced::Enters { not_cast: false, .. })
                        && gives_types(changes) =>
                {
                    Ok(())
                }
                Rewrite::EntersWithCounters(..)
                | Rewrite::EnterWithRolledCounters(_)
                | Rewrite::EnterWithRolledBasePt { .. }
                | Rewrite::EnterModified(_)
                | Rewrite::EntersWithCountersAs(..)
                | Rewrite::EntersWithCountersAnd(..)
                | Rewrite::EntersWithCountersAndAbility(..)
                | Rewrite::WithEachCounterKindOn(_)
                | Rewrite::EnterAsCopyWithCounters { .. } => {
                    Err(Malformed::EntersWith)
                }
                // Madness's discard works in the hand, and only with a madness cost to cast for.
                Rewrite::Madness => self.madness(),
            },
            None => Ok(()),
        }
    }
}

/// Refuses a damage source that asks what a spell targets in any way but "targets this
/// permanent": the spell is resolving, and remembers no more than which objects it targets.
const fn targeting_source(replaces: Replaced) -> Checked {
    let Replaced::Damage(matching) = replaces else {
        return Ok(());
    };
    if !matching.source.reads_spell_targets() {
        return Ok(());
    }
    // The two read the permanent from differently encoded values of X.
    if matching.source.reads_block() || matching.source.chosen_values() > 0 {
        return Err(Malformed::NotYet(
            "a damage source that asks what it targets and what is in a block or was chosen",
        ));
    }
    let parts = if let Filter::All(parts) = &matching.source {
        *parts
    } else {
        std::slice::from_ref(&matching.source)
    };
    let mut i = 0;
    while i < parts.len() {
        if parts[i].reads_spell_targets()
            && !matches!(
                parts[i],
                Filter::Targets {
                    what: crate::Recipients::Permanents(Objects::This),
                    only: false,
                }
            )
        {
            return Err(Malformed::NotYet(
                "a damage source by what it targets, other than \"spells that target it\"",
            ));
        }
        i += 1;
    }
    Ok(())
}
