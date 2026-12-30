//! The filters of the objects a cost or an instruction asks a player to choose.

use super::Operands;
use crate::cost::{Chosen, Cost, CostPart};
use crate::effect::{ChoiceEffect, CounterChoice, LinkedChoice, Objects, Players, Recipients};
use crate::filter::Filter;

/// The filter of the objects a cost is paid with, where it is such a cost: what an
/// [`crate::Effect::Unless`] may have its player discard, or an [`crate::Effect::MayPay`] may have its player
/// tap. Of a choice of costs, as forage is, the one that says which objects pay it: a Food.
pub(super) const fn chosen_for(cost: &Cost) -> Option<&Filter> {
    match cost.parts() {
        [CostPart::Chosen(_, Chosen { filter, .. })] => Some(filter),
        [CostPart::OneOf(costs)] => chosen_among(costs),
        _ => None,
    }
}

/// [`chosen_for`] of a choice of `costs`, the first that names the objects that pay it.
#[cold]
#[inline(never)]
const fn chosen_among(costs: &[Cost]) -> Option<&Filter> {
    let mut i = 0;
    while i < costs.len() {
        if let Some(filter) = chosen_for(&costs[i])
            && !matches!(filter, Filter::Any)
        {
            return Some(filter);
        }
        i += 1;
    }
    None
}

/// Whether each player takes part in a choice that holds nothing else.
const fn asks_each_player(choice: &ChoiceEffect) -> bool {
    matches!(
        choice,
        ChoiceEffect::BalanceToFewest
            | ChoiceEffect::BidLife
            | ChoiceEffect::RedistributeLifeTotals
            | ChoiceEffect::EachPlayerSecretlyChoosesNumber
            | ChoiceEffect::EachPlayerRevealsSecretNumber
    )
}

/// The operands of a choice that holds more than one list of them reads: one that ends in a
/// sacrifice and reads two filters, [`ChoiceEffect::SacrificeByFilters`] and
/// [`ChoiceEffect::ChooseByTypeSacrificeRest`], [`ChoiceEffect::DealDividedDamage`],
/// [`ChoiceEffect::RevealForDestroyed`], [`ChoiceEffect::MayRevealAnyNumberFromHand`],
/// [`ChoiceEffect::RevealHandAndTopChooseBottom`], [`ChoiceEffect::BalanceToFewest`], or one of
/// the keeps, exchanges and copies after it.
#[allow(clippy::too_many_lines, reason = "one check per choice variant")]
pub(super) const fn held(choice: &ChoiceEffect) -> Operands<'_> {
    if let ChoiceEffect::KeepAmountSacrificeRest {
        players,
        among,
        count,
    } = choice
    {
        return Operands::of_players(players)
            .filter(Some(among))
            .amount(count);
    }
    if let ChoiceEffect::KeepInHandDiscardRest { player, count } = choice {
        return Operands::of_players(player).amount(count);
    }
    if let ChoiceEffect::ClaimFromNext { among, .. } = choice {
        return Operands::of_players(&Players::EachPlayer).filter(Some(among));
    }
    if let ChoiceEffect::EachChoosesByType { of, .. } = choice {
        return Operands::of_players(of);
    }
    if let ChoiceEffect::ExchangeChosenControl { between, among } = choice {
        return Operands::of_players(between).filter(Some(among));
    }
    if let ChoiceEffect::CreateCopiesForControllers { of }
    | ChoiceEffect::CreateCopyOfOne { among: of }
    | ChoiceEffect::VoteForOne { among: of }
    | ChoiceEffect::OpponentsBidForExiled { among: of } = choice
    {
        return Operands::of_objects(of);
    }
    if let ChoiceEffect::MayCopyCardThatLeft {
        objects, matching, ..
    } = choice
    {
        return Operands::of_objects(objects).filter(Some(matching));
    }
    if let ChoiceEffect::CastWithinOrHand { card, ceiling } = choice {
        return Operands::of_objects(card).amount(ceiling);
    }
    if let ChoiceEffect::CastCounteredInExile = choice {
        return Operands::of_objects(&Objects::Those);
    }
    if let ChoiceEffect::SacrificeFromHitThenReveal = choice {
        return Operands::of_objects(&Objects::Carried);
    }
    if let ChoiceEffect::KeepSharingWithChosen = choice {
        return Operands::of_players(&Players::EachPlayer)
            .filter(Some(&Filter::Types(crate::Types::CREATURE)));
    }
    if let ChoiceEffect::Counters(CounterChoice::PutChosenCounterKind { objects, count, .. }) =
        choice
    {
        return Operands::of_objects(objects).amount(count);
    }
    if let ChoiceEffect::GuessAbove { player, over } = choice {
        return Operands::of_players(player).amount(over);
    }
    if let ChoiceEffect::EachPlayerChoosesOneOfEach { players, .. } = choice {
        return Operands::of_players(players);
    }
    if let ChoiceEffect::SeparateEachChosenByOpponent { among } = choice {
        return Operands::of_players(&Players::EachPlayer).filter(Some(among));
    }
    if let ChoiceEffect::ChooseOneOfEach { .. } = choice {
        return Operands::of_players(&Players::You);
    }
    if let ChoiceEffect::ChooseUntilUnpaid { chooser, among, .. } = choice {
        return Operands::of_players(chooser).objects(among);
    }
    if let ChoiceEffect::RevealForDestroyed { matching } = choice {
        return Operands::of_objects(&Objects::DestroyedBySpell).filter(Some(matching));
    }
    if let ChoiceEffect::Linked(linked) = choice {
        return match linked {
            LinkedChoice::ShuffleThenRevealOne { shuffled, matching } => Operands {
                also: Some(matching),
                ..Operands::of_players(&Players::EachPlayer).filter(Some(shuffled))
            },
            LinkedChoice::ExileByCardType { player, .. } => Operands::of_players(player),
        };
    }
    if let ChoiceEffect::MayRevealAnyNumberFromHand { filter } = choice {
        return Operands::of_players(&Players::You).filter(Some(filter));
    }
    if let ChoiceEffect::PutTappedFromEither { player, filter, .. } = choice {
        return Operands::of_players(player).filter(Some(filter));
    }
    if let ChoiceEffect::RevealHandAndTopChooseBottom { player }
    | ChoiceEffect::ExileOneOfOwn { player, .. }
    | ChoiceEffect::OneOfBy { player, .. }
    | ChoiceEffect::ChooseWithMostLife(player)
    | ChoiceEffect::NameCardOpponentGuessesInHand { guesser: player }
    | ChoiceEffect::GuessChosenManaValue { player, .. }
    | ChoiceEffect::AlternateExileFromHand { player } = choice
    {
        return Operands::of_players(player);
    }
    if let ChoiceEffect::KeepInGraveyardExileRest { players, .. }
    | ChoiceEffect::SacrificeInChosenOrder { players, .. }
    | ChoiceEffect::CollectOptions { players, .. }
    | ChoiceEffect::ExileThroughValue { players, .. } = choice
    {
        return Operands::of_players(players);
    }
    if asks_each_player(choice) {
        return Operands::of_players(&Players::EachPlayer);
    }
    if let ChoiceEffect::SeparatePermanentsRandom { among, .. } = choice {
        return Operands::of_players(&Players::EachPlayer).filter(Some(among));
    }
    if let ChoiceEffect::ReturnOneOf { player, among } = choice {
        return Operands::of_players(player).objects(among);
    }
    if let ChoiceEffect::ReturnByPermanentType { player } = choice {
        return Operands::of_players(player);
    }
    if let ChoiceEffect::ReturnWithinPower { among, most } = choice {
        return Operands::of_objects(among).amount(most);
    }
    if let ChoiceEffect::EachPlayerChoosesCreatureType { among }
    | ChoiceEffect::EachPlayerChoosesCreatureTypeSparing { among } = choice
    {
        return Operands::NONE.filter(Some(among));
    }
    if let ChoiceEffect::DealDividedDamage {
        from,
        among,
        chooser,
        amount,
    } = choice
    {
        return Operands {
            to: Some(among),
            ..Operands::of_players(chooser).objects(from).amount(amount)
        };
    }
    if let ChoiceEffect::ChooseByTypeSacrificeRest {
        players,
        choose_from,
        among,
        ..
    } = choice
    {
        return Operands {
            also: Some(choose_from),
            ..Operands::of_players(players).filter(Some(among))
        };
    }
    let ChoiceEffect::SacrificeByFilters { players, filters } = choice else {
        return Operands::NONE;
    };
    match filters {
        [first, second, ..] => Operands {
            also: Some(second),
            ..Operands::of_players(players).filter(Some(first))
        },
        _ => Operands::of_players(players).filter(filters.first()),
    }
}

/// The operands of a choice that acts on recipients of counters.
pub(super) const fn to_recipients(to: &Recipients) -> Operands<'_> {
    Operands {
        to: match to {
            Recipients::Permanents(objects)
            | Recipients::AttackedBy(objects)
            | Recipients::Both(_, objects) => Some(objects),
            Recipients::Players(_)
            | Recipients::PlayersWho(..)
            | Recipients::RandomOpponent
            | Recipients::TargetAndCreatures(_) => None,
        },
        players: match to {
            Recipients::Players(players)
            | Recipients::Both(players, _)
            | Recipients::PlayersWho(players, _) => Some(players),
            Recipients::Permanents(_)
            | Recipients::AttackedBy(_)
            | Recipients::RandomOpponent
            | Recipients::TargetAndCreatures(_) => None,
        },
        ..Operands::NONE
    }
}
