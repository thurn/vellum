//! Templates for a look at, or a reveal of, the top of a library that puts some of the cards in
//! one place and the rest in another ([`Effect::Dig`](crate::Effect::Dig)).

use super::super::Ctx;
use super::super::filters::Kind;
use super::super::moves::dig_rest_place;
use super::super::words::number;
use super::put::{dig_rest, other_place};
use crate::effect::{Amount, Choose, ChooseTotal, LibraryRest, Objects, Players, PutTo, Taken};
use crate::filter::Filter;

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
            return self.look_and_put_back(player, look);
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
        if let Taken::OpponentSeparatesPiles = take {
            return self.dig_opponent_separates(player, look, rest);
        }
        if let Taken::SeparatedBy { separator } = take {
            return self.dig_separated_by(look, *separator, rest);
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
                | Taken::ChooseRevealed(_)
                | Taken::RevealMayCastFreeAtMost(_)
                | Taken::ChooseThenRevealed(..)
                | Taken::OneOfEach(..)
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
                // "Look at the top X cards of your library. You may put any number of ... onto
                // the battlefield."
                self.may |= look == Amount::X
                    && choose.count == u8::MAX
                    && choose.up_to
                    && matches!(choose.to, PutTo::Battlefield { .. });
                self.dig_choose(player, choose)
            }
            Taken::ChooseAmount(&choose, &amount) => self.dig_choose_amount(player, choose, amount),
            Taken::ChooseTotal(&choose) => self.dig_choose_total(player, choose),
            // "Put all land cards revealed this way into your hand and the rest into your
            // graveyard": a pick of every card that must be made takes them all.
            Taken::ChooseRevealed(&choose)
                if choose.count == u8::MAX
                    && !choose.up_to
                    && choose.to == PutTo::Hand { reveal: false }
                    && top == 0 =>
            {
                let kind = Kind::Card(None);
                let cards = self.noun(choose.filter, kind).plural(kind);
                let library = self.possessive(player);
                let rest = dig_rest_place(rest, &library);
                let puts = format!(
                    "put all {cards} revealed this way into {library} hand and the rest {rest}"
                );
                return vec![looks, puts];
            }
            // "Put any number of Dinosaur creature cards from among them onto the battlefield
            // and the rest on the bottom of your library in a random order": any number is
            // already a choice, and one sentence moves every card.
            Taken::ChooseRevealed(&choose)
                if (choose.count == u8::MAX && matches!(choose.to, PutTo::Battlefield { .. })
                    || !choose.up_to)
                    && top == 0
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
                    && rest == LibraryRest::Graveyard
                {
                    let others = "then put all cards revealed this way that weren't put onto the \
                                  battlefield into your graveyard";
                    return vec![looks, takes, others.to_owned()];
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
            Taken::FaceDownPile { .. } | Taken::RevealedPiles { .. } => {
                unreachable!("worded by `dig_piles`")
            }
            Taken::ChooseThen(&a, &b) | Taken::ChooseThenRevealed(&a, &b) => {
                return self.dig_twice(player, looks, a, b, rest, look);
            }
            Taken::ChooseElse(&a, &b) => return self.dig_else(player, looks, a, b, rest),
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

    /// "Look at the top ten cards of your library, exile up to two creature cards from among them,
    /// then shuffle. Target opponent may choose one of the exiled cards and put it onto the
    /// battlefield under their control. Put the rest onto the battlefield under your control."
    fn dig_exile_then_share(
        &mut self,
        player: Players,
        look: Amount,
        (filter, max): (Filter, u8),
        chooser: Players,
    ) -> Vec<String> {
        let exiles = self.clause(player, ("look", "looks"), |c| {
            let kind = Kind::Card(None);
            let noun = c.noun(filter, kind);
            let cards = if max == 1 {
                noun.singular(kind)
            } else {
                noun.plural(kind)
            };
            let (exile, shuffle) = (c.verb("exile", "exiles"), c.verb("shuffle", "shuffles"));
            format!(
                "at {}, {exile} up to {} {cards} from among them, then {shuffle}",
                c.top_cards(player, look),
                number(max)
            )
        });
        self.may = true;
        let takes = self.clause(chooser, ("choose", "chooses"), |c| {
            let whose = c.possessive(chooser);
            format!("one of the exiled cards and put it onto the battlefield under {whose} control")
        });
        let rest = self.clause(player, ("put", "puts"), |c| {
            let whose = c.possessive(player);
            format!("the rest onto the battlefield under {whose} control")
        });
        vec![exiles, takes, rest]
    }

    /// "Reveal the top card of your library. You may cast it without paying its mana cost if it's a
    /// spell with lesser mana value. If you don't cast it, put it into your hand." Below another
    /// number than the mana value of the spell that triggered, "with mana value less than [n]".
    fn dig_reveal_may_cast(&mut self, player: Players, look: Amount, below: Amount) -> Vec<String> {
        let reveals = self.clause(player, ("reveal", "reveals"), |c| c.top_cards(player, look));
        let lesser = if below == Amount::ManaValue(Objects::TriggeredOn) {
            "lesser mana value".to_owned()
        } else {
            format!("mana value less than {}", self.amount(below))
        };
        self.may = true;
        let casts = self.clause(player, ("cast", "casts"), |_| {
            format!("it without paying its mana cost if it's a spell with {lesser}")
        });
        let puts = self.clause(player, ("put", "puts"), |c| {
            format!("it into {} hand", c.possessive(player))
        });
        vec![reveals, casts, format!("if you don't cast it, {puts}")]
    }

    /// "Reveal the top five cards of your library. Put one of them into your hand. Then choose
    /// an opponent. They put one on the bottom of your library. Then you put one into your
    /// hand. Then they put one on the bottom of your library. Put the other into your hand."
    fn dig_alternate(&mut self, player: Players, look: Amount) -> Vec<String> {
        let Amount::Fixed(cards) = look else {
            unreachable!("cards are taken in turns from a fixed number");
        };
        let mut clauses = vec![
            self.clause(player, ("reveal", "reveals"), |c| c.top_cards(player, look)),
            "put one of them into your hand".to_owned(),
            "then choose an opponent".to_owned(),
        ];
        for turn in 1..cards {
            let yours = turn % 2 == 0;
            let last = turn + 1 == cards;
            clauses.push(match (yours, last) {
                (true, true) => "put the other into your hand".to_owned(),
                (false, true) => "they put the other on the bottom of your library".to_owned(),
                (true, false) => "then you put one into your hand".to_owned(),
                (false, false) if turn == 1 => {
                    "they put one on the bottom of your library".to_owned()
                }
                (false, false) => "then they put one on the bottom of your library".to_owned(),
            });
        }
        clauses
    }

    /// "Look at the top five cards of your library and separate them into a face-down pile and a
    /// face-up pile. An opponent chooses one of those piles. Put that pile into your hand and the
    /// other into your graveyard."
    fn dig_piles(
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
        let other_to = if matches!(rest, LibraryRest::Bottom(vellum_card::LibraryOrder::Any)) {
            "on the bottom of your library in any order"
        } else {
            "into your graveyard"
        };
        vec![
            separates,
            picks.to_owned(),
            format!("put that pile into your hand and the other {other_to}"),
        ]
    }

    /// "Exile the top three cards of your library in a face-down pile, then exile the top three
    /// cards of your library in another face-down pile. Look at the cards in each pile, then
    /// turn a pile of your choice face up. An opponent chooses one of those piles. Put that pile
    /// into your hand and the other into your graveyard."
    fn dig_exiled_piles(&mut self, player: Players, look: Amount, chooser: Players) -> Vec<String> {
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

    /// "Choose an opponent. They look at the top four cards of your library and separate them
    /// into a face-down pile and a face-up pile. Put one pile into your hand and the other into
    /// your graveyard."
    fn dig_separated_by(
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
        let other_to = if matches!(rest, LibraryRest::Bottom(vellum_card::LibraryOrder::Any)) {
            "on the bottom of your library in any order"
        } else {
            "into your graveyard"
        };
        let cards = self.top_cards(Players::You, look);
        vec![
            chosen.to_owned(),
            format!(
                "they look at {cards} and separate them into a face-down pile and a face-up pile"
            ),
            format!("put one pile into your hand and the other {other_to}"),
        ]
    }

    /// "Reveal the top X cards of your library. An opponent separates those cards into two
    /// piles. Put one pile into your hand and the other into your graveyard" (or on the bottom
    /// of your library in any order).
    fn dig_opponent_separates(
        &mut self,
        player: Players,
        look: Amount,
        rest: LibraryRest,
    ) -> Vec<String> {
        let reveals = self.clause(player, ("reveal", "reveals"), |c| c.top_cards(player, look));
        let other_to = if matches!(rest, LibraryRest::Bottom(vellum_card::LibraryOrder::Any)) {
            "on the bottom of your library in any order"
        } else {
            "into your graveyard"
        };
        vec![
            reveals,
            "an opponent separates those cards into two piles".to_owned(),
            format!("put one pile into your hand and the other {other_to}"),
        ]
    }

    /// "Choose any number of artifact and/or land cards revealed this way. Put all nonland cards
    /// chosen this way onto the battlefield, then put all land cards chosen this way onto the
    /// battlefield tapped, then put the rest on the bottom of your library in a random order."
    fn dig_lands_tapped(
        &mut self,
        player: Players,
        look: Amount,
        choose: Choose,
        rest: LibraryRest,
    ) -> Vec<String> {
        let looks = self.clause(player, ("reveal", "reveals"), |c| c.top_cards(player, look));
        let chooses = self.clause(player, ("choose", "chooses"), |c| {
            let kind = Kind::Card(None);
            // "Artifact and/or land cards".
            let cards = if let Filter::AnyOf(&[first, second]) = choose.filter {
                let [first, second] = [first, second].map(|one| c.noun(one, kind).plural(kind));
                let first = first.strip_suffix(" cards").unwrap_or(&first);
                format!("{first} and/or {second}")
            } else {
                c.noun(choose.filter, kind).plural(kind)
            };
            format!("any number of {cards} revealed this way")
        });
        let rest = dig_rest_place(rest, &self.possessive(player));
        let puts = format!(
            "put all nonland cards chosen this way onto the battlefield, then put all land \
             cards chosen this way onto the battlefield tapped, then put the rest {rest}"
        );
        vec![looks, chooses, puts]
    }

    /// The piles of a dig that takes no card into the hand.
    fn dig_none(
        &mut self,
        player: Players,
        looks: String,
        (top, top_optional): (u8, bool),
        rest: LibraryRest,
    ) -> Vec<String> {
        // "Put up to two of them back on top of your library in any order and the rest into
        // your graveyard": one sentence, without a "may".
        if top > 1 && top_optional && rest == LibraryRest::Graveyard {
            let puts = self.clause(player, ("put", "puts"), |c| {
                let library = c.possessive(player);
                format!(
                    "up to {} of them back on top of {library} library in any order and the rest \
                     into {library} graveyard",
                    number(top)
                )
            });
            return vec![looks, puts];
        }
        if top > 0 && top_optional && matches!(rest, LibraryRest::Exile | LibraryRest::Graveyard) {
            self.may = true;
            let puts = self.clause(player, ("put", "puts"), |c| {
                format!(
                    "{} of those cards back on top of {} library",
                    number(top),
                    c.possessive(player)
                )
            });
            let others = if rest == LibraryRest::Exile {
                self.clause(player, ("exile", "exiles"), |_| "the rest".to_owned())
            } else {
                self.clause(player, ("put", "puts"), |c| {
                    format!("the rest into {} graveyard", c.possessive(player))
                })
            };
            return vec![looks, puts, others];
        }
        if top == 0 && rest == LibraryRest::Exile {
            let exiles = self.clause(player, ("exile", "exiles"), |_| "them".to_owned());
            return vec![looks, exiles];
        }
        let puts = self.clause(player, ("put", "puts"), |c| {
            let library = c.possessive(player);
            if top > 0 {
                format!(
                    "{}{} of them on top of {library} library and {}",
                    up_to(top_optional),
                    number(top),
                    dig_rest(c, rest, &library)
                )
            } else {
                format!("them {}", dig_rest_place(rest, &library))
            }
        });
        vec![looks, puts]
    }

    /// The hand, top and rest piles of a dig with a fixed number of hand picks.
    fn dig_puts(
        &mut self,
        player: Players,
        look: Amount,
        n: u8,
        (top, top_optional): (u8, bool),
        rest: LibraryRest,
    ) -> String {
        self.dig_placement(player, look, n, (top, top_optional), rest, ("put", "puts"))
    }

    fn dig_placement(
        &mut self,
        player: Players,
        look: Amount,
        n: u8,
        (top, top_optional): (u8, bool),
        rest: LibraryRest,
        verb: (&str, &str),
    ) -> String {
        self.clause(player, verb, |c| {
            let library = c.possessive(player);
            if top > 0 {
                if let Amount::Fixed(total) = look
                    && !top_optional
                    && matches!(rest, LibraryRest::Bottom(_))
                    && u16::from(n) + u16::from(top) + 1 == u16::from(total)
                {
                    format!(
                        "{} of those cards into {library} hand, {} on top of {library} \
                                 library, and one on the bottom of {library} library",
                        number(n),
                        number(top)
                    )
                } else {
                    format!(
                        "{} of those cards into {library} hand, {}{} on top of {library} \
                                 library, and {}",
                        number(n),
                        up_to(top_optional),
                        number(top),
                        dig_rest(c, rest, &library)
                    )
                }
            } else if let Amount::Fixed(total) = look
                && u16::from(n) + 1 == u16::from(total)
                && rest != LibraryRest::Exile
                && verb.0 == "put"
            {
                // One card is left, so Oracle says "the other", and a single card on the
                // bottom has no order: "Put one of them into your hand and the other on the
                // bottom of your library." An "instead put" keeps the words of the sentence it
                // replaces, as Flow State's "instead put two of them into your hand and the
                // rest on the bottom of your library in any order" does.
                format!(
                    "{} of them into {library} hand and the other {}",
                    number(n),
                    other_place(rest, &library)
                )
            } else {
                format!(
                    "{} of them into {library} hand and {}",
                    number(n),
                    dig_rest(c, rest, &library)
                )
            }
        })
    }
}
