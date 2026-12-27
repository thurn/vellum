//! Templates for looks whose cards take more than one sentence to place: "you may put it onto
//! the battlefield ... if you don't, put it into your hand", "put X cards from among them into
//! your hand", and Portent of Calamity's "for each card type, you may exile a card of that type
//! from among them" with the cast that follows.

use super::super::Ctx;
use super::super::filters::Kind;
use super::super::moves::dig_rest_place;
use super::super::words::{counted, number};
use crate::CastTerms;
use crate::characteristics::Types;
use crate::effect::{
    Amount, Choose, Comparison, Condition, Effect, LibraryRest, Objects, Players, PutTo, Taken,
};
use crate::filter::Filter;

impl Ctx {
    /// The clauses after `looks` of a look whose card goes onto the battlefield or else into
    /// the hand ([`PutTo::BattlefieldOrHand`]). A card picked "up to" is revealed and named
    /// first, and the rest are then placed; a card looked at alone has no rest.
    pub(super) fn dig_battlefield_or_hand(
        &mut self,
        player: Players,
        looks: String,
        choose: Choose,
        rest: LibraryRest,
    ) -> Vec<String> {
        let PutTo::BattlefieldOrHand {
            tapped,
            only,
            your_turn,
        } = choose.to
        else {
            unreachable!("only asked of a card that may enter");
        };
        let kind = Kind::Card(None);
        let mut clauses = vec![looks];
        if choose.up_to {
            self.may = true;
            clauses.push(self.clause(player, ("reveal", "reveals"), |c| {
                let card = c.noun(choose.filter, kind).indefinite(kind);
                format!("{card} from among them")
            }));
        }
        let accepted = (only != Types::NONE).then(|| {
            let card = self.noun(Filter::Types(only), kind).indefinite(kind);
            format!("if it's {card}, ")
        });
        let condition = your_turn.then(|| {
            let condition = Condition::TurnOf(Players::You);
            format!(" if {}", self.condition(condition))
        });
        self.may = true;
        let puts = self.clause(player, ("put", "puts"), |c| {
            format!("it {}", c.put_to(player, PutTo::Battlefield { tapped }))
        });
        clauses.push(format!(
            "{}{puts}{}",
            accepted.unwrap_or_default(),
            condition.unwrap_or_default()
        ));
        let hand = self.clause(player, ("put", "puts"), |c| {
            format!("it into {} hand", c.possessive(player))
        });
        if !choose.up_to {
            clauses.push(format!("otherwise, {hand}"));
            return clauses;
        }
        let who = if player == Players::You {
            "you"
        } else {
            "they"
        };
        clauses.push(format!(
            "if {who} don't put it onto the battlefield, {hand}"
        ));
        clauses.push(self.clause(player, ("put", "puts"), |c| {
            let library = c.possessive(player);
            format!("the rest {}", dig_rest_place(rest, &library))
        }));
        clauses
    }

    /// The clauses after `looks` of a look whose revealed card may enter if the offer's
    /// filter accepts it, with what it gains, and else goes to the hand
    /// ([`PutTo::BattlefieldOrHandIf`]).
    pub(super) fn dig_offered(
        &mut self,
        player: Players,
        looks: String,
        choose: Choose,
        rest: LibraryRest,
    ) -> Vec<String> {
        let PutTo::BattlefieldOrHandIf {
            mana_value_at_most,
            haste,
        } = choose.to
        else {
            unreachable!("only asked of a card offered by its mana value");
        };
        let kind = Kind::Card(None);
        self.may = true;
        let reveal = self.clause(player, ("reveal", "reveals"), |c| {
            let card = c.noun(choose.filter, kind).indefinite(kind);
            format!("{card} from among them")
        });
        self.may = true;
        let put = self.clause(player, ("put", "puts"), |_| {
            "it onto the battlefield".to_owned()
        });
        let gains = if haste {
            " and it gains haste until end of turn"
        } else {
            ""
        };
        let who = if player == Players::You {
            "you"
        } else {
            "they"
        };
        let library = self.possessive(player);
        vec![
            looks,
            reveal,
            format!("if that card has mana value {mana_value_at_most} or less, {put}{gains}"),
            format!(
                "if {who} didn't put the revealed card onto the battlefield this way, put it \
                 into {library} hand"
            ),
            format!("put the rest {}", dig_rest_place(rest, &library)),
        ]
    }

    /// The clauses after `looks` of a revealed card that may enter if it matches `filter`, and
    /// otherwise goes to the hand ([`PutTo::MayEnterMatchingElseHand`]).
    pub(super) fn dig_may_enter_matching(
        &mut self,
        player: Players,
        looks: String,
        filter: Filter,
    ) -> Vec<String> {
        let kind = Kind::Card(None);
        let card = self.noun(filter, kind).indefinite(kind);
        self.may = true;
        let put = self.clause(player, ("put", "puts"), |_| {
            format!("that card onto the battlefield if it's {card}")
        });
        let hand = self.clause(player, ("put", "puts"), |c| {
            format!("that card into {} hand", c.possessive(player))
        });
        vec![looks, put, format!("otherwise, {hand}")]
    }

    /// "Put X cards from among them into your hand and the rest into your graveyard"
    /// ([`Taken::IntoHand`]).
    pub(super) fn dig_amount_into_hand(
        &mut self,
        player: Players,
        amount: Amount,
        rest: LibraryRest,
    ) -> String {
        self.clause(player, ("put", "puts"), |c| {
            let cards = if let Amount::Fixed(n) = amount {
                counted(n, "card", "cards")
            } else {
                format!("{} cards", c.amount(amount))
            };
            let library = c.possessive(player);
            format!(
                "{cards} from among them into {library} hand and the rest {}",
                dig_rest_place(rest, &library)
            )
        })
    }

    /// "For each card type, you may exile a card of that type from among them"
    /// ([`Taken::ExiledOneOfEachType`]).
    pub(super) fn exile_one_of_each_type(&mut self, player: Players) -> String {
        self.may = true;
        let pick = self.clause(player, ("exile", "exiles"), |_| {
            "a card of that type from among them".to_owned()
        });
        format!("for each card type, {pick}")
    }

    /// "For each card type among noncreature spells you've cast this turn, you may put a card of
    /// that type from among the revealed cards into your hand"
    /// ([`Taken::OneOfEachCastNoncreatureType`]).
    pub(super) fn one_of_each_cast_noncreature_type(&mut self, player: Players) -> String {
        self.may = true;
        let pick = self.clause(player, ("put", "puts"), |c| {
            format!(
                "a card of that type from among the revealed cards into {} hand",
                c.possessive(player)
            )
        });
        let cast = if player == Players::You {
            "you've".to_owned()
        } else {
            format!("{} has", self.player(player))
        };
        format!("for each card type among noncreature spells {cast} cast this turn, {pick}")
    }

    /// "You may cast a spell from among the exiled cards without paying its mana cost if you
    /// exiled four or more cards this way. Then put the rest of the exiled cards into your
    /// hand."
    pub(in crate::render) fn cast_exiled_then_hand(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let &[
            dig @ Effect::Dig {
                take: Taken::ExiledOneOfEachType,
                ..
            },
            Effect::If {
                condition:
                    Condition::Compare(
                        Amount::Count(&Objects::Those),
                        Comparison::AtLeast,
                        Amount::Fixed(at_least),
                    ),
                then:
                    &Effect::MayCast {
                        player: Players::You,
                        card: Objects::Those,
                        terms: &CastTerms { free: true, .. },
                        free_below: None,
                        ..
                    },
                otherwise: None,
            },
            Effect::ReturnToHand(Objects::ExiledWithThis),
        ] = effects
        else {
            return None;
        };
        let mut clauses = self.effect(&dig);
        clauses.push(format!(
            "you may cast a spell from among the exiled cards without paying its mana cost if \
             you exiled {} or more cards this way",
            number(at_least)
        ));
        clauses.push("then put the rest of the exiled cards into your hand".to_owned());
        Some(clauses)
    }
}
