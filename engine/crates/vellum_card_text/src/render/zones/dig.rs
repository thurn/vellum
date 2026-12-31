//! Templates for a look at, or a reveal of, the top of a library that puts some of the cards in
//! one place and the rest in another ([`Effect::Dig`](crate::Effect::Dig)).

use super::super::Ctx;
use super::super::filters::Kind;
use super::super::moves::dig_rest_place;
use super::super::words::number;
use super::put::{dig_rest, other_place};
use super::taking::two_kinds;
use crate::effect::{
    Amount, Choose, ChooseTotal, LibraryOrder, LibraryRest, Players, PutTo, Taken,
};
use crate::filter::Filter;

mod forms;
mod piles;

/// "Up to " before the number of cards a dig puts on top, when that number is a most.
const fn up_to(optional: bool) -> &'static str {
    if optional { "up to " } else { "" }
}

impl Ctx {
    /// "Put any number of nonland permanent cards with total mana value 4 or less from among
    /// them onto the battlefield" ([`crate::Taken::ChooseTotal`]).
    pub(in crate::render) fn dig_choose_total(
        &mut self,
        player: Players,
        choose: ChooseTotal,
    ) -> String {
        let any = Choose {
            count: u8::MAX,
            up_to: true,
            filter: choose.filter,
            to: choose.to,
            different: None,
        };
        let total = format!(
            " with total {} {} or less from among them",
            choose.stat.name(),
            choose.total
        );
        self.dig_choose(player, any)
            .replacen(" from among them", &total, 1)
    }

    /// "Look at the top four cards of your library. Put two of them into your hand and the
    /// rest on the bottom of your library in any order." With `top_optional`, the cards put
    /// on top are "up to" `top`: "Put up to one of them on top of your library and the rest
    /// on the bottom of your library in a random order", or, when the rest are exiled, "You
    /// may put one of those cards back on top of your library. Exile the rest."
    #[allow(clippy::too_many_arguments)]
    pub(in crate::render) fn dig(
        &mut self,
        player: Players,
        library: Option<&'static Players>,
        look: Amount,
        take: Taken,
        top: u8,
        top_optional: bool,
        rest: LibraryRest,
    ) -> Vec<String> {
        let mut clauses = self.dig_clauses(player, library, look, take, top, top_optional, rest);
        // "Look at the top X cards of your library ... put one of those cards into your
        // hand".
        if matches!(look, Amount::Count(_)) || matches!(look, Amount::Power(_)) && self.where_x {
            for clause in &mut clauses {
                *clause = clause.replace(" of them ", " of those cards ");
            }
        }
        clauses
    }

    #[allow(clippy::too_many_arguments)]
    #[allow(clippy::too_many_lines)] // One sentence shape per way of taking cards.
    fn dig_clauses(
        &mut self,
        player: Players,
        library: Option<&'static Players>,
        look: Amount,
        take: Taken,
        top: u8,
        top_optional: bool,
        rest: LibraryRest,
    ) -> Vec<String> {
        if matches!(take, Taken::None) && top == 0 && rest == LibraryRest::Top {
            return self.look_and_put_back(player, library, look);
        }
        // "Look at the top X cards of your library, put all but one of them on the bottom of your
        // library in a random order".
        if let (Taken::None, Amount::X, None) = (take, look, library)
            && (top, top_optional) == (1, false)
            && rest == LibraryRest::Bottom(LibraryOrder::Random)
        {
            let looks = self.clause(player, ("look", "looks"), |c| {
                format!("at {}", c.top_cards(player, look))
            });
            let puts = self.clause(player, ("put", "puts"), |c| {
                let place = dig_rest_place(rest, &c.possessive(player));
                format!("all but one of them {place}")
            });
            return vec![looks, puts];
        }
        // "Look at the top card of your library. If it's a land card, you may reveal it and put
        // it into your hand": a card that isn't taken stays where it was, so no rest is said.
        if let Taken::Choose(choose) = take
            && let (Players::You, None, Amount::Fixed(1)) = (player, library, look)
            && (top, rest) == (0, LibraryRest::Top)
            && choose.filter != Filter::Any
            && choose.is_may_reveal_into_hand()
        {
            self.may = true;
            let kind = Kind::Card(None);
            let card = self.noun(choose.filter, kind).indefinite(kind);
            return vec![
                "look at the top card of your library".to_owned(),
                format!("if it's {card}, you may reveal it and put it into your hand"),
            ];
        }
        if matches!(take, Taken::Alternate { .. }) {
            return self.dig_alternate(player, look);
        }
        if let Taken::FaceDownPile { chooser } = take {
            return self.dig_piles(player, look, *chooser, false, rest);
        }
        if let Taken::RevealedPiles { chooser } = take {
            return self.dig_piles(player, look, *chooser, true, rest);
        }
        if let Taken::OneFromRevealedPileRestBottom { chooser } = take {
            return self.dig_one_from_pile(player, look, *chooser);
        }
        if let Taken::OpponentSeparatesPiles = take {
            return self.dig_opponent_separates(player, look, rest);
        }
        if let Taken::SeparatedBy { separator } = take {
            return self.dig_separated_by(look, *separator, rest);
        }
        if let Taken::ExiledFaceDownPile { chooser } = take {
            return self.dig_exiled_face_down_pile(player, look, *chooser);
        }
        if let Taken::SearchOneOfTwoPiles { separator } = take {
            return self.dig_search_one_pile(look, *separator);
        }
        if let Taken::ExiledPiles { chooser } = take {
            return self.dig_exiled_piles(player, look, *chooser);
        }
        if let Taken::ExileThenShare {
            filter,
            max,
            chooser,
        } = take
        {
            return self.dig_exile_then_share(player, look, (*filter, max), *chooser);
        }
        if let Taken::RevealMayCastBelowOrHand(&below) = take {
            return self.dig_reveal_may_cast(player, look, below);
        }
        if let Taken::ChooseRevealed(&choose) = take
            && choose.to == PutTo::BattlefieldLandsTapped
        {
            return self.dig_lands_tapped(player, look, choose, rest);
        }
        if let Taken::Choose(&choose) = take
            && choose.to == PutTo::LandsTappedElseHand
        {
            return self.dig_lands_else_hand(player, look, choose, rest);
        }
        if let Taken::ChooseLooked(choose) = take {
            // The look is said by the instruction that showed the cards.
            let choose = Taken::Choose(choose);
            let mut clauses =
                self.dig_clauses(player, library, look, choose, top, top_optional, rest);
            clauses.remove(0);
            clauses[0] = clauses[0].replacen("from among them", "from among those cards", 1);
            return clauses;
        }
        let reveals = matches!(
            take,
            Taken::OneOfEachType
                | Taken::OneOfEachColorPair
                | Taken::OneOfEachCastNoncreatureType
                | Taken::ExiledOneOfEachType
                | Taken::MayTakeRevealed(_)
                | Taken::RevealAllMatching { .. }
                | Taken::RandomRevealed { .. }
                | Taken::ChooseRevealed(_)
                | Taken::ChooseRevealedTotal { .. }
                | Taken::RevealMayCastFreeAtMost(_)
                | Taken::ChooseThenRevealed(..)
                | Taken::OneOfEach(..)
                | Taken::OneOfEachThenOne { .. }
        );
        let owner = match library {
            Some(&lib) if lib != player => Some(lib),
            _ => None,
        };
        let looks = if let Some(lib) = owner
            && reveals
        {
            self.clause(lib, ("reveal", "reveals"), |c| c.top_cards(lib, look))
        } else if let Taken::MayCastFreeBelow(&below) = take
            && below == look
            && !matches!(look, Amount::Fixed(_))
        {
            // "Look at the top X cards of your library, where X is that spell's mana value".
            self.clause(player, ("look", "looks"), |c| {
                let whose = c.possessive(player);
                let amount = c.amount(look);
                format!("at the top X cards of {whose} library, where X is {amount}")
            })
        } else if let Taken::RevealMayCastFreeAtMost(&at_most) = take
            && at_most == look
            && !matches!(look, Amount::Fixed(_))
        {
            self.clause(player, ("reveal", "reveals"), |c| {
                let whose = c.possessive(player);
                let amount = c.amount(look);
                format!("the top X cards of {whose} library, where X is {amount}")
            })
        } else if reveals {
            self.clause(player, ("reveal", "reveals"), |c| c.top_cards(player, look))
        } else {
            self.clause(player, ("look", "looks"), |c| {
                format!("at {}", c.top_cards(player, look))
            })
        };
        if let (Taken::None, Some(&owner)) = (take, library)
            && top > 0
            && rest == LibraryRest::Graveyard
        {
            let looks = self.clause(player, ("look", "looks"), |c| {
                format!("at {}", c.top_cards(owner, look))
            });
            let puts = self.clause(player, ("put", "puts"), |_| {
                format!(
                    "{} back and the rest into that player's graveyard",
                    number(top)
                )
            });
            return vec![looks, puts];
        }
        if let (
            Taken::Choose(&Choose {
                filter: Filter::Any,
                count: 1,
                up_to: true,
                to: PutTo::Exile,
                different: None,
            }),
            Some(&owner),
        ) = (take, library)
            && top == 0
            && rest == LibraryRest::Top
        {
            let looks = self.clause(player, ("look", "looks"), |c| {
                format!("at {}", c.top_cards(owner, look))
            });
            self.may = true;
            return vec![
                looks,
                "you may exile one of those cards".to_owned(),
                "then put the rest on top of that library in any order".to_owned(),
            ];
        }
        // "Look at the top three cards of target player's library. Exile any number of those
        // cards, then put the rest back in any order."
        if let (
            Taken::Choose(&Choose {
                filter: Filter::Any,
                count: u8::MAX,
                up_to: true,
                to: PutTo::Exile,
                different: None,
            }),
            Some(&owner),
        ) = (take, library)
            && top == 0
            && rest == LibraryRest::Top
        {
            let looks = self.clause(player, ("look", "looks"), |c| {
                format!("at {}", c.top_cards(owner, look))
            });
            return vec![
                looks,
                "exile any number of those cards, then put the rest back in any order".to_owned(),
            ];
        }
        // "Look at the top ten cards of your library, then exile any number of them and put
        // the rest back on top of your library in any order."
        if let (
            Taken::Choose(&Choose {
                filter: Filter::Any,
                count: u8::MAX,
                up_to: true,
                to: PutTo::Exile,
                different: None,
            }),
            None,
            Players::You,
        ) = (take, library, player)
            && top == 0
            && rest == LibraryRest::Top
        {
            let looks = self.clause(player, ("look", "looks"), |c| {
                format!("at {}", c.top_cards(player, look))
            });
            return vec![format!(
                "{looks}, then exile any number of them and put the rest back on top of your \
                 library in any order"
            )];
        }
        // "Look at the top two cards of target opponent's library, then exile one of them."
        if let (
            Taken::Choose(&Choose {
                filter: Filter::Any,
                count,
                up_to: false,
                to: PutTo::Exile,
                different: None,
            }),
            Some(&owner),
            Amount::Fixed(looked),
        ) = (take, library, look)
            && top == 0
            && rest == LibraryRest::Top
            && count.checked_add(1) == Some(looked)
        {
            let looks = self.clause(player, ("look", "looks"), |c| {
                format!("at {}", c.top_cards(owner, look))
            });
            return vec![format!("{looks}, then exile {} of them", number(count))];
        }
        let takes = match take {
            Taken::None => return self.dig_none(player, looks, (top, top_optional), rest),
            Taken::FaceDown(n) => return self.dig_face_down(player, None, look, n, rest),
            // One sentence puts every pile.
            Taken::Choose(choose) if choose.is_into_hand() => {
                let both = self.dig_puts(player, look, choose.count, (top, top_optional), rest);
                return vec![looks, both];
            }
            Taken::PutIf {
                base,
                condition,
                instead,
            } => {
                let base = self.dig_puts(player, look, base, (top, top_optional), rest);
                let condition = self.condition(*condition);
                let instead = self.dig_placement(
                    player,
                    look,
                    instead,
                    (top, top_optional),
                    rest,
                    ("instead put", "instead puts"),
                );
                return vec![looks, base, format!("if {condition}, {instead}")];
            }
            Taken::IntoHand(&amount) => {
                let both = self.dig_amount_into_hand(player, amount, rest);
                return vec![looks, both];
            }
            Taken::ExiledOneOfEachType => self.exile_one_of_each_type(player),
            Taken::OneOfEachColorPair => {
                let whose = self.possessive(player);
                let choose = "for each color pair, choose a card that's exactly those colors \
                              from among them"
                    .to_owned();
                let rest = dig_rest_place(rest, &whose);
                let put = format!("put the chosen cards into {whose} hand and the rest {rest}");
                return vec![looks, choose, put];
            }
            Taken::OneOfEachCastNoncreatureType => self.one_of_each_cast_noncreature_type(player),
            Taken::OneOfEachType => {
                self.may = true;
                let pick = self.clause(player, ("put", "puts"), |c| {
                    format!(
                        "a card of that type from among the revealed cards into {} hand",
                        c.possessive(player)
                    )
                });
                format!("for each card type, {pick}")
            }
            // "Put all Dwarf and Vehicle cards from among them into your hand, then put the
            // rest on the bottom of your library in a random order."
            Taken::RevealAllMatching { filter, to } => {
                let kind = Kind::Card(None);
                let cards = self.noun(filter, kind).every(kind, true);
                let puts = self.clause(player, ("put", "puts"), |c| {
                    let place = c.put_to(player, to);
                    format!("all {cards} from among them {place}")
                });
                let whose = self.possessive(player);
                let rest = dig_rest_place(rest, &whose);
                return vec![format!("{looks}, {puts}, then put the rest {rest}")];
            }
            // "Put a random creature card from among them onto the battlefield. Put the rest
            // on the bottom of your library in a random order."
            Taken::RandomRevealed { filter, to } => {
                let kind = Kind::Card(None);
                let card = self.noun(filter, kind).indefinite(kind);
                let card = card.split_once(' ').map_or(card.as_str(), |(_, noun)| noun);
                let puts = self.clause(player, ("put", "puts"), |c| {
                    let place = c.put_to(player, to);
                    format!("a random {card} from among them {place}")
                });
                let whose = self.possessive(player);
                let rest = dig_rest_place(rest, &whose);
                return vec![looks, puts, format!("put the rest {rest}")];
            }
            Taken::MayTakeRevealed(filter) => {
                self.may = true;
                self.clause(player, ("put", "puts"), |c| {
                    let card = c
                        .noun(filter, Kind::Card(None))
                        .indefinite(Kind::Card(None));
                    format!("{card} from among them into {} hand", c.possessive(player))
                })
            }
            Taken::Choose(&Choose {
                filter,
                count: 1,
                up_to: true,
                to: PutTo::Hand { reveal: true },
                different: None,
            }) => {
                self.may = true;
                self.clause(player, ("reveal", "reveals"), |c| {
                    let card = c
                        .noun(filter, Kind::Card(None))
                        .indefinite(Kind::Card(None));
                    let put = c.verb("put", "puts");
                    format!(
                        "{card} from among them and {put} it into {} hand",
                        c.possessive(player)
                    )
                })
            }
            Taken::Choose(&choose) if choose.to == PutTo::RevealOnTop => {
                return self.dig_reveal_on_top(player, look, looks, choose, rest);
            }
            Taken::Choose(&choose) if matches!(choose.to, PutTo::BattlefieldOrHand { .. }) => {
                return self.dig_battlefield_or_hand(player, looks, choose, rest);
            }
            Taken::Choose(&choose) if matches!(choose.to, PutTo::BattlefieldOrHandIf { .. }) => {
                return self.dig_offered(player, looks, choose, rest);
            }
            Taken::ChooseRevealed(&Choose {
                to: PutTo::MayEnterMatchingElseHand(filter),
                ..
            }) => {
                return self.dig_may_enter_matching(player, looks, *filter);
            }
            // "Put any number of permanent cards from among them onto the battlefield and the rest
            // into your hand."
            Taken::Choose(&choose)
                if choose.count == u8::MAX
                    && matches!(choose.to, PutTo::Battlefield { .. })
                    && top == 0
                    && rest == LibraryRest::Hand =>
            {
                let takes = self.dig_choose(player, choose);
                let rest = dig_rest_place(rest, &self.possessive(player));
                return vec![looks, format!("{takes} and the rest {rest}")];
            }
            Taken::Choose(&choose) => {
                // "You may put any number of ... onto the battlefield", of X cards or before a rest.
                self.may |= (look == Amount::X || matches!(rest, LibraryRest::Bottom(_)))
                    && choose.count == u8::MAX
                    && choose.up_to
                    && matches!(choose.to, PutTo::Battlefield { .. });
                self.dig_choose(player, choose)
            }
            Taken::ChooseAmount(&choose, &amount) => self.dig_choose_amount(player, choose, amount),
            Taken::ChooseTotal(&choose) => self.dig_choose_total(player, choose),
            Taken::ChooseRevealedTotal { choice, budget } => {
                let total = format!(
                    " with total mana value less than or equal to {} from among them",
                    self.amount(*budget)
                );
                let takes =
                    self.dig_choose(player, *choice)
                        .replacen(" from among them", &total, 1);
                let library = self.possessive(player);
                let rest = dig_rest_place(rest, &library);
                return vec![looks, format!("{takes} and the rest {rest}")];
            }
            // "Put all land cards revealed this way into your hand and the rest into your
            // graveyard": a pick of every card that must be made takes them all.
            Taken::ChooseRevealed(&choose)
                if choose.count == u8::MAX
                    && !choose.up_to
                    && matches!(choose.to, PutTo::Hand { reveal: false } | PutTo::Graveyard)
                    && top == 0 =>
            {
                let kind = Kind::Card(None);
                let cards = self.all_of_the_kinds(choose.filter, kind);
                let library = self.possessive(player);
                let rest = dig_rest_place(rest, &library);
                let to = if choose.to == PutTo::Graveyard {
                    "graveyard"
                } else {
                    "hand"
                };
                let puts = format!(
                    "put all {cards} revealed this way into {library} {to} and the rest {rest}"
                );
                return vec![looks, puts];
            }
            Taken::ChooseRevealed(&choose)
                if top == 0 && matches!(rest, LibraryRest::Bottom(_)) && two_kinds(choose) =>
            {
                return vec![looks, self.dig_two_kinds(player, choose, rest)];
            }
            // "Put any number of Dinosaur creature cards from among them onto the battlefield
            // and the rest on the bottom of your library in a random order": any number is
            // already a choice, and one sentence moves every card.
            Taken::ChooseRevealed(&choose)
                if (choose.count == u8::MAX && matches!(choose.to, PutTo::Battlefield { .. })
                    || !choose.up_to)
                    && top == 0
                    && !(said_as_x(look) && choose.up_to && choose.count == u8::MAX)
                    && matches!(rest, LibraryRest::Bottom(_)) =>
            {
                let takes = self.dig_choose(player, choose);
                let library = self.possessive(player);
                let rest = dig_rest_place(rest, &library);
                return vec![looks, format!("{takes} and the rest {rest}")];
            }
            Taken::ChooseRevealed(&choose) => {
                // A pick that must be made has no "may", and bounded "up to N" already permits
                // zero; "up to one" sets `self.may` in `dig_choose_up_to`, and "any number of"
                // keeps "you may".
                self.may = choose.up_to && choose.count == u8::MAX;
                let takes = self.dig_choose(player, choose);
                if choose.up_to
                    && choose.count > 1
                    && choose.count != u8::MAX
                    && top == 0
                    && rest == LibraryRest::Graveyard
                {
                    let library = self.possessive(player);
                    let rest = dig_rest_place(rest, &library);
                    return vec![looks, format!("{takes} and the rest {rest}")];
                }
                if let PutTo::Battlefield { .. } = choose.to
                    && (rest == LibraryRest::Graveyard
                        || look == Amount::X
                            && choose.up_to
                            && choose.count == u8::MAX
                            && matches!(rest, LibraryRest::Bottom(_)))
                {
                    let library = self.possessive(player);
                    let rest = match rest {
                        LibraryRest::Graveyard => format!("into {library} graveyard"),
                        rest => dig_rest_place(rest, &library),
                    };
                    let others = format!(
                        "then put all cards revealed this way that weren't put onto the \
                         battlefield {rest}"
                    );
                    return vec![looks, takes, others];
                }
                takes
            }
            Taken::OneOfEach(filter, to) => {
                self.may = true;
                self.clause(player, ("put", "puts"), |c| {
                    let card = Kind::Card(None);
                    let kinds: Vec<String> = if let Filter::AnyOf(kinds) = *filter {
                        let kinds = kinds.iter();
                        kinds.map(|&k| c.noun(k, card).indefinite(card)).collect()
                    } else {
                        vec![c.noun(*filter, card).indefinite(card)]
                    };
                    let place = c.put_to(player, to);
                    format!("{} from among them {place}", kinds.join(" and/or "))
                })
            }
            Taken::OneOfEachLooked(filter) => {
                self.may = true;
                self.clause(player, ("reveal", "reveals"), |c| {
                    let card = Kind::Card(None);
                    let kinds: Vec<String> = if let Filter::AnyOf(kinds) = *filter {
                        let kinds = kinds.iter();
                        kinds.map(|&k| c.noun(k, card).indefinite(card)).collect()
                    } else {
                        vec![c.noun(*filter, card).indefinite(card)]
                    };
                    let kinds = crate::naming::list(&kinds, "and/or");
                    let whose = c.possessive(player);
                    format!("{kinds} from among them and put them into {whose} hand")
                })
            }
            Taken::MayCastFreeBelow(&below) => {
                self.may = true;
                self.clause(player, ("cast", "casts"), |c| {
                    // The number looked at is already X in the sentence before.
                    let below = if below == look && !matches!(look, Amount::Fixed(_)) {
                        "X".to_owned()
                    } else {
                        c.amount(below)
                    };
                    format!(
                        "a spell with mana value less than {below} from among them without paying its mana cost"
                    )
                })
            }
            Taken::MayCastFree => {
                self.may = true;
                self.clause(player, ("cast", "casts"), |_| {
                    "a spell from among them without paying its mana cost".to_owned()
                })
            }
            Taken::ExileThenShare { .. } => unreachable!("worded by `dig_exile_then_share`"),
            Taken::RevealMayCastBelowOrHand(_) => unreachable!("worded by `dig_reveal_may_cast`"),
            Taken::RevealMayCastFreeAtMost(&at_most) => {
                self.may = true;
                self.clause(player, ("cast", "casts"), |c| {
                    let at_most = if at_most == look && !matches!(look, Amount::Fixed(_)) {
                        "X".to_owned()
                    } else {
                        c.amount(at_most)
                    };
                    format!(
                        "a spell with mana value {at_most} or less from among cards revealed \
                         this way without paying its mana cost"
                    )
                })
            }
            Taken::ChooseLooked(_) => unreachable!("worded as a `Taken::Choose` is"),
            Taken::Alternate { .. } => unreachable!("worded by `dig_alternate`"),
            Taken::SeparatedBy { .. } => unreachable!("worded by `dig_separated_by`"),
            Taken::OpponentSeparatesPiles => unreachable!("worded by `dig_opponent_separates`"),
            Taken::ExiledPiles { .. } => unreachable!("worded by `dig_exiled_piles`"),
            Taken::SearchOneOfTwoPiles { .. } => unreachable!("worded by `dig_search_one_pile`"),
            Taken::ExiledFaceDownPile { .. } => {
                unreachable!("worded by `dig_exiled_face_down_pile`")
            }
            Taken::FaceDownPile { .. }
            | Taken::RevealedPiles { .. }
            | Taken::OneFromRevealedPileRestBottom { .. } => {
                unreachable!("worded by `dig_piles`")
            }
            Taken::ChooseThen(&a, &b) | Taken::ChooseThenRevealed(&a, &b) => {
                return self.dig_twice_or_split(player, looks, a, b, rest, look);
            }
            Taken::ChooseElse(&a, &b) => return self.dig_else(player, looks, a, b, rest),
            Taken::OneOfEachThenOne {
                kinds,
                first,
                others,
            } => return self.dig_each_then_one(player, looks, *kinds, (first, others), rest),
        };
        // "Manifest one of those cards, then put the other on the top or bottom of your
        // library."
        if rest == LibraryRest::TopOrBottom
            && let Taken::Choose(&choose) = take
            && let PutTo::BattlefieldFaceDown(way) = choose.to
        {
            let chosen = self.clause(player, way.verbs(), |_| {
                format!("{} of those cards", number(choose.count))
            });
            let other = self.clause(player, ("put", "puts"), |c| {
                format!("the other {}", other_place(rest, &c.possessive(player)))
            });
            return vec![looks, format!("{chosen}, then {other}")];
        }
        // Cards everyone saw are shuffled back in a sentence of their own: "Then shuffle the
        // rest into your library."
        if rest == LibraryRest::Shuffled && reveals {
            let shuffle = self.clause(player, ("shuffle", "shuffles"), |c| {
                format!("the rest into {} library", c.possessive(player))
            });
            return vec![looks, takes, format!("then {shuffle}")];
        }
        // "Put one of them into your graveyard" of two cards: the other stays where it was, so
        // nothing is said about it.
        if rest == LibraryRest::Top
            && top == 0
            && let (Taken::Choose(choose), Amount::Fixed(total)) = (take, look)
            && u16::from(choose.count) + 1 == u16::from(total)
            && !choose.up_to
            && choose.to == PutTo::Graveyard
        {
            return vec![looks, takes];
        }
        if rest == LibraryRest::Shuffled {
            let shuffle = self.verb("shuffle", "shuffles");
            return vec![looks, format!("{takes}, then {shuffle}")];
        }
        let rest_clause = if top == 0 && rest == LibraryRest::Exile {
            self.clause(player, ("exile", "exiles"), |_| "the rest".to_owned())
        } else {
            let putter = owner.unwrap_or(player);
            self.clause(putter, ("put", "puts"), |c| {
                let library = c.possessive(putter);
                if top > 0 {
                    format!(
                        "{}{} of the rest on top of {library} library and {}",
                        up_to(top_optional),
                        number(top),
                        dig_rest(c, rest, &library)
                    )
                } else {
                    format!("the rest {}", dig_rest_place(rest, &library))
                }
            })
        };
        vec![looks, takes, rest_clause]
    }

    /// "Choose from among them a card with flying, a card with first strike, and so on for
    /// ...", then where the chosen cards and the rest go.
    fn dig_each_then_one(
        &mut self,
        player: Players,
        looks: String,
        kinds: Filter,
        (first, others): (PutTo, PutTo),
        rest: LibraryRest,
    ) -> Vec<String> {
        let card = Kind::Card(None);
        let listed = if let Filter::AnyOf(listed) = kinds {
            listed
        } else {
            &[]
        };
        let nouns: Vec<String> = (listed.iter())
            .map(|&kind| self.noun(kind, card).indefinite(card))
            .collect();
        let (named, more) = nouns.split_at(nouns.len().min(2));
        let more: Vec<String> = (more.iter())
            .map(|noun| noun.trim_start_matches("a card with ").to_owned())
            .collect();
        let choose = format!(
            "choose from among them {}, and so on for {}",
            named.join(", "),
            crate::naming::list(&more, "and")
        );
        let (first, others) = (self.put_to(player, first), self.put_to(player, others));
        let whose = self.possessive(player);
        let put = format!(
            "put one of the chosen cards {first}, the other chosen cards {others}, and the rest {}",
            other_place(rest, &whose)
        );
        vec![looks, choose, put]
    }
}

/// Whether the look is of "the top X cards", which "you may" then puts any number of.
fn said_as_x(look: Amount) -> bool {
    matches!(look, Amount::X | Amount::Greatest(..))
}
