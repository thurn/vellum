//! Wording for the most or the fewest any of some players has ([`Amount::Most`],
//! [`Amount::Fewest`]), and for a condition on either.

use crate::{Amount, Comparison, Condition, Filter, Objects, Players, Span, Tally, Zone};

use super::{Ctx, how_many, whole_zone, zone_name};

impl Ctx {
    /// "The greatest [amount] among [players]", or "the least" for [`Amount::Fewest`]. A life
    /// total is "the highest life total among all players", or "among your opponents".
    pub(in crate::render) fn among_players(
        &mut self,
        amount: Amount,
        players: Players,
        inner: Amount,
    ) -> String {
        if amount == Amount::Most(Players::EachPlayer, &Amount::Life(Players::You)) {
            return "the highest life total among all players".to_owned();
        }
        if amount == Amount::Most(Players::EachOpponent, &Amount::Life(Players::You)) {
            return "the highest life total among your opponents".to_owned();
        }
        if let Amount::Most(Players::EachOpponent, Amount::Count(objects)) = amount
            && whole_zone(**objects) == Some((Players::You, Zone::Hand))
        {
            return "the number of cards in the hand of the opponent with the most cards in hand"
                .to_owned();
        }
        let most = if matches!(amount, Amount::Most(..)) {
            "greatest"
        } else {
            "least"
        };
        let (inner, who) = (self.amount(inner), self.player(players));
        format!("the {most} {inner} among {who}")
    }

    /// "Whose controller has eight or more cards in their graveyard": a condition read with the
    /// controller of the object just named as "you". One that has no such wording follows as
    /// its own controller would read it, which no card prints.
    pub(in crate::render) fn whose_controller(&mut self, condition: Condition) -> String {
        if let Condition::Compare(Amount::Count(objects), comparison, Amount::Fixed(n)) = condition
            // The spell itself is never one of them, which the text leaves unsaid.
            && let counted = if let Objects::Other(of) = objects { of } else { objects }
            && whole_zone(*counted) == Some((Players::You, Zone::Graveyard))
        {
            let many = how_many(comparison, n);
            return format!("whose controller has {many} cards in their graveyard");
        }
        format!("whose controller can say \"{}\"", self.condition(condition))
    }
}

/// "A library has twenty or fewer cards in it", "an opponent has 10 or less life": the fewest
/// any of `players` has of `inner`, held against `n`. `None` for a shape cards don't print,
/// which the caller words generically.
pub(super) fn fewest_has(
    players: Players,
    inner: Amount,
    comparison: Comparison,
    n: u8,
) -> Option<String> {
    let many = how_many(comparison, n);
    let each_player = players == Players::EachPlayer;
    if !each_player && players != Players::EachOpponent {
        return None;
    }
    let who = if each_player {
        "a player"
    } else {
        "an opponent"
    };
    // "A player controls no creatures": the fewest permanents any of them controls is none.
    if let Amount::Count(&Objects::InZoneOf {
        zone: Zone::Battlefield,
        players: &Players::You,
        filter,
    }) = inner
        && n == 0
        && matches!(comparison, Comparison::Equal | Comparison::AtMost)
        && let Filter::Types(types) = filter
        && super::super::words::types(types).len() == 1
    {
        let kinds = super::super::words::types(types).join(" ");
        return Some(format!("{who} controls no {kinds}s"));
    }
    if let Amount::Count(objects) = inner {
        // "A player has one or fewer cards in hand": the hand is no place a card names whole.
        if whole_zone(*objects)? == (Players::You, Zone::Hand) {
            return Some(format!("{who} has {many} cards in hand"));
        }
        // Each player's own zone, read in their place: "a library".
        let (Players::You, zone @ (Zone::Library | Zone::Graveyard)) = whole_zone(*objects)? else {
            return None;
        };
        let zone = zone_name(zone);
        // Oracle spells out a library's twenty.
        let many = if n == 20 {
            many.replacen("20", "twenty", 1)
        } else {
            many
        };
        let whose = if each_player {
            format!("a {zone}")
        } else {
            format!("{who}'s {zone}")
        };
        return Some(format!("{whose} has {many} cards in it"));
    }
    if inner == Amount::Life(Players::You) {
        let many = many.replace("fewer", "less");
        // A life total is printed in figures: "13 or less life".
        let many = if comparison == Comparison::AtMost {
            format!("{n} or less")
        } else {
            many
        };
        return Some(format!("{who} has {many} life"));
    }
    None
}

/// "A graveyard has twenty or more cards in it", "an opponent has eight or more cards in
/// their graveyard", or "an opponent has three or more poison counters": the most any of
/// `players` has of `inner`, held against `n`.
pub(super) fn most_has(
    players: Players,
    inner: Amount,
    comparison: Comparison,
    n: u8,
) -> Option<String> {
    let many = how_many(comparison, n);
    let who = match players {
        Players::EachPlayer => "a player",
        Players::EachOpponent => "an opponent",
        _ => return None,
    };
    match inner {
        // "If a creature entered the battlefield under an opponent's control this turn".
        Amount::Tally(Players::You, Tally::CreaturesEntered, Span::ThisTurn)
            if players == Players::EachOpponent && comparison == Comparison::AtLeast && n == 1 =>
        {
            Some("a creature entered the battlefield under an opponent's control this turn".into())
        }
        Amount::Count(objects) if whole_zone(*objects)? == (Players::You, Zone::Graveyard) => {
            if players == Players::EachPlayer {
                Some(format!("a graveyard has {many} cards in it"))
            } else {
                Some(format!("{who} has {many} cards in their graveyard"))
            }
        }
        // The greatest total is that low only when every total is: "each player has 10 or less
        // life".
        Amount::Life(Players::You)
            if players == Players::EachPlayer && comparison == Comparison::AtMost && n > 0 =>
        {
            Some(format!("each player has {n} or less life"))
        }
        Amount::PlayerCounters(Players::You, kind)
            if comparison == Comparison::AtLeast && n > 1 =>
        {
            Some(format!("{who} has {many} {} counters", kind.name()))
        }
        _ => None,
    }
}
