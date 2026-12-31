//! Which amounts a layer can read as it applies the effect of a static ability.
//!
//! Implements: none. Checks whether the engine supports the amount of a static ability.

use super::filters::read_when;
use super::graveyards::{
    GraveyardScope, HandScope, exiled_owned, graveyard_cards, graveyards_with,
    most_in_an_opponents_hand, other_graveyard_cards,
};
use super::namesakes::{
    counted_for_each, counts_named_as_exiled, others_than_it, permanents_or_others,
};
use super::{LifeThreshold, Settled, Unapplied, host_attacking};
use crate::filter::foretold_you_own;
use crate::query::ExiledCards;
use vellum_card::{Amount, NameMetric, Objects, PaidAmount, Stat, Zone};

/// Refuses an amount the layers cannot read as they apply: they have each permanent's
/// characteristics and controller as the layers before left them, and the card types of the
/// cards in graveyards, which no layer changes.
#[allow(
    clippy::match_wildcard_for_single_variants,
    reason = "the guards pick amounts by shape"
)]
pub(super) fn read_as_the_layer_applies(
    amount: &Amount,
    settled: Settled,
) -> Result<(), Unapplied> {
    match *amount {
        Amount::Times(_, amount)
        | Amount::Plus(_, amount)
        | Amount::AtMost(_, amount)
        | Amount::DividedBy { of: amount, .. }
        | Amount::Half { of: amount, .. } | Amount::Fraction { of: amount, .. } => read_as_the_layer_applies(amount, settled),
        Amount::Sum(a, b) => {
            read_as_the_layer_applies(a, settled)
                .and_then(|()| read_as_the_layer_applies(b, settled))
        }
        // "X or ... toughness minus 1, whichever is smaller", said as what one is over the other.
        Amount::Difference(a, b) if settled == Settled::BasePt => {
            read_as_the_layer_applies(a, settled)
                .and_then(|()| read_as_the_layer_applies(b, settled))
        }
        // The toughness that the rest of layer 7c left ([`super::reads_own_toughness`]).
        Amount::Toughness(Objects::Those) if settled == Settled::BasePt => Ok(()),
        ref sized if let Some((theirs, controlled)) = host_attacking(sized) => {
            if read_when(theirs, settled) && read_when(controlled, settled) {
                Ok(())
            } else {
                Err(Unapplied::Amount)
            }
        }
        Amount::Greatest(Stat::ManaValue, &Objects::And(a, b)) => {
            read_as_the_layer_applies(&Amount::Greatest(Stat::ManaValue, a), settled)
                .and_then(|()| read_as_the_layer_applies(&Amount::Greatest(Stat::ManaValue, b), settled))
        }
        // The permanents a filter accepts, or those of them other than the permanent with the
        // ability.
        Amount::Count(objects)
        // The basic land types among them, which layer 4 settles, their colors, which layer 5
        // does, and their names, which no layer after the third changes.
        | Amount::Distinct(
            vellum_card::Quality::Color
            | vellum_card::Quality::BasicLandType
            | vellum_card::Quality::Name,
            objects,
        )
        // The greatest mana value among them, which only copy effects change (see CR 202.3).
        | Amount::Greatest(Stat::ManaValue, objects)
            if permanents_or_others(objects).is_some_and(|f| read_when(f, settled)) => Ok(()),
        // Their total mana value: "the total mana value of other creatures you control".
        Amount::ManaValue(ref objects)
            if permanents_or_others(objects).is_some_and(|f| read_when(f, settled)) => Ok(()),
        // A counter's change marks the results stale while an amount counts the counters on them
        // ([`Inputs::ANY_COUNTERS`]).
        Amount::UnlockedDoors(&Objects::All {
            zone: Zone::Battlefield,
            filter,
        })
        | Amount::Counters(
            Objects::All {
                zone: Zone::Battlefield,
                filter,
            },
            _,
        ) if read_when(filter, settled) => Ok(()),
        // "For each +1/+1 counter on other creatures you control", other than the permanent
        // the ability affects.
        Amount::Counters(objects, _)
            if others_than_it(&objects).is_some_and(|filter| read_when(filter, settled)) =>
        {
            Ok(())
        }
        // A devotion counts the mana costs of the permanents the controller controls: copy
        // effects, the only ones that change a mana cost, apply before every layer. The
        // counters on the permanent with the ability ("for each +1/+1 counter on this
        // Equipment") change in no layer, and adding or removing them marks the results stale
        // ([`Inputs::COUNTERS`]). Nor does any layer change the controller's life total, and
        // a life change marks the results stale while a permanent reads it
        // ([`Inputs::LIFE`]). A tally of this turn changes only as something happens or the
        // turn begins, and each change marks the results stale while a static ability reads
        // one ([`crate::trackers::Tallies::in_layers`], [`Inputs::TURN`]): Greven, Predator
        // Captain's "+X/+0, where X is the life you've lost this turn".
        // Nor does a layer change the controller's speed, and a change of it marks the results
        // stale ([`State::set_speed`](crate::State::set_speed)): Samut, the Driving Force's
        // "+X/+0, where X is your speed".
        // Nor does a layer complete a dungeon, and completing one marks the results stale
        // ([`State::complete_dungeon`](crate::State::complete_dungeon)). The same is true of
        // casting a commander ([`State::count_commander_cast`](crate::State::count_commander_cast)).
        // No layer changes the mana value of the permanent with the ability, as in "Equipped creature
        // gets +X/+0, where X is this Equipment's mana value", or of each permanent the ability
        // affects, and layer 4 has settled the creature types of those. Layers 2 and 4 have settled the creatures the
        // controller's party counts too: Ravager's Mace's "+1/+0 for each creature in your party".
        Amount::Fixed(_)
        | Amount::ManaValue(Objects::This | Objects::Those | Objects::ExiledWithThis)
        | Amount::CreatureTypesOf(Objects::Those)
        // The abilities each permanent has are settled by layer 6 (see CR 613.1f).
        | Amount::BushidoPoints(Objects::Those)
        // Each attack marks the results stale (`State::count_attack`).
        | Amount::AttacksThisTurn(Objects::Those)
        // Each note marks the results stale (`State::note_exiled_mana_value`).
        | Amount::GreatestExiledThisTurn(Objects::This)
        | Amount::LargestStoredResultGroup(Objects::This)
        // No layer changes what is on a sticker, and putting one on an object marks the results stale
        // (`State::put_sticker`). Only a resolving ability has a letter chosen before.
        | Amount::NameStickers {
            on: Some(Objects::This),
            metric:
                NameMetric::UniqueVowels
                | NameMetric::Letter(_)
                | NameMetric::AtLeast(_)
                | NameMetric::AtMost(_)
                | NameMetric::Count,
        }
        // The counters on what created the token (see CR 201.5a), stale as a counter changes
        // ([`Inputs::ANY_COUNTERS`]) or that permanent leaves.
        | Amount::Counters(Objects::This | Objects::Those | Objects::Creator, _)
        | Amount::Life(vellum_card::Players::You)
        // No layer changes a player's mana, and adding or spending some marks the results stale
        // ([`Inputs::UNSPENT_MANA`]).
        | Amount::UnspentManaOf(vellum_card::Players::You, _)
        | Amount::Speed(vellum_card::Players::You)
        | Amount::Party(vellum_card::Players::You)
        | Amount::CompletedDungeonsDistinct(vellum_card::Players::You)
        // A player leaving the game marks the results stale ([`State::mark_left`](crate::State::mark_left)):
        // "+1/+0 for each opponent you have".
        | Amount::PlayerCount(vellum_card::Players::EachOpponent)
        | Amount::PlayersLost | Amount::RemovedFromDraft(_) | Amount::HighestNotedInDraft(_)
        | Amount::CommanderCasts(vellum_card::Players::You)
        | Amount::GreatestCommanderManaValue(vellum_card::Players::You)
        // No layer changes the counters a player has, and a change of them marks the results stale
        // ([`Inputs::PLAYER_COUNTERS`]): "+1/+1 for each poison counter your opponents have".
        | Amount::PlayerCounters(vellum_card::Players::You | vellum_card::Players::EachOpponent, _)
        | Amount::Devotion {
            players: vellum_card::Players::You,
            ..
        }
        | Amount::Tally(
            vellum_card::Players::You
            | vellum_card::Players::EachOpponent
            | vellum_card::Players::EachPlayer,
            _,
            vellum_card::Span::ThisTurn,
        )
        // "The number of colors among the exiled cards used to craft it": a change to which cards
        // those are marks the results stale while a permanent reads them ([`Inputs::LINKED`]), as
        // "the exiled card's mana value" does above.
        | Amount::Distinct(vellum_card::Quality::Color, Objects::ExiledWithThis)
        // "For each counter on it", of the permanent with the ability or the one it is attached
        // to: no layer changes its counters, and a change of them or of the attachment marks the
        // results stale ([`Inputs::ANY_COUNTERS`]).
        | Amount::AllCounters(Objects::This | Objects::AttachedTo)
        // "For each of its colors", of that permanent or of each one the ability affects: layer 5
        // has settled them by layer 7, and the attachment marks the results stale.
        | Amount::ColorsOf(Objects::AttachedTo | Objects::Those)
        // "The number of creatures it devoured", which is settled as the permanent enters.
        | Amount::Devoured(Objects::This)
        // "The life paid as it entered", which the permanent remembers from then on.
        | Amount::Paid(PaidAmount::EntryLifePaid(Objects::This)) => Ok(()),
        // "The total power of the exiled cards used to craft it", "the exiled creature card's
        // toughness" and "the number of cards exiled with it", stale with the same input.
        Amount::Power(ref objects) | Amount::Toughness(ref objects) | Amount::Count(&ref objects)
            if ExiledCards::of(objects).is_some() =>
        {
            Ok(())
        }
        // "Each other creature you control with the same name as that creature", "each Equipment
        // attached to it", "the number of other Skeletons you control".
        Amount::Count(objects)
            if counted_for_each(objects, &|part| read_when(part, settled)) == Some(true) =>
        {
            Ok(())
        }
        // "Each land on the battlefield with the same name as the exiled card".
        Amount::Count(objects) if counts_named_as_exiled(objects, &|part| read_when(part, settled)) => {
            Ok(())
        }
        // Cards in graveyards have no layer results: their type lines are their cards'.
        // A move into or out of a graveyard marks the results stale while a permanent
        // reads them ([`Inputs::GRAVEYARDS`]).
        Amount::Count(objects) | Amount::Greatest(Stat::ManaValue | Stat::Power, objects)
            if graveyard_cards(objects).is_some() =>
        {
            Ok(())
        }
        // "The number of other creature cards in your graveyard", without the card itself.
        Amount::Count(objects) if other_graveyard_cards(objects).is_some() => Ok(()),
        // No layer changes a mana cost, and the arms above say when each set of objects is read.
        Amount::ManaSymbols { ref objects, .. }
            if *objects == Objects::Those
                || graveyard_cards(objects).is_some()
                || permanents_or_others(objects).is_some_and(|f| read_when(f, settled)) =>
        {
            Ok(())
        }
        // Cards in hands: a move into or out of a hand marks the results stale while a permanent
        // reads them ([`Inputs::HAND`]).
        Amount::Count(objects) if HandScope::of(objects).is_some() => Ok(()),
        ref most if most_in_an_opponents_hand(most) => Ok(()),
        // "For each graveyard with seven or more cards in it", stale as a count of cards there is.
        ref graveyards if graveyards_with(graveyards).is_some() => Ok(()),
        // "For each opponent whose life total is less than half their starting life total": a life
        // change marks the results stale ([`Inputs::LIFE`]).
        ref counted if LifeThreshold::of(counted).is_some() => Ok(()),
        // The cards you or your opponents own in exile: a move into or out of exile marks the
        // results stale while a permanent counts them ([`Inputs::EXILE`]).
        Amount::Count(objects)
            if exiled_owned(objects).is_some() || foretold_you_own(objects) =>
        {
            Ok(())
        }
        Amount::Distinct(vellum_card::Quality::CardType, objects)
            if GraveyardScope::of(objects).is_some() =>
        {
            Ok(())
        }
        Amount::X
        | Amount::ThatMany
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
        | PaidAmount::ColorSpent(..) | PaidAmount::ManaSpent(_))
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
        | Amount::MatchingManaValues(_)
        | Amount::AllPlayerCounters(_)
        | Amount::ManaValue(_)
        | Amount::TotalToxic(_)
        | Amount::StickerTotal { .. }
        | Amount::BushidoPoints(_)
        | Amount::ColorsOf(_)
        | Amount::ChosenColorsOf(_)
        | Amount::CreatureTypesOf(_)
        | Amount::NotedTypes(_)
        | Amount::NameStickers { .. }
        | Amount::TypeWordCount(_)
        | Amount::GenericInCost(_)
        | Amount::Counters(..)
        | Amount::AllCounters(_)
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
        | Amount::Tally(..)
        | Amount::TimesResolvedThisTurn
        | Amount::SpellsCastBefore
        | Amount::YourInstantsAndSorceriesCastBefore
        | Amount::InstantsAndSorceriesCastBefore
        | Amount::GreatestDamageThisTurn
        | Amount::ModesChosen
        | Amount::TriggeringX
        | Amount::TriggeringTargets
        | Amount::PermanentAndSpellColorsThisTurn
        | Amount::ChosenNumber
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
        | Amount::Difference(..)
        | Amount::AbsoluteDifference(..)
        | Amount::DieResult
        | Amount::WereAttached(_)
        | Amount::AttachedToRecipient(_)
        | Amount::WerePermanents(_)
        | Amount::Greatest(..)
        | Amount::Least(..)
        | Amount::Distinct(..)
        | Amount::Party(_) => Err(Unapplied::Amount),
    }
}
