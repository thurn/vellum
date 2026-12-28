//! Lists of cards that answer a filter for 64 cards at a time.
//!
//! The generator often needs the first card of a list that a compound filter accepts, such as
//! "a creature with flying that is no artifact". The filters differ from card to card, but they
//! are made of the same few parts, so a search that read each card for each filter asked
//! "is this a creature?" of the same cards again for every new filter, and the time to generate
//! every card's scenarios grew with the square of the number of cards. A [`Candidates`] asks
//! each part of each card once and keeps the answers as bits. A [`Question`] combines the bits of
//! its parts, and reads the list only as far as the first card that its caller takes.

use std::sync::{Arc, OnceLock};

use vellum_card::{CardDef, Filter, Zone};
use vellum_scenario::Permanent;

use super::position::partners::printed;
use super::searches::Kept;

/// The number of cards in a block, the bits of a `u64`.
const BLOCK: usize = 64;

/// A list of cards, with every answer they have given. Meant for a `static`: the cards do not
/// change while the program runs.
pub(super) struct Candidates {
    cards: Vec<&'static CardDef>,
    parts: Kept<Filter, Part>,
}

/// The answers of the cards to one part of a filter, a block at a time as they are asked for.
pub(super) type Part = Box<[OnceLock<Answers>]>;

/// What the 64 cards of a block answer, one bit for each card. A card with neither bit has no
/// known answer, and no card has both.
#[derive(Clone, Copy)]
pub(super) struct Answers {
    yes: u64,
    no: u64,
}

impl Answers {
    /// The same answer from every card.
    const fn same(answer: Option<bool>) -> Self {
        match answer {
            Some(true) => Self { yes: !0, no: 0 },
            Some(false) => Self { yes: 0, no: !0 },
            None => Self { yes: 0, no: 0 },
        }
    }
}

/// How the parts of a filter are read that the printing of a card does not decide.
#[derive(Clone, Copy)]
pub(super) struct Reading<'a> {
    /// Where the cards are.
    pub zone: Zone,
    /// Whether they are tapped.
    pub tapped: bool,
    /// The answer to a part that every card answers alike, such as who controls it. `None`
    /// leaves the part to the printing of each card.
    pub alike: &'a dyn Fn(Filter) -> Option<Option<bool>>,
    /// Whether a part that a printing cannot answer counts as a "no".
    pub unknown_is_no: bool,
}

/// A filter to ask the cards of one [`Candidates`], alone or combined with others. Its answers
/// combine as those of [`matches`](super::position::partners::matches) do: an "all of" is a
/// "no" as soon as one part is, and has no known answer when a part has none.
pub(super) enum Question {
    Alike(Option<bool>),
    Part {
        answers: Arc<Part>,
        filter: Filter,
        unknown_is_no: bool,
    },
    Not(Box<Self>),
    /// Whether a question has any other answer than "yes".
    NotKnown(Box<Self>),
    All(Vec<Self>),
    AnyOf(Vec<Self>),
}

impl Question {
    fn answers(&self, cards: &[&'static CardDef], block: usize) -> Answers {
        match self {
            Self::Alike(answer) => Answers::same(*answer),
            Self::Part {
                answers,
                filter,
                unknown_is_no,
            } => {
                let mut found = *answers[block].get_or_init(|| read(*filter, cards, block));
                if *unknown_is_no {
                    found.no = !found.yes;
                }
                found
            }
            Self::Not(inner) => {
                let Answers { yes, no } = inner.answers(cards, block);
                Answers { yes: no, no: yes }
            }
            Self::NotKnown(inner) => {
                let known = inner.answers(cards, block).yes;
                Answers {
                    yes: !known,
                    no: known,
                }
            }
            Self::All(parts) => {
                let mut all = Answers::same(Some(true));
                for part in parts {
                    let one = part.answers(cards, block);
                    all.yes &= one.yes;
                    all.no |= one.no;
                    if all.no == !0 {
                        break;
                    }
                }
                all
            }
            Self::AnyOf(parts) => {
                let mut any = Answers::same(Some(false));
                for part in parts {
                    let one = part.answers(cards, block);
                    any.yes |= one.yes;
                    any.no &= one.no;
                    if any.yes == !0 {
                        break;
                    }
                }
                any
            }
        }
    }

    /// The cards of a block that are known to answer "yes".
    fn accepted(&self, cards: &[&'static CardDef], block: usize) -> u64 {
        let Self::All(parts) = self else {
            return self.answers(cards, block).yes;
        };
        // One part that no card of the block meets settles it.
        let mut yes = !0;
        for part in parts {
            yes &= part.accepted(cards, block);
            if yes == 0 {
                break;
            }
        }
        yes
    }
}

/// What the cards of one block answer to a part of a filter, by their printing alone.
fn read(filter: Filter, cards: &[&'static CardDef], block: usize) -> Answers {
    let mut found = Answers::same(None);
    for (i, card) in cards.iter().skip(block * BLOCK).take(BLOCK).enumerate() {
        let permanent = Permanent::new(card.name);
        match printed(filter, permanent, card.front(), Zone::Battlefield) {
            Some(true) => found.yes |= 1 << i,
            Some(false) => found.no |= 1 << i,
            None => {}
        }
    }
    found
}

/// Every card of [`partner_cards`](super::partner_cards), in its order.
pub(super) fn partners() -> &'static Candidates {
    static PARTNERS: OnceLock<Candidates> = OnceLock::new();
    PARTNERS.get_or_init(|| Candidates::new(super::partner_cards().to_vec()))
}

impl Candidates {
    pub fn new(cards: Vec<&'static CardDef>) -> Self {
        Self {
            cards,
            parts: Kept::new(),
        }
    }

    /// Every card, in the order of the list.
    pub fn cards(&self) -> &[&'static CardDef] {
        &self.cards
    }

    /// `filter` as a question to these cards, their front faces up.
    pub fn ask(&self, filter: Filter, reading: Reading<'_>) -> Question {
        let ask = |part: &Filter| self.ask(*part, reading);
        if let Some(answer) = (reading.alike)(filter) {
            return Question::Alike(answer);
        }
        match filter {
            Filter::All(parts) => Question::All(parts.iter().map(ask).collect()),
            Filter::AnyOf(parts) => Question::AnyOf(parts.iter().map(ask).collect()),
            Filter::Not(part) => Question::Not(Box::new(ask(part))),
            // The two parts whose answer `printed` takes from where a card is and how it lies.
            Filter::Tapped => Question::Alike(Some(reading.tapped)),
            Filter::InZone(zone) => Question::Alike(Some(zone == reading.zone)),
            part => Question::Part {
                answers: self.parts.get(part, || {
                    let blocks = self.cards.len().div_ceil(BLOCK);
                    std::iter::repeat_with(OnceLock::new).take(blocks).collect()
                }),
                filter: part,
                unknown_is_no: reading.unknown_is_no,
            },
        }
    }

    /// The cards known to answer "yes" to `question`, which these cards were asked, in the order
    /// of the list.
    pub fn accepted(&self, question: Question) -> impl Iterator<Item = &'static CardDef> {
        // Written out, and stepping over the cards that do not fit: a search that finds nothing
        // reads every block, and most of those hold no card that fits.
        let mut block = 0;
        let mut left = 0;
        std::iter::from_fn(move || {
            while left == 0 {
                let first = block * BLOCK;
                let count = self.cards.len().checked_sub(first).filter(|&n| n > 0)?;
                left = question.accepted(&self.cards, block);
                if count < BLOCK {
                    left &= (1 << count) - 1;
                }
                block += 1;
            }
            let card = self.cards[(block - 1) * BLOCK + left.trailing_zeros() as usize];
            left &= left - 1;
            Some(card)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::position::partners::{ask, matches};
    use super::*;
    use std::collections::HashSet;
    use vellum_card::Seat;

    /// Each filter that a card names picks the cards that reading them one by one does, in every
    /// zone and tapped or not, from a list whose last block is not full.
    #[test]
    fn a_question_accepts_what_reading_each_card_does() {
        let every_card = crate::CARDS.cards();
        let some = every_card.iter().step_by(every_card.len() / 150);
        let pool = Candidates::new(some.copied().collect());
        assert!(pool.cards().len() > 2 * BLOCK && !pool.cards().len().is_multiple_of(BLOCK));
        let mut known = HashSet::new();
        let mut filters = Vec::new();
        for card in every_card {
            card.filters(&mut |filter| {
                if known.insert(*filter) {
                    filters.push(*filter);
                }
            });
        }
        let readings = [
            (Seat::P0, Zone::Battlefield, true),
            (Seat::P1, Zone::Battlefield, false),
            (Seat::P0, Zone::Library, false),
        ];
        for filter in filters {
            for (seat, zone, tapped) in readings {
                let answer = |card: &CardDef| {
                    let mut permanent = Permanent::new(card.name);
                    permanent.tapped = tapped;
                    matches(filter, seat, &|part| {
                        printed(part, permanent, card.front(), zone)
                    })
                };
                let ask = || ask(&pool, filter, seat, zone, tapped);
                for (question, wanted) in [
                    (ask(), Some(true)),
                    (Question::Not(Box::new(ask())), Some(false)),
                ] {
                    let found: Vec<_> = pool.accepted(question).map(|card| card.name).collect();
                    let read = pool.cards().iter().filter(|card| answer(card) == wanted);
                    let read: Vec<_> = read.map(|card| card.name).collect();
                    assert_eq!(found, read, "{filter:?} is {wanted:?} in {zone:?}");
                }
            }
        }
    }
}
