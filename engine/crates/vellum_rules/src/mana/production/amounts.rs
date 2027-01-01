//! How much mana the terms of a mana ability's product make, and which kinds, as it resolves at
//! priority.
//!
//! Implements: none. Reads the products that the parent module resolves.

use vellum_card::{Kinds, Prompt, Purpose, Term};
use vellum_kernel::{Number as _, UnsignedNumber as _};

use crate::bitboard::Bitboard;
use crate::card::Amount;
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::mana::{changes, chosen_color, colors_of_source, devotion, noted_types};
use crate::replacement::answer;
use crate::replacement::event::Sink;
use crate::state::{ObjectRef, State};
use crate::table::{GameTable, counted_term};

/// The terms of `terms` that the ability of the permanent in `slot` adds mana for, once `player` has
/// said whether they want the first, where that is one they may leave out ([`Kinds::Optional`]):
/// "Add {U} or {C}{U}." It is asked as the ability resolves (see CR 608.2d), after its cost is paid.
pub(super) fn without_declined<L: Layout>(
    s: &State<L>,
    sink: &mut Sink<L>,
    (player, slot): (Seat, L::Slot),
    terms: &'static [Term],
) -> Result<&'static [Term], Full> {
    let [
        Term {
            kinds: Kinds::Optional(_),
            ..
        },
        rest @ ..,
    ] = terms
    else {
        return Ok(terms);
    };
    let mut options: L::Queue<Opt<L>, OPTIONS> = Default::default();
    options.push(Opt::Yes)?;
    options.push(Opt::No)?;
    let d = Decision::options(
        player,
        DecisionKind::YesNo,
        options,
        Prompt::new(Purpose::May),
    )
    .about(Bitboard::single(slot));
    let choice = answer(s, sink, &d)?;
    Ok(if d.candidates.option(choice) == Some(Opt::No) {
        rest
    } else {
        terms
    })
}

/// How much mana `term` makes, for a mana ability of `source` that `player` activated
/// with `x` as its X, or whose cost removed `removed` counters where its controller said how many.
#[inline]
pub(super) fn term_amount<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    (source, player): (ObjectRef<L>, Seat),
    term: &Term,
    (x, removed): (u8, Option<u64>),
    words: vellum_card::Words,
) -> Result<L::Mana, Full> {
    let amount = term.amount;
    if let Kinds::LastNotedOf(color) = term.kinds {
        // The permanent alone has the note, as its card is another object elsewhere (see CR 400.7).
        let noted = if s.is_current(source) {
            s.noted_mana_of(source.slot, color)
        } else {
            0
        };
        L::Mana::try_from_u64(noted).ok_or(Full::here())
    } else if let Amount::Fixed(n) = amount {
        Ok(L::Mana::from(n))
    } else if let Some(n) = removed {
        L::Mana::try_from_u64(counted_term(amount, n)).ok_or(Full::here())
    } else if let Amount::X = amount {
        Ok(L::Mana::from(x))
    } else {
        crate::interpret::mana_product_amount(s, t, source, player, amount, words)
    }
}

/// The kinds of mana that `terms` make without a choice.
pub(super) fn certain_kinds(terms: &[vellum_card::Term]) -> u8 {
    let mut kinds = 0;
    for term in terms {
        if let Kinds::Fixed(bits) = term.kinds
            && bits.is_power_of_two()
        {
            kinds |= bits;
        }
    }
    kinds
}

pub(super) fn product_amount<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    source: ObjectRef<L>,
    player: Seat,
    (terms, numbers): (&[vellum_card::Term], (u8, Option<u64>)),
    words: vellum_card::Words,
    linked_colors: u8,
) -> Result<(u64, u8), Full> {
    let mut total = 0u64;
    let mut types = 0;
    for term in terms {
        if term.kinds == Kinds::DevotionColor {
            let most = devotion::most(s, t, source, player)?;
            total = total.saturating_add(most);
            if most > 0 {
                types |= vellum_card::Colors::ALL.0;
            }
            continue;
        }
        let kinds = match term.kinds {
            Kinds::Fixed(bits) => bits,
            Kinds::DifferentColors => vellum_card::Colors::ALL.0,
            Kinds::CouldProduce(filter) => changes::could_produce(s, t, player, filter, &words),
            Kinds::ColorsCouldProduce(filter) => {
                changes::colors_could_produce(s, t, player, filter, &words)
            }
            Kinds::ColorsOfExiledWithThis => linked_colors,
            Kinds::ColorsOfThis => colors_of_source(s, t, source),
            Kinds::DeckColors => s.deck_colors_of(t, source).0,
            // An outlet's, which finds them before it takes the permanent (`mana::outlet`).
            Kinds::PaidCouldProduce => 0,
            Kinds::IfExiledWithThis(color) => linked_colors & (1 << color.index()),
            Kinds::IfControlsColor(color) => {
                changes::colors_you_control(s, t, player, &words) & (1 << color.index())
            }
            Kinds::CommanderIdentity => s.commander_identity(t, player),
            Kinds::ColorsNotedInDraft(card) => t.draft_notes(player, card).colors.0,
            Kinds::ColorsOfMatchingInGraveyard(filter) => {
                s.graveyard_colors(t, player, *filter, &words)
            }
            Kinds::ColorsAmong(filter) => changes::colors_among(s, t, player, filter, &words),
            Kinds::Chosen => s
                .is_current(source)
                .then(|| chosen_color(s, source.slot))
                .flatten()
                .map_or(0, |c| 1 << c.index()),
            Kinds::LastNoted => noted_types(s, source),
            Kinds::LastNotedOf(color) | Kinds::Optional(color) => 1 << color.index(),
            Kinds::DevotionColor => unreachable!("counted above"),
        };
        if kinds != 0 {
            let amount = term_amount(s, t, (source, player), term, numbers, words)?.to_u64();
            if amount > 0 {
                total = total.saturating_add(amount);
                types |= kinds;
            }
        }
    }
    Ok((total, types))
}

/// The colors of the cards exiled with `source`, if any of `terms` makes one of them.
pub(super) fn linked_colors<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    source: ObjectRef<L>,
    terms: &[Term],
) -> u8 {
    let read = terms.iter().any(|term| {
        matches!(
            term.kinds,
            Kinds::ColorsOfExiledWithThis | Kinds::IfExiledWithThis(_)
        )
    });
    if read {
        crate::objects::linked::exiled_colors(s, t, source)
    } else {
        0
    }
}
