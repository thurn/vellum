//! The looks with a sentence shape of their own, and the parts of a sentence they share.

use super::up_to;
use crate::effect::{Amount, LibraryRest, Objects, Players};
use crate::filter::Filter;
use crate::render::Ctx;
use crate::render::filters::Kind;
use crate::render::moves::dig_rest_place;
use crate::render::words::number;
use crate::render::zones::put::{dig_rest, other_place};

impl Ctx {
    /// "Look at the top ten cards of your library, exile up to two creature cards from among them,
    /// then shuffle. Target opponent may choose one of the exiled cards and put it onto the
    /// battlefield under their control. Put the rest onto the battlefield under your control."
    pub(super) fn dig_exile_then_share(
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
    pub(super) fn dig_reveal_may_cast(
        &mut self,
        player: Players,
        look: Amount,
        below: Amount,
    ) -> Vec<String> {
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
    pub(super) fn dig_alternate(&mut self, player: Players, look: Amount) -> Vec<String> {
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

    /// The piles of a dig that takes no card into the hand.
    pub(super) fn dig_none(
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
        // "Target player looks at the top three cards of their library, puts one of them back on
        // top of their library, then exiles the rest."
        if top > 0 && !top_optional && player != Players::You && rest == LibraryRest::Exile {
            return vec![format!(
                "{looks}, puts {} of them back on top of their library, then exiles the rest",
                number(top)
            )];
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
    pub(super) fn dig_puts(
        &mut self,
        player: Players,
        look: Amount,
        n: u8,
        (top, top_optional): (u8, bool),
        rest: LibraryRest,
    ) -> String {
        self.dig_placement(player, look, n, (top, top_optional), rest, ("put", "puts"))
    }

    pub(super) fn dig_placement(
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
