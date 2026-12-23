//! How a permanent enters, tapped or with counters: those other permanents' replacement effects add
//! ("Each other non-Human creature you control enters with an additional +1/+1 counter on
//! it"), then the replacement effects of counters being put, which change how many.
//!
//! Implements: none. The parent module owns the replacements of entering (see CR 614.12).

use vellum_card::{Amount, Objects};
use vellum_kernel::query::Copiable;

use crate::bitboard::Bitboard;
use crate::card::{Ability, AbilityKind, Replaced, Replacement, Rewrite};
use crate::continuous::layers;
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Number, Queue as _};
use crate::replacement::event::{Entry, ReplacementKind, Sink};
use crate::state::{Continuous, CounterKind, Duration, State};
use crate::table::GameTable;

/// `entry` with the tapped status and counters that permanents on the battlefield give
/// to the object in `slot` as it enters (see [CR 614.12]): "To determine which replacement
/// effects apply and how they apply, check the characteristics of the permanent as it would
/// exist on the battlefield". So a creature an effect would make a Goblin there gets a counter
/// for Goblins. Each filter is read for its permanent's controller, with the value that
/// permanent chose as it entered ([`State::chosen_x`]): Metallic Mimic's "of the chosen type".
/// The permanent entering is not yet on the battlefield, so its own such ability adds nothing
/// ("each other"). Counters of the kind it already enters with are added to those; another
/// kind is [`Entry::additional`].
///
/// [CR 614.12]: https://yawgatog.com/resources/magic-rules/#R61412
fn others_entering<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    mut entry: Entry<L>,
    copied: Option<Copiable<L>>,
    controller: Seat,
) -> Result<Entry<L>, Full> {
    let enters = |_, a: &Ability, r: &Replacement| match *r {
        Replacement {
            replaces:
                Replaced::Enters {
                    objects,
                    not_cast: false,
                },
            rewrite:
                Rewrite::EntersWithCounters(kind, amount @ (Amount::Fixed(_) | Amount::Tally(..))),
        } if a.kind() == AbilityKind::Replacement => Some((objects, Some((kind, amount)))),
        Replacement {
            replaces:
                Replaced::Enters {
                    objects,
                    not_cast: false,
                },
            rewrite: Rewrite::EntersTapped,
        } if a.kind() == AbilityKind::Replacement => Some((objects, None)),
        _ => None,
    };
    let as_it_enters = Entry {
        controller: Some(controller),
        ..entry
    };
    for (p, _, a, (objects, counters)) in
        super::super::replacements(s, t, ReplacementKind::Counters, enters)
    {
        if p == slot {
            continue;
        }
        let (you, words) = (s.controller(p), s.words_of(p));
        let x = s.chosen_x(t, p, objects);
        let passes = layers::entered(s, t, slot, as_it_enters, copied, |as_it_would_exist| {
            objects.matches_x(as_it_would_exist, t, slot, you, &words, x)
        })?;
        if !passes {
            continue;
        }
        crate::coverage::hit(a);
        if let Some((kind, amount)) = counters {
            let n = if let Amount::Fixed(n) = *amount {
                L::Count::from(n)
            } else {
                // Read for the permanent with the ability: "for each land that entered the
                // battlefield under your control this turn".
                count::<L>(crate::interpret::amount_for(s, t, p, you, *amount)?)?
            };
            if !n.is_zero() {
                add(&mut entry, kind, n)?;
            }
        } else {
            // See CR 614.1d: "Continuous effects that read ‘[This permanent] enters . . .’
            // or ‘[Objects] enter [the battlefield] . . .’ are replacement effects."
            entry.tapped = true;
        }
    }
    Ok(entry)
}

/// `n` as a number of counters, or [`Full`] past what the layout holds.
pub(super) fn count<L: Layout>(n: u32) -> Result<L::Count, Full> {
    L::Count::try_from_i64(n.into()).ok_or_else(Full::here)
}

/// Adds `n` counters of `kind` to what `entry` enters with: to [`Entry::counters`] if they are
/// of its kind or it has none, else to [`Entry::additional`]. [`Full`] for a third kind, which
/// no card of the game gives yet.
pub(super) fn add<L: Layout>(
    entry: &mut Entry<L>,
    kind: CounterKind,
    n: L::Count,
) -> Result<(), Full> {
    for place in [&mut entry.counters, &mut entry.additional] {
        match place {
            Some((k, have)) if *k == kind => {
                *have = have.checked_add(n).ok_or_else(Full::here)?;
                return Ok(());
            }
            None => {
                *place = Some((kind, n));
                return Ok(());
            }
            Some(_) => {}
        }
    }
    Err(Full::here())
}

/// The counters `entry` enters with, as the replacement effects of counters leave them
/// ([`super::super::entering_counters`]). Each is put by an effect: one a replacement effect of the
/// permanent gives it, a planeswalker's printed loyalty, and a Saga's first lore counter. The
/// last two come from intrinsic abilities that create replacement effects (see [CR 306.5b]): "A
/// planeswalker has the intrinsic ability 'This permanent enters with a number of loyalty
/// counters on it equal to its printed loyalty number.' This ability creates a replacement
/// effect (see rule 614.1c)." And (see [CR 715.3a]): "Each Saga without read ahead has the
/// intrinsic ability 'This Saga enters with a lore counter on it.' This ability creates a
/// replacement effect (see rule 614.1c)." The rulings of a replacement limited to effects
/// double a planeswalker's loyalty, and `XMage` and Forge double a Saga's first lore counter the
/// same way.
///
/// [CR 306.5b]: https://yawgatog.com/resources/magic-rules/#R3065b
/// [CR 715.3a]: https://yawgatog.com/resources/magic-rules/#R7153a
#[cold]
#[inline(never)]
pub(super) fn counters_entering<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    mut entry: Entry<L>,
    copied: Option<Copiable<L>>,
    controller: Seat,
) -> Result<Entry<L>, Full> {
    entry = others_entering(s, t, slot, entry, copied, controller)?;
    let entering = super::super::Entering {
        entry,
        copied,
        controller,
    };
    if let Some((kind, amount)) = entry.counters {
        let proposal = super::super::Counters {
            on: slot,
            kind,
            amount,
            by_effect: true,
        };
        let n = super::super::entering_counters(s, t, sink, proposal, entering)?;
        entry.counters = Some((kind, n));
    }
    if entry.saga_lore > L::Count::default() {
        let proposal = super::super::Counters {
            on: slot,
            kind: CounterKind::Lore,
            amount: entry.saga_lore,
            by_effect: true,
        };
        entry.saga_lore = super::super::entering_counters(s, t, sink, proposal, entering)?;
    }
    if let Some((kind, amount)) = entry.additional {
        let proposal = super::super::Counters {
            on: slot,
            kind,
            amount,
            by_effect: true,
        };
        let n = super::super::entering_counters(s, t, sink, proposal, entering)?;
        entry.additional = Some((kind, n));
    }
    Ok(entry)
}

/// [`Effect::EntersWithAdditional`](vellum_card::Effect::EntersWithAdditional): "that creature
/// enters with an additional [kind] counter on it", about a spell still on the stack. The
/// number is fixed now (see CR 608.2h), and the effect ends as the spell leaves the stack
/// ([`State::entry_counters`]). A spell that has left the stack, or a number of zero, gives
/// nothing.
#[cold]
#[inline(never)]
pub(crate) fn enters_with_additional<L: Layout>(
    run: &mut Run<'_, '_, L>,
    spells: Objects,
    kind: CounterKind,
    count: Amount,
) -> Result<Outcome<L>, Full> {
    let spells = run.scene().objects(spells);
    let n = run.scene().amount(count)?;
    if n <= L::Count::ZERO {
        return Ok(Outcome::NOTHING);
    }
    let mut affected = Bitboard::EMPTY;
    for &slot in run.in_game_order(spells)?.iter() {
        let Some(spell) = run.state().spell(run.state().object_ref(slot)) else {
            continue;
        };
        let (game, resolution) = run.resolving();
        let effect = Continuous::EntersWith(spell, kind, n);
        crate::continuous::start(game, resolution, effect, Duration::Indefinite)?;
        affected.insert(slot);
    }
    Ok(Outcome::acted_on(run.state(), affected))
}
