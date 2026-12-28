//! The cards players discard.

use super::super::Ctx;
use super::halves::half_of_their_hand;
use crate::effect::{Amount, Objects, Players};
use crate::filter::Filter;
use crate::ids::Zone;

impl Ctx {
    /// "Discard two cards", or "discard your hand".
    pub(in crate::render) fn discard(&mut self, player: Players, count: Amount) -> Vec<String> {
        let hand = crate::effect::build::hand_of(&Players::You);
        let whole_hand =
            player == Players::You && matches!(count, Amount::Count(cards) if *cards == hand);
        let clause = if whole_hand {
            self.clause(player, ("discard", "discards"), |_| "your hand".to_owned())
        } else if matches!(
            count,
            Amount::Count(&Objects::InZoneOf {
                zone: Zone::Hand,
                players,
                filter: Filter::Any,
            }) if *players == player
        ) {
            self.clause(player, ("discard", "discards"), |_| "their hand".to_owned())
        } else if let Some(direction) = half_of_their_hand(player, count) {
            let whose = if player == Players::You {
                "your"
            } else {
                "their"
            };
            self.clause(player, ("discard", "discards"), |_| {
                format!("half the cards in {whose} hand, rounded {direction}")
            })
        } else {
            self.cards(player, ("discard", "discards"), count)
        };
        // A whole hand is several cards, whatever was drawn or discarded before.
        self.discarded = Some(self.plural || whole_hand);
        self.discard_not_yours = player != Players::You;
        self.those_named = None;
        vec![clause]
    }

    /// "You draw up to four cards".
    pub(in crate::render) fn draw_up_to(&mut self, player: Players, max: u8) -> Vec<String> {
        let clause = self.stated(player, ("draw", "draws"), |c| {
            format!("up to {}", c.count_of(Amount::Fixed(max), "card", "cards"))
        });
        self.plural = max != 1;
        self.those_named = None;
        vec![clause]
    }

    /// "You may discard up to two cards".
    pub(in crate::render) fn discard_up_to(
        &mut self,
        player: Players,
        count: Amount,
    ) -> Vec<String> {
        self.may = true;
        let clause = self.clause(player, ("discard", "discards"), |c| {
            if Self::discards_any_number(player, count) {
                "any number of cards".to_owned()
            } else if count == Amount::Fixed(1) {
                "up to one card".to_owned()
            } else {
                format!("up to {}", c.count_of(count, "card", "cards"))
            }
        });
        self.plural = count != Amount::Fixed(1);
        self.discarded = Some(self.plural);
        self.discard_not_yours = false;
        self.those_named = None;
        vec![clause]
    }

    /// An unlimited discard lets a player choose up to the size of their own hand.
    /// Older definitions use the highest fixed count for this wording.
    pub(in crate::render) fn discards_any_number(player: Players, count: Amount) -> bool {
        count == Amount::Fixed(u8::MAX)
            || matches!(
                count,
                Amount::Count(&Objects::InZoneOf {
                    zone: Zone::Hand,
                    players,
                    filter: Filter::Any,
                }) if *players == player
            )
    }

    /// "Target player discards X cards at random".
    pub(in crate::render) fn discard_at_random(
        &mut self,
        player: Players,
        count: Amount,
    ) -> Vec<String> {
        let clause = self.cards(player, ("discard", "discards"), count);
        self.discarded = Some(self.plural);
        self.discard_not_yours = true;
        self.those_named = None;
        vec![format!("{clause} at random")]
    }

    /// "Discard any number of cards at random".
    pub(in crate::render) fn discard_any_number(&mut self, player: Players) -> Vec<String> {
        let clause = match player {
            Players::You => "discard".to_owned(),
            _ => "that player discards".to_owned(),
        };
        self.discarded = Some(true);
        self.discard_not_yours = true;
        self.those_named = None;
        vec![format!("{clause} any number of cards at random")]
    }

    /// "That player discards that card" when the choice named the hand's owner.
    pub(in crate::render) fn discard_named(
        &mut self,
        cards: Objects,
        player: Option<Players>,
    ) -> String {
        if player.is_none()
            && let Some(players) = Self::whole_hands(cards)
        {
            let clause = self.clause(players, ("discard", "discards"), |_| {
                "their hand".to_owned()
            });
            self.plural = true;
            self.discarded = Some(true);
            self.those_named = None;
            return clause;
        }
        let plural = self.is_plural(cards);
        let object = match (cards, self.those_named, plural) {
            (Objects::Those, None, false) => "that card".to_owned(),
            (Objects::Those, None, true) => "those cards".to_owned(),
            _ => self.objects(cards),
        };
        let clause = match player {
            Some(player) => self.clause(player, ("discard", "discards"), |_| object),
            None if plural => format!("the owners of {object} discard them"),
            None => format!("the owner of {object} discards it"),
        };
        self.plural = plural;
        self.discarded = Some(plural);
        self.discard_not_yours = false;
        self.those_named = None;
        clause
    }
}
