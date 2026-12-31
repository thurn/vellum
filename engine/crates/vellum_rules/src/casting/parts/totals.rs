//! A cost part paid with any number of graveyard cards that reach a total together: N card
//! types among them ([`Measure::CardTypes`]), as Nethergoyf's escape's "Exile any number of
//! other cards from your graveyard with four or more card types among them", or a total mana
//! value of N ([`Measure::TotalManaValue`]), collecting evidence, or N mana symbols of a color
//! ([`Measure::ManaSymbols`]).
//!
//! Implements: CR 205.2b, CR 701.59
//!
//! A card of more than one type counts for each of them
//! ([CR 205.2b](https://yawgatog.com/resources/magic-rules/#R2052b)): "Some objects have more
//! than one card type (for example, an artifact creature). Such objects satisfy the criteria
//! for any effect that applies to any of their card types." So the measure is the number of
//! types in the union of the cards' types, not a matching of one card to each type as
//! [`vellum_card::Taken::OneOfEachType`] needs.
//!
//! Collecting evidence ([CR 701.59a]): "To “collect evidence N” means to exile any number of
//! cards from your graveyard with total mana value N or greater." A player who can't reach N
//! can't collect evidence at all ([CR 701.59b]): "If a player is given the choice to collect
//! evidence but is unable to exile cards with total mana value N or greater from their
//! graveyard (usually because there aren’t enough cards to do so) they can’t choose to collect
//! evidence." So such a cost is not payable, and an effect that offers it asks
//! nothing ([`may_collect`]).
//!
//! [CR 701.59a]: https://yawgatog.com/resources/magic-rules/#R70159a
//! [CR 701.59b]: https://yawgatog.com/resources/magic-rules/#R70159b

use vellum_card::Colors;
use vellum_card::mana::devotion_symbols;

use crate::bitboard::Bitboard;
use crate::card::{Measure, Types};
use crate::decision::{Candidates, OPTIONS, Opt};
use crate::engine::collapse_in_order;
use crate::fixed::Full;
use crate::layout::{Layout, Queue};
use crate::replacement::event::Sink;
use crate::state::{CastStep, Casting, StackItem, State};
use crate::table::GameTable;
use vellum_kernel::UnsignedNumber as _;

use super::super::costs::{graveyard_start, remember_cost_pick};
use super::graveyard::{self, Share};
use super::{candidates_through, itself, part_being_paid, pay, pay_with_all, step, top};

/// What the cards of a part paid toward a total must reach together.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Total {
    /// This many card types among them.
    CardTypes(u8),
    /// This much mana value in all.
    ManaValue(u8),
    /// This many mana symbols of these colors among their mana costs.
    ManaSymbols(u8, Colors),
}

impl Total {
    /// The total a measure asks for, if it asks for one.
    pub(crate) const fn of(measure: Measure) -> Option<Total> {
        match measure {
            Measure::CardTypes(n) => Some(Total::CardTypes(n)),
            Measure::TotalManaValue(n) => Some(Total::ManaValue(n)),
            Measure::ManaSymbols(n, colors) => Some(Total::ManaSymbols(n, colors)),
            Measure::Count(_)
            | Measure::TotalPower(_)
            | Measure::ForGeneric(_)
            | Measure::ForGenericX
            | Measure::ForMana
            | Measure::AtLeast(_)
            | Measure::DifferentNames(_)
            | Measure::SameName(_)
            | Measure::SharedColor(_)
            | Measure::SharedCardType(_)
            | Measure::SharedCreatureType(_)
            | Measure::EachOf(_)
            | Measure::UpTo(_)
            | Measure::All
            | Measure::HalfUp
            | Measure::ExactlyX
            | Measure::TotalManaValueX
            | Measure::CountOf(_)
            | Measure::TargetsManaValue => None,
        }
    }

    /// The number it asks for.
    pub(crate) const fn n(self) -> u8 {
        match self {
            Total::CardTypes(n) | Total::ManaValue(n) | Total::ManaSymbols(n, _) => n,
        }
    }
}

/// How many mana symbols of `colors` the mana cost of the card in `slot` has.
fn symbols<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot, colors: Colors) -> u64 {
    u64::from(devotion_symbols(s.copiable(slot).mana_cost(t), colors))
}

/// What some cards have toward a [`Total`]: their card types, their mana value in all, and
/// their mana symbols of the colors it names.
#[derive(Clone, Copy)]
struct Tally {
    types: Types,
    mana_value: u64,
    symbols: u64,
}

impl Tally {
    const NONE: Tally = Tally {
        types: Types::NONE,
        mana_value: 0,
        symbols: 0,
    };

    fn with<L: Layout>(self, s: &State<L>, t: &GameTable, slot: L::Slot, total: Total) -> Tally {
        match total {
            Total::CardTypes(_) => Tally {
                types: self.types.union(s.types(t, slot)),
                ..self
            },
            Total::ManaValue(_) => Tally {
                mana_value: self.mana_value.saturating_add(s.mana_value(t, slot)),
                ..self
            },
            Total::ManaSymbols(_, colors) => Tally {
                symbols: self.symbols.saturating_add(symbols(s, t, slot, colors)),
                ..self
            },
        }
    }

    fn of<L: Layout>(s: &State<L>, t: &GameTable, cards: Bitboard<L::Slot>, total: Total) -> Tally {
        s.unstacked(cards)
            .fold(Tally::NONE, |tally, slot| tally.with(s, t, slot, total))
    }

    /// How much of the total it has.
    fn count(self, total: Total) -> u64 {
        match total {
            Total::CardTypes(_) => u64::from(self.types.0.count_ones()),
            Total::ManaValue(_) => self.mana_value,
            Total::ManaSymbols(..) => self.symbols,
        }
    }

    fn reaches(self, total: Total) -> bool {
        self.count(total) >= u64::from(total.n())
    }

    /// Whether the card in `slot` adds to it: a type it lacks, or some mana value.
    fn grows<L: Layout>(self, s: &State<L>, t: &GameTable, slot: L::Slot, total: Total) -> bool {
        match total {
            Total::CardTypes(_) => !s.types(t, slot).minus(self.types).is_empty(),
            Total::ManaValue(_) => s.mana_value(t, slot) > 0,
            Total::ManaSymbols(_, colors) => symbols(s, t, slot, colors) > 0,
        }
    }
}

/// Whether `cards`, the objects that may pay the part, reach the `total` it asks for
/// ([CR 601.2h](https://yawgatog.com/resources/magic-rules/#R6012h)): "The player pays the
/// total cost."
#[cold]
#[inline(never)]
pub(crate) fn payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    cards: Bitboard<L::Slot>,
    total: Total,
) -> bool {
    Tally::of(s, t, cards, total).reaches(total)
}

/// How much of the `total` the part asks for `picked` still lacks.
#[cold]
#[inline(never)]
fn left<L: Layout>(s: &State<L>, t: &GameTable, picked: Bitboard<L::Slot>, total: Total) -> u8 {
    let have = Tally::of(s, t, picked, total).count(total);
    u8::try_from(u64::from(total.n()).saturating_sub(have)).expect("at most the total")
}

/// What a pick toward a [`Total`] offers beyond what paying the total needs.
#[derive(Clone, Copy, Default)]
pub(crate) struct Offers {
    /// [`Opt::Done`] before the total is reached: an optional payment with nothing picked.
    pub(crate) decline: bool,
    /// A card that adds nothing toward the total yet.
    pub(crate) any_card: bool,
}

/// The answers of one pick toward `total`, given the cards `picked` so far: [`Opt::Done`], then
/// the cards of `above` that may be picked next.
///
/// Cards are picked from the bottom of the graveyard up, each above the last one picked, as
/// for the other costs that take graveyard cards (`parts::choices`), so that each set of cards
/// is one sequence of answers (§7.2). Until the picked cards reach the total, a card of `able`
/// is offered only when it adds to what they have and the cards above it can still bring them
/// to the total. Every card of a smallest set adds something the set's other cards lack
/// (without it the set would still reach the total), so every smallest set can still be
/// picked in this order. Once the total is reached, [`Opt::Done`] ends the payment, first, so
/// that a rollout, which takes the first answer, exiles no more than it must; any card above
/// may still be added, since the cost takes "any number". [`Offers::decline`] offers [`Opt::Done`] before
/// the total is reached too: the end of an optional payment with nothing picked. With
/// [`Offers::any_card`], a card that adds nothing yet is offered too, where the cards above can still
/// complete the total: the player may want that card among them for what follows.
/// Interchangeable cards are one answer.
pub(crate) fn options<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    total: Total,
    above: &[L::Slot],
    able: Bitboard<L::Slot>,
    picked: Bitboard<L::Slot>,
    offers: Offers,
) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
    let have = Tally::of(s, t, picked, total);
    let met = have.reaches(total);
    let mut out: L::Queue<Opt<L>, OPTIONS> = Default::default();
    if met || offers.decline {
        out.push(Opt::Done)?;
    }
    let offered = collapse_in_order(
        s,
        above.iter().enumerate().filter_map(|(i, &slot)| {
            if !able.contains(slot) {
                return None;
            }
            let completes = || {
                let rest = above[i..].iter().filter(|&&card| able.contains(card));
                rest.fold(have, |all, &card| all.with(s, t, card, total))
                    .reaches(total)
            };
            (met || ((offers.any_card || have.grows(s, t, slot, total)) && completes()))
                .then_some(slot)
        }),
    );
    Candidates::<L>::extend_options(&mut out, offered, |out, slot| out.push(Opt::Object(slot)))?;
    Ok(out)
}

/// The answers of [`CastStep::Objects`] for the part being paid ([`options`]).
#[cold]
#[inline(never)]
pub(super) fn answers<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
    let entry = top(s);
    let (action, chosen) = part_being_paid(s, t, entry, c);
    let total = Total::of(chosen.measure).expect("a part measured by a total");
    let paying = step(c);
    let words = s.entry_words(entry);
    let able =
        candidates_through(s, t, c.player, itself(entry), action, chosen, words) & !paying.chosen;
    let graveyard = s.graveyard(c.player);
    let above = graveyard
        .get(graveyard_start(graveyard, &paying)..)
        .unwrap_or_default();
    let options = options(s, t, total, above, able, paying.chosen, Offers::default())?;
    leaving_the_rest(s, t, c, total, options)
}

/// Those of `offered`, the answers of one pick toward `total`, after which the cards left still pay
/// the spell's parts that follow this one, where one of the parts collects evidence and another
/// takes cards of the graveyard too ([`Share`]).
#[allow(clippy::disallowed_methods, reason = "the face being cast")]
fn leaving_the_rest<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    total: Total,
    offered: L::Queue<Opt<L>, OPTIONS>,
) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
    let entry = top(s);
    let StackItem::Spell {
        card, face, costs, ..
    } = entry.item
    else {
        return Ok(offered);
    };
    let paying = step(c);
    let (spell, x) = (itself(entry), entry.x.to_u8_saturating());
    let after = super::moving::ordered_parts(s, t, itself(entry), t.def(card).face(face), costs)
        .skip(usize::from(paying.part) + 1);
    let share = Share::of(s, t, c.player, spell, after, x);
    if share.is_empty() || !matches!(total, Total::ManaValue(_)) {
        return Ok(offered);
    }
    let cards = graveyard::cards(s, c.player, spell) & !paying.chosen;
    let mut kept: L::Queue<Opt<L>, OPTIONS> = Default::default();
    for &option in offered.iter() {
        let fits = if let Opt::Object(slot) = option {
            let mut picked = paying;
            remember_cost_pick(s.graveyard(c.player), &mut picked, slot);
            let from = graveyard_start(s.graveyard(c.player), &picked);
            let above = s.graveyard(c.player)[from..].iter().copied().collect();
            let mut rest = cards;
            rest.remove(slot);
            let left = left(s, t, picked.chosen, total);
            share.fits_beside(s, t, rest, left, above)
        } else {
            share.fits(s, t, cards)
        };
        if fits {
            kept.push(option)?;
        }
    }
    Ok(kept)
}

/// Applies an answer to the part: a card is added to those chosen, and [`Opt::Done`], or a
/// pick after which nothing is left to choose, pays the part with all of them at once and
/// turns to the next part ([CR 601.2h](https://yawgatog.com/resources/magic-rules/#R6012h)):
/// "The player pays the total cost."
#[cold]
#[inline(never)]
pub(super) fn perform<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut c: Casting<L>,
    option: Option<Opt<L>>,
) -> Result<(), Full> {
    let (action, chosen) = part_being_paid(s, t, top(s), &c);
    let total = Total::of(chosen.measure).expect("a part measured by a total");
    let mut paying = step(&c);
    if let Some(Opt::Object(slot)) = option {
        remember_cost_pick(s.graveyard(c.player), &mut paying, slot);
        paying.left = left(s, t, paying.chosen, total);
        c.step = CastStep::Objects(paying);
        let more = answers(s, t, &c)?;
        if more.as_slice() != [Opt::Done] {
            s.ask(crate::state::Pending::Casting(c));
            return Ok(());
        }
    }
    let keeps = super::keeps_paid(t, top(s), action, None);
    pay_with_all(s, t, sink, action, chosen, c.player, paying.chosen)?;
    // Each card is recorded as the new object it is in exile (see CR 608.2k).
    if keeps {
        super::record_paid(s, t, sink, action, paying.chosen)?;
    }
    super::object_picks::link_paid(s, t, sink, action, paying.chosen)?;
    pay(s, t, sink, c, paying.part + 1)
}
