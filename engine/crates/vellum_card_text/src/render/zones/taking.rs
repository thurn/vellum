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
    Amount, Choose, Comparison, Condition, Effect, LibraryOrder, LibraryRest, Objects, Players,
    PutTo, Revealed, Taken,
};
use crate::filter::Filter;

impl Ctx {
    /// "Put any number of creature and/or land cards from among them into your hand and the
    /// rest on the bottom of your library in a random order": both moves in one sentence.
    pub(super) fn dig_two_kinds(
        &mut self,
        player: Players,
        choose: Choose,
        rest: LibraryRest,
    ) -> String {
        let takes = self
            .dig_choose(player, choose)
            .replacen(" or ", " and/or ", 1);
        let library = self.possessive(player);
        let rest = dig_rest_place(rest, &library);
        format!("{takes} and the rest {rest}")
    }

    /// "Reveal up to one basic land card from among them, then put that card on top of your
    /// library and the rest on the bottom in any order", or "reveal any number of Ally cards
    /// from among them, then put those cards on top of your library in any order and the rest
    /// on the bottom in any order" ([`PutTo::RevealOnTop`]).
    pub(super) fn dig_reveal_on_top(
        &mut self,
        player: Players,
        look: Amount,
        looks: String,
        choose: Choose,
        rest: LibraryRest,
    ) -> Vec<String> {
        let optional = std::mem::take(&mut self.may)
            || looks.starts_with(&format!("{} may ", self.player(player)));
        let looks = if optional && !looks.contains(" may ") {
            format!("{} may {looks}", self.player(player))
        } else {
            looks
        };
        let reveals = self.clause(player, ("reveal", "reveals"), |c| {
            let kind = Kind::Card(None);
            let noun = c.noun(choose.filter, kind);
            let all = matches!(look, Amount::Fixed(n) if choose.count >= n);
            let cards = match (choose.count, choose.up_to) {
                (1, true) => format!("up to one {}", noun.singular(kind)),
                (1, false) => noun.indefinite(kind),
                (n, true) if n == u8::MAX || all => format!("any number of {}", noun.plural(kind)),
                (n, true) => format!("up to {} {}", number(n), noun.plural(kind)),
                (n, false) => format!("{} {}", number(n), noun.plural(kind)),
            };
            let (them, order) = if choose.count == 1 {
                ("that card", "")
            } else {
                ("those cards", " in any order")
            };
            let library = c.possessive(player);
            let rest_words = match rest {
                LibraryRest::Bottom(LibraryOrder::Any) => "on the bottom in any order".to_owned(),
                _ => dig_rest_place(rest, &library),
            };
            format!(
                "{cards} from among them, then put {them} on top of {library} library{order} \
                 and the rest {rest_words}"
            )
        });
        let reveals = if optional {
            format!("if you do, {reveals}")
        } else {
            reveals
        };
        vec![looks, reveals]
    }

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

    /// The clauses of a reveal-until, `reveal` the first, that says where the card found goes apart
    /// from the rest: one offered as a cast ([`PutTo::CastFreeOrBottom`]), or one that its own
    /// characteristics sort ([`PutTo::BattlefieldIfElseHand`]): "If its mana value is less than or
    /// equal to the number of lands you control, put it onto the battlefield. Otherwise, put it
    /// into your hand."
    pub(super) fn found_apart(
        &mut self,
        reveal: &str,
        player: Players,
        then: Revealed,
    ) -> Option<Vec<String>> {
        let library = self.possessive(player);
        let rest = dig_rest_place(then.rest, &library);
        if then.found == PutTo::CastFreeOrBottom {
            return Some(vec![
                reveal.to_owned(),
                "you may cast that card without paying its mana cost".to_owned(),
                format!("put all revealed cards not cast this way {rest}"),
            ]);
        }
        if matches!(then.found, PutTo::BattlefieldOrHand { tapped: false, .. }) {
            let offer = if player == Players::You {
                "you may put that card onto the battlefield".to_owned()
            } else {
                self.clause(player, ("may put", "may put"), |_| {
                    "that card onto the battlefield".to_owned()
                })
            };
            let hand = if player == Players::You {
                format!("if you don't, put it into {library} hand")
            } else {
                let otherwise = self.clause(player, ("put", "puts"), |_| {
                    format!("it into {library} hand")
                });
                format!("if they don't, {otherwise}")
            };
            let others = self.clause(player, ("put", "puts"), |_| format!("the rest {rest}"));
            return Some(vec![reveal.to_owned(), offer, hand, others]);
        }
        let kind = Kind::Card(None);
        let noun = self.noun(*then.sorting()?, kind);
        let which = match noun.singular(kind).strip_prefix("card with mana value ") {
            Some(value) => format!("its mana value is {value}"),
            None => format!("it's {}", noun.indefinite(kind)),
        };
        let mut put = |place: &str| self.clause(player, ("put", "puts"), |_| place.to_owned());
        let enters = put("it onto the battlefield");
        let hand = put(&format!("it into {library} hand"));
        let others = put(&format!("the rest {rest}"));
        Some(vec![
            reveal.to_owned(),
            format!("if {which}, {enters}"),
            format!("otherwise, {hand}"),
            others,
        ])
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

    /// "Look at the top three cards of your library, then put them back in any order."
    pub(in crate::render) fn look_and_put_back(
        &mut self,
        player: Players,
        library: Option<&'static Players>,
        look: Amount,
    ) -> Vec<String> {
        vec![self.clause(player, ("look", "looks"), |c| {
            let put = c.verb("put", "puts");
            format!(
                "at {}, then {put} them back in any order",
                c.top_cards(library.copied().unwrap_or(player), look)
            )
        })]
    }

    /// "Choose any number of artifact and/or land cards revealed this way. Put all nonland cards
    /// chosen this way onto the battlefield, then put all land cards chosen this way onto the
    /// battlefield tapped, then put the rest on the bottom of your library in a random order."
    pub(super) fn dig_lands_tapped(
        &mut self,
        player: Players,
        look: Amount,
        choose: Choose,
        rest: LibraryRest,
    ) -> Vec<String> {
        let looks = self.clause(player, ("reveal", "reveals"), |c| c.top_cards(player, look));
        let chooses = self.clause(player, ("choose", "chooses"), |c| {
            let cards = c.and_or_cards(choose.filter);
            format!("any number of {cards} revealed this way")
        });
        let rest = dig_rest_place(rest, &self.possessive(player));
        let puts = format!(
            "put all nonland cards chosen this way onto the battlefield, then put all land \
             cards chosen this way onto the battlefield tapped, then put the rest {rest}"
        );
        vec![looks, chooses, puts]
    }

    /// "Artifact and/or land cards", of a filter of two kinds.
    pub(in crate::render) fn and_or_cards(&mut self, filter: Filter) -> String {
        let kind = Kind::Card(None);
        if let Filter::AnyOf(&[first, second]) = filter {
            let [first, second] = [first, second].map(|one| self.noun(one, kind).plural(kind));
            let first = first.strip_suffix(" cards").unwrap_or(&first);
            format!("{first} and/or {second}")
        } else {
            self.noun(filter, kind).plural(kind)
        }
    }

    /// "You may reveal up to two creature and/or land cards from among them, then put the rest on
    /// the bottom of your library in a random order. Put all land cards revealed this way onto the
    /// battlefield tapped and put all creature cards revealed this way into your hand"
    /// ([`PutTo::LandsTappedElseHand`]).
    pub(super) fn dig_lands_else_hand(
        &mut self,
        player: Players,
        look: Amount,
        choose: Choose,
        rest: LibraryRest,
    ) -> Vec<String> {
        let looks = self.clause(player, ("look", "looks"), |c| {
            format!("at {}", c.top_cards(player, look))
        });
        self.may = true;
        let reveals = self.clause(player, ("reveal", "reveals"), |c| {
            let cards = c.and_or_cards(choose.filter);
            format!("up to {} {cards} from among them", number(choose.count))
        });
        let kind = Kind::Card(None);
        let others = match choose.filter {
            Filter::AnyOf(&[other, Filter::Types(Types::LAND)]) => {
                self.noun(other, kind).plural(kind)
            }
            _ => "other cards".to_owned(),
        };
        let whose = self.possessive(player);
        let rest = dig_rest_place(rest, &whose);
        vec![
            looks,
            format!("{reveals}, then put the rest {rest}"),
            format!(
                "put all land cards revealed this way onto the battlefield tapped and put all \
                 {others} revealed this way into {whose} hand"
            ),
        ]
    }

    /// Two optional single-card picks going to different places (e.g. "You may put up to one land
    /// card from among them onto the battlefield tapped and up to one Elf card from among them
    /// into your hand. Put the rest ..."), otherwise [`Self::dig_twice`].
    pub(super) fn dig_twice_or_split(
        &mut self,
        player: Players,
        looks: String,
        first: crate::effect::Choose,
        then: crate::effect::Choose,
        rest: LibraryRest,
        look: Amount,
    ) -> Vec<String> {
        if first.count == 1 && first.up_to && then.count == 1 && then.up_to && first.to != then.to {
            self.may = true;
            let takes = self.clause(player, ("put", "puts"), |c| {
                let card = super::super::filters::Kind::Card(None);
                let a = c.noun(first.filter, card).singular(card);
                let b = c.noun(then.filter, card).singular(card);
                let to_a = c.put_to(player, first.to);
                let to_b = c.put_to(player, then.to);
                format!(
                    "up to one {a} from among them {to_a} and up to one {b} from among them {to_b}"
                )
            });
            let rest = super::super::moves::dig_rest_place(rest, &self.possessive(player));
            return vec![looks, takes, format!("put the rest {rest}")];
        }
        self.dig_twice(player, looks, first, then, rest, look)
    }
}

/// Where [`PutTo::BattlefieldMayTransform`] puts a card, after the verb "put".
pub(super) fn may_transform_words() -> String {
    "onto the battlefield. If it's a double-faced card, you may transform it".to_owned()
}

/// Whether the pick is any number of either of two card types, into the hand. A kind said in
/// more words may have an "or" of its own, as "mana value 3 or less" does.
pub(super) fn two_kinds(choose: Choose) -> bool {
    choose.count == u8::MAX
        && choose.up_to
        && choose.to == (PutTo::Hand { reveal: false })
        && choose.different.is_none()
        && matches!(
            choose.filter,
            Filter::AnyOf([Filter::Types(_), Filter::Types(_)])
        )
}
