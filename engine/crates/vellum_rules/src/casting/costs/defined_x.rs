//! An X that the text of a spell defines ([`vellum_card::Governed::SpellXIs`]): "X is the number of
//! artifact and/or creature cards in an opponent's graveyard as you cast this spell."
//!
//! Implements: none. Announces a value of the rules that `casting` declares (see CR 601.2b).
//!
//! The caster doesn't choose such an X (see CR 107.3c), but chooses the opponent that the amount names
//! ([`Players::ChosenForCost`](vellum_card::Players::ChosenForCost)), who is no target. Each different
//! number is one value of X to announce, so a caster with one number to announce is asked nothing.

use vellum_kernel::Number as _;
use vellum_kernel::chosen::ChosenValue;

use crate::card::Face;
use crate::casting::counters_for_mana;
use crate::casting::steps::top;
use crate::continuous::rule_change::{self, CastProbe};
use crate::decision::{OPTIONS, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::amount_for_chosen;
use crate::layout::{Layout, Queue as _};
use crate::state::State;
use crate::table::{Capability, GameTable};

/// The values that the X of the spell in `slot`, cast as `face`, may have, each once from the
/// smallest, or `None` where the text of the spell doesn't define it.
#[inline]
pub(in crate::casting) fn values<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
) -> Result<Option<Vec<u64>>, Full> {
    match face.defined_x() {
        Some(amount) => counted(s, t, player, slot, *amount).map(Some),
        None => Ok(None),
    }
}

#[cold]
#[inline(never)]
fn counted<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    amount: vellum_card::Amount,
) -> Result<Vec<u64>, Full> {
    let mut values = Vec::new();
    for opponent in s.opponents_of(player).in_seat_order() {
        let chosen = Some(ChosenValue::Player(opponent));
        values.push(amount_for_chosen(s, t, slot, player, amount, chosen)?.into());
    }
    vellum_kernel::sorting::sort(&mut values);
    values.dedup();
    Ok(values)
}

/// `least`, or the smallest value that the text of the spell gives its X, past those that an effect
/// stops (see CR 601.3): whether the spell can be cast is asked with this X.
#[inline]
pub(in crate::casting) fn least<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    least: u8,
) -> u8 {
    let Ok(Some(values)) = values(s, t, player, slot, face) else {
        return least;
    };
    let probe = CastProbe::new();
    let allowed = |&&x: &&u64| {
        !t.can(Capability::DynamicCastLimit)
            || !rule_change::prohibits_cast_at_x(s, t, player, (slot, face), x, &probe)
    };
    let found = values.iter().find(allowed).or(values.first());
    found.map_or(least, |&x| u8::try_from(x).unwrap_or(u8::MAX))
}

/// `face` as the spell of the card in `slot` with its {X} replaced by the smallest value that its text
/// gives X, or `None` where the text doesn't define X: what is asked of the mana value of a spell that
/// is not cast yet (see CR 202.3e).
#[inline]
pub(in crate::casting) fn settled<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
) -> Option<Face> {
    face.defined_x()?;
    Some(with_value(face, least(s, t, player, slot, face, 0)))
}

/// `face` with its {X} replaced by `x`.
pub(in crate::casting) fn with_value(face: &Face, x: u8) -> Face {
    let mut face = *face;
    let more = x.saturating_mul(face.cost.x);
    face.cost = face.cost.with_x(0).map_generic(|n| n.saturating_add(more));
    face
}

/// Those of `values` that `legal` accepts, as the options for X.
#[cold]
#[inline(never)]
pub(in crate::casting) fn options<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    face: &Face,
    values: Vec<u64>,
    legal: &dyn Fn(u64) -> Result<bool, Full>,
) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
    #[cfg(debug_assertions)]
    if let Some(ability) = face.abilities.iter().find(|ability| {
        (ability.rule()).is_some_and(|rule| matches!(rule.what, vellum_card::Governed::SpellXIs(_)))
    }) {
        crate::coverage::hit(ability);
    }
    let probe = CastProbe::new();
    let mut out: L::Queue<Opt<L>, OPTIONS> = Default::default();
    // The offer the spell is cast under may limit it, as to a mana value less than cascade's
    // (see CR 702.85a), and may take counters for its mana value, which X is part of (see
    // CR 202.3e).
    let entry = top(s);
    let spell = entry.spell();
    for x in values {
        if let Some(spell) = spell
            && (!s.offer_allows_x(spell, x)
                || !counters_for_mana::fits_at(s, t, player, face, entry.costs(), spell, x))
        {
            continue;
        }
        let prohibited = t.can(Capability::DynamicCastLimit)
            && entry.object().is_some_and(|object| {
                rule_change::prohibits_cast_at_x(s, t, player, (object.slot, face), x, &probe)
            });
        if !prohibited && legal(x)? {
            out.push(Opt::Number(
                L::Count::try_from_u64(x).ok_or_else(Full::here)?,
            ))?;
        }
    }
    Ok(out)
}
