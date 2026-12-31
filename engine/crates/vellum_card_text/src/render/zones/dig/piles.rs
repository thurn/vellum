//! Templates for separating top library cards into two piles.

use crate::effect::{Amount, LibraryRest, Players};
use crate::render::Ctx;

impl Ctx {
    /// "Look at the top five cards of your library and separate them into a face-down pile and a
    /// face-up pile. An opponent chooses one of those piles. Put that pile into your hand and the
    /// other into your graveyard" (or on the bottom of your library in any order).
    pub(super) fn dig_piles(
        &mut self,
        player: Players,
        look: Amount,
        chooser: Players,
        revealed: bool,
        rest: LibraryRest,
    ) -> Vec<String> {
        let separates = if revealed {
            self.clause(player, ("reveal", "reveals"), |c| {
                let separate = c.verb("separate", "separates");
                let cards = c.top_cards(player, look);
                format!("{cards} and {separate} them into two piles")
            })
        } else {
            self.clause(player, ("look", "looks"), |c| {
                let separate = c.verb("separate", "separates");
                format!(
                    "at {} and {separate} them into a face-down pile and a face-up pile",
                    c.top_cards(player, look)
                )
            })
        };
        let picks = if chooser == Players::You {
            "you choose one of those piles"
        } else {
            "an opponent chooses one of those piles"
        };
        vec![
            separates,
            picks.to_owned(),
            format!(
                "put that pile into your hand and the other {}",
                pile_other_to(rest)
            ),
        ]
    }

    /// "Target opponent looks at the top ten cards of your library and separates them into two
    /// face-down piles. Exile one of those piles. Search the other pile for a card, put it into
    /// your hand, then shuffle the rest of that pile into your library."
    pub(super) fn dig_search_one_pile(&mut self, look: Amount, separator: Players) -> Vec<String> {
        let cards = self.top_cards(Players::You, look);
        let separates = self.clause(separator, ("look", "looks"), |_| {
            format!("at {cards} and separates them into two face-down piles")
        });
        vec![
            separates,
            "exile one of those piles".to_owned(),
            "search the other pile for a card, put it into your hand, then shuffle the rest of \
             that pile into your library"
                .to_owned(),
        ]
    }

    /// "Exile the top three cards of your library in a face-down pile, then exile the top three
    /// cards of your library in another face-down pile. Look at the cards in each pile, then
    /// turn a pile of your choice face up. An opponent chooses one of those piles. Put that pile
    /// into your hand and the other into your graveyard."
    pub(super) fn dig_exiled_piles(
        &mut self,
        player: Players,
        look: Amount,
        chooser: Players,
    ) -> Vec<String> {
        let first = self.clause(player, ("exile", "exiles"), |c| {
            format!("{} in a face-down pile", c.top_cards(player, look))
        });
        let second = self.clause(player, ("exile", "exiles"), |c| {
            format!("{} in another face-down pile", c.top_cards(player, look))
        });
        let picks = if chooser == Players::You {
            "you choose one of those piles"
        } else {
            "an opponent chooses one of those piles"
        };
        vec![
            format!("{first}, then {second}"),
            "look at the cards in each pile, then turn a pile of your choice face up".to_owned(),
            picks.to_owned(),
            "put that pile into your hand and the other into your graveyard".to_owned(),
        ]
    }

    /// "Look at the top three cards of your library. Exile any number of them in a face-down pile and
    /// the rest in a face-up pile. Defending player chooses one of those piles. Put that pile into
    /// your hand."
    pub(super) fn dig_exiled_face_down_pile(
        &mut self,
        player: Players,
        look: Amount,
        chooser: Players,
    ) -> Vec<String> {
        let looks = self.clause(player, ("look", "looks"), |c| {
            format!("at {}", c.top_cards(player, look))
        });
        let picks = match chooser {
            Players::You => "you choose one of those piles",
            Players::DefendingPlayer => "defending player chooses one of those piles",
            _ => "an opponent chooses one of those piles",
        };
        vec![
            looks,
            "exile any number of them in a face-down pile and the rest in a face-up pile"
                .to_owned(),
            picks.to_owned(),
            "put that pile into your hand".to_owned(),
        ]
    }

    /// "Choose an opponent. They look at the top four cards of your library and separate them
    /// into a face-down pile and a face-up pile. Put one pile into your hand and the other into
    /// your graveyard" (or on the bottom of your library in any order).
    pub(super) fn dig_separated_by(
        &mut self,
        look: Amount,
        separator: Players,
        rest: LibraryRest,
    ) -> Vec<String> {
        let chosen = if separator == Players::EachOpponent {
            "choose an opponent"
        } else {
            "choose a player"
        };
        let cards = self.top_cards(Players::You, look);
        vec![
            chosen.to_owned(),
            format!(
                "they look at {cards} and separate them into a face-down pile and a face-up pile"
            ),
            format!(
                "put one pile into your hand and the other {}",
                pile_other_to(rest)
            ),
        ]
    }

    /// "Reveal the top X cards of your library. An opponent separates those cards into two
    /// piles. Put one pile into your hand and the other into your graveyard" (or on the bottom
    /// of your library in any order).
    pub(super) fn dig_opponent_separates(
        &mut self,
        player: Players,
        look: Amount,
        rest: LibraryRest,
    ) -> Vec<String> {
        let reveals = self.clause(player, ("reveal", "reveals"), |c| c.top_cards(player, look));
        let other = pile_other_to(rest);
        vec![
            reveals,
            "an opponent separates those cards into two piles".to_owned(),
            format!("put one pile into your hand and the other {other}"),
        ]
    }

    /// "Reveal the top five cards of your library and separate them into two piles. An opponent
    /// chooses one of those piles. Put a card from the chosen pile into your hand, then put all
    /// other cards revealed this way on the bottom of your library in any order."
    pub(super) fn dig_one_from_pile(
        &mut self,
        player: Players,
        look: Amount,
        chooser: Players,
    ) -> Vec<String> {
        let separates = self.clause(player, ("reveal", "reveals"), |c| {
            let separate = c.verb("separate", "separates");
            let cards = c.top_cards(player, look);
            format!("{cards} and {separate} them into two piles")
        });
        let picks = if chooser == Players::You {
            "you choose one of those piles"
        } else {
            "an opponent chooses one of those piles"
        };
        vec![
            separates,
            picks.to_owned(),
            "put a card from the chosen pile into your hand, then put all other cards revealed \
             this way on the bottom of your library in any order"
                .to_owned(),
        ]
    }
}

fn pile_other_to(rest: LibraryRest) -> &'static str {
    if matches!(rest, LibraryRest::Bottom(vellum_card::LibraryOrder::Any)) {
        "on the bottom of your library in any order"
    } else {
        "into your graveyard"
    }
}
