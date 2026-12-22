//! Templates for where looked-at, revealed and found cards go ([`PutTo`]): Collected
//! Company's "Put up to two creature cards with mana value 3 or less from among them onto the
//! battlefield", Hermit Druid's "Put that card into your hand and all other cards revealed
//! this way into your graveyard" and Cultivate's "put one onto the battlefield tapped and the
//! other into your hand".

use super::super::Ctx;
use super::super::filters::Kind;
use super::super::moves::dig_rest_place;
use super::super::words::number;
use crate::effect::{Choose, LibraryRest, Objects, Players, PutTo, Revealed};
use crate::filter::Filter;

impl Ctx {
    /// "The owner of target creature or enchantment puts it into their library second from the
    /// top or on the bottom": what each object's owner does with it, at a place they choose.
    pub(super) fn owner_puts(&mut self, objects: Objects, plural: bool, place: &str) -> String {
        let (owner, library) = if plural {
            ("the owners of", "libraries")
        } else {
            ("the owner of", "library")
        };
        let (puts, it) = if plural {
            ("put", "them")
        } else {
            ("puts", "it")
        };
        let what = self.objects(objects);
        self.plural = plural;
        self.other_subject = true;
        format!("{owner} {what} {puts} {it} into their {library} {place}")
    }

    /// The pick of a [`crate::Taken::Choose`] that no older wording covers: "put up to two
    /// creature cards with mana value 3 or less from among them onto the battlefield", "you
    /// may put a land card from among them onto the battlefield tapped", "exile any number of
    /// them".
    pub(in crate::render) fn dig_choose(&mut self, player: Players, choose: Choose) -> String {
        let kind = Kind::Card(None);
        let one_at_most = choose.count == 1 && choose.up_to;
        if one_at_most {
            self.may = true;
        }
        let verb = match choose.to {
            PutTo::Hand { reveal: true } => ("reveal", "reveals"),
            PutTo::Exile => ("exile", "exiles"),
            PutTo::Hand { reveal: false } | PutTo::Battlefield { .. } | PutTo::Graveyard => {
                ("put", "puts")
            }
        };
        self.clause(player, verb, |c| {
            let cards = if choose.filter == Filter::Any {
                match (choose.count, choose.up_to) {
                    (u8::MAX, _) => "any number of them".to_owned(),
                    (1, _) => "one of them".to_owned(),
                    (n, true) => format!("up to {} of them", number(n)),
                    (n, false) => format!("{} of them", number(n)),
                }
            } else {
                let noun = c.noun(choose.filter, kind);
                let cards = match (choose.count, choose.up_to) {
                    (u8::MAX, _) => format!("any number of {}", noun.plural(kind)),
                    (1, _) => noun.indefinite(kind),
                    (n, true) => format!("up to {} {}", number(n), noun.plural(kind)),
                    (n, false) => format!("{} {}", number(n), noun.plural(kind)),
                };
                format!("{cards} from among them")
            };
            let them = if choose.count == 1 { "it" } else { "them" };
            match choose.to {
                PutTo::Hand { reveal: true } => {
                    let put = c.verb("put", "puts");
                    format!(
                        "{cards} and {put} {them} into {} hand",
                        c.possessive(player)
                    )
                }
                PutTo::Exile => cards,
                to @ (PutTo::Hand { reveal: false }
                | PutTo::Battlefield { .. }
                | PutTo::Graveyard) => format!("{cards} {}", c.put_to(player, to)),
            }
        })
    }

    /// Where [`PutTo`] puts a card, after the verb "put": "into your hand", "onto the
    /// battlefield tapped", "into your graveyard", "into exile".
    pub(in crate::render) fn put_to(&mut self, player: Players, to: PutTo) -> String {
        match to {
            PutTo::Hand { .. } => format!("into {} hand", self.possessive(player)),
            PutTo::Battlefield { tapped: false } => "onto the battlefield".to_owned(),
            PutTo::Battlefield { tapped: true } => "onto the battlefield tapped".to_owned(),
            PutTo::Graveyard => format!("into {} graveyard", self.possessive(player)),
            PutTo::Exile => "into exile".to_owned(),
        }
    }

    /// "Reveal cards from the top of your library until you reveal a basic land card. Put that
    /// card into your hand and all other cards revealed this way into your graveyard."
    pub(in crate::render) fn reveal_until_then(
        &mut self,
        player: Players,
        filter: Filter,
        then: Revealed,
    ) -> Vec<String> {
        let reveal = self.reveal_until(player, filter);
        let put = self.clause(player, ("put", "puts"), |c| {
            let found = c.put_to(player, then.found);
            let library = c.possessive(player);
            let rest = match then.rest {
                LibraryRest::Graveyard => {
                    format!("all other cards revealed this way into {library} graveyard")
                }
                rest @ (LibraryRest::Bottom(_) | LibraryRest::Top | LibraryRest::Exile) => {
                    format!("the rest {}", dig_rest_place(rest, &library))
                }
            };
            format!("that card {found} and {rest}")
        });
        vec![reveal, put]
    }

    /// A search's split between two places: "put one onto the battlefield tapped and the
    /// other into your hand", or "the others" when it may find more than two, with
    /// "reveal those cards" first when either destination reveals.
    pub(in crate::render) fn found_split(
        &mut self,
        player: Players,
        (first, rest): (PutTo, PutTo),
        put: &str,
        two: bool,
    ) -> String {
        let reveal = matches!(
            (first, rest),
            (PutTo::Hand { reveal: true }, _) | (_, PutTo::Hand { reveal: true })
        );
        let first_text = self.put_to(player, first);
        let rest_text = self.put_to(player, rest);
        let other = if two { "the other" } else { "the others" };
        let split = format!("{put} one {first_text} and {other} {rest_text}");
        if reveal {
            let reveal_verb = if self.may {
                "reveal"
            } else {
                self.verb("reveal", "reveals")
            };
            format!("{reveal_verb} those cards, {split}")
        } else {
            split
        }
    }
}
