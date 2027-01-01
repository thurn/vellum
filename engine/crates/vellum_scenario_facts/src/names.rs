//! The names the facts give players, objects, amounts and rules, from their enum variants.

use std::fmt::Debug;

use serde_json::Value;
use vellum_card::{Amount, Comparison, Condition, Governed, Objects, Players};

use super::Shape;

/// The rule an instruction changes. A permission to cast from the top of a library for life has
/// a name of its own: the life is the only way to pay there, so the oracles ask nothing of it.
pub(crate) fn rule_fact(what: &Governed) -> String {
    if let Governed::CastFromLibraryTop { pay_life: true, .. } = what {
        "CastFromLibraryTopForLife".to_owned()
    } else {
        variant(what)
    }
}

pub(crate) fn players_name(players: &Players, shape: &Shape) -> String {
    match *players {
        Players::ThatPlayer => shape
            .that_player
            .clone()
            .unwrap_or_else(|| "ThatPlayer".to_owned()),
        Players::Target(i) => format!("Target {}", i.get()),
        Players::YouAndTarget(i) => format!("YouAndTarget {}", i.get()),
        Players::LostLifeThisTurn => "LostLifeThisTurn".to_owned(),
        Players::AttackedThisTurn => "AttackedThisTurn".to_owned(),
        Players::ControllerWhenBlockedBy { attacker, blocker } => format!(
            "ControllerWhenBlockedBy {} {}",
            objects_name(attacker),
            objects_name(blocker)
        ),
        Players::TargetOrController(i) => format!("TargetOrController {}", i.get()),
        Players::ControllerOf(objects) => format!("ControllerOf {}", objects_name(&objects)),
        Players::OpponentsOfController(objects) => {
            format!("OpponentsOfController {}", objects_name(&objects))
        }
        Players::OwnerOf(objects) => format!("OwnerOf {}", objects_name(&objects)),
        Players::Enchanted => "Enchanted".to_owned(),
        Players::DefendingPlayer => "DefendingPlayer".to_owned(),
        Players::GiftRecipient => "GiftRecipient".to_owned(),
        Players::ModeChooser => "ModeChooser".to_owned(),
        Players::Chosen => "Chosen".to_owned(),
        Players::YouAndChosen => "YouAndChosen".to_owned(),
        Players::YouAndThatPlayer => "YouAndThatPlayer".to_owned(),
        Players::YouAndDefendingPlayer => "YouAndDefendingPlayer".to_owned(),
        Players::YouAndAttacked => "YouAndAttacked".to_owned(),
        Players::OneOfChosen => "OneOfChosen".to_owned(),
        Players::OtherChosen => "OtherChosen".to_owned(),
        Players::WhoChose(place) => format!("WhoChose {place}"),
        Players::ChosenForCost => "ChosenForCost".to_owned(),
        Players::RightOfController => "RightOfController".to_owned(),
        Players::NextSeated(players, left) => {
            let side = if left { "Left" } else { "Right" };
            format!("NextSeated{side} {}", players_name(players, shape))
        }
        Players::MostLife => "MostLife".to_owned(),
        Players::NotedInDraft(_) => "NotedInDraft".to_owned(),
        Players::LeastLife => "LeastLife".to_owned(),
        Players::Who(players, _) => format!("Who {}", players_name(players, shape)),
        Players::SubgameNonwinners => "SubgameNonwinners".to_owned(),
        Players::ClashOpponent => "ClashOpponent".to_owned(),
        Players::Unable => "Unable".to_owned(),
        Players::OpponentsUnable => "OpponentsUnable".to_owned(),
        Players::SacrificedThisWay => "SacrificedThisWay".to_owned(),
        Players::DamagedThisWay => "DamagedThisWay".to_owned(),
        Players::DamagedOpponents => "DamagedOpponents".to_owned(),
        Players::VotingWithYou(with) => format!("VotingWithYou {with}"),
        Players::YouAnd(players) => format!("YouAnd {}", players_name(players, shape)),
        Players::Unpaid => "Unpaid".to_owned(),
        Players::HighestRollers => "HighestRollers".to_owned(),
        Players::WithNumber(rank) => format!("WithNumber {}", variant(&rank)),
        Players::DidntDiscard(_) => "DidntDiscard".to_owned(),
        Players::DidntDiscardCount { count, .. } => format!("DidntDiscardCount {count}"),
        Players::DealtCombatDamageByThisThisTurn => "DealtCombatDamageByThisThisTurn".to_owned(),
        Players::AttackedByThisTurn(objects) => {
            format!("AttackedByThisTurn {}", objects_name(&objects))
        }
        Players::OpponentsWhoAttackedYou => "OpponentsWhoAttackedYou".to_owned(),
        Players::OpponentsWho(deed) => format!("OpponentsWho {}", variant(&deed)),
        Players::OpponentsControllingMore(types) => format!("OpponentsControllingMore {types:?}"),
        Players::EachOther(players) => format!("EachOther {}", players_name(players, shape)),
        Players::You
        | Players::EachOpponent
        | Players::EachPlayer
        | Players::EachTeammate
        | Players::ControllingMostPermanents => variant(players),
    }
}

pub(crate) fn objects_name(objects: &Objects) -> String {
    match *objects {
        Objects::Target(i) => format!("Target {}", i.get()),
        Objects::InZoneOf { zone, .. } => format!("InZoneOf {}", variant(&zone)),
        Objects::Matching(&Objects::DestroyedBySpell, _) => "DestroyedBySpell".to_owned(),
        Objects::Matching(&Objects::CounteredSources, _) => "CounteredSources".to_owned(),
        Objects::Matching(&Objects::SourcesToCounter, _) => "SourcesToCounter".to_owned(),
        Objects::Matching(&Objects::Tapped, _) => "Tapped".to_owned(),
        Objects::Matching(&Objects::Milled, _) => "Milled".to_owned(),
        Objects::Matching(&Objects::LookedAt, _) => "LookedAt".to_owned(),
        Objects::And(
            Objects::InZoneOf {
                zone: vellum_card::Zone::Hand,
                players: vellum_card::Players::You,
                ..
            },
            Objects::InZoneOf {
                zone: vellum_card::Zone::Graveyard,
                players: vellum_card::Players::You,
                ..
            },
        ) => "HandOrGraveyard".to_owned(),
        Objects::All { zone, .. } => format!("All {}", variant(&zone)),
        _ => variant(objects),
    }
}

pub(crate) fn amount_value(amount: &Amount) -> Value {
    match *amount {
        Amount::Fixed(n) => Value::from(n),
        _ => Value::from(variant(amount)),
    }
}

/// The name of a value's enum variant, from its `Debug` form.
pub(crate) fn variant(value: &impl Debug) -> String {
    let debug = format!("{value:?}");
    let end = debug
        .find(|c: char| !c.is_alphanumeric() && c != '_')
        .unwrap_or(debug.len());
    debug[..end].to_owned()
}

/// An amount divided as it is announced: X, times a number once X reaches another, which an
/// oracle can work out from the announced X; else only that it is some amount.
pub(super) fn announced_amount(total: &Amount) -> Value {
    if let Amount::If {
        condition: &Condition::Compare(Amount::X, Comparison::AtLeast, Amount::Fixed(from)),
        then: &Amount::Times(times, &Amount::X),
        otherwise: &Amount::X,
    } = *total
    {
        return serde_json::json!({ "from": from, "times": times });
    }
    Value::from("an amount")
}
