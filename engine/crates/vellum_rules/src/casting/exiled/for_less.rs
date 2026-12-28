//! What a spell costs less for the permission it is cast under from exile: "Spells you cast this way
//! cost {2} less to cast." ([`vellum_card::Governed::PlayExiledWithThisForLess`]).
//!
//! Implements: none. The reduction is one of those `continuous::spell_cost` adds up (see CR 601.2f).

use vellum_card::{CounterKind, Face, FaceIx};
use vellum_kernel::reference::Spell;

use super::{begin_with_counters, permission};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{Continuous, CostChange, Duration, RuleKind, State, Zone};
use crate::table::GameTable;

/// The generic mana that the permission under which `player` casts the card in `slot` as `face`
/// takes off its cost ([`vellum_card::ExiledCasts::less`]): that of the spell once it is on the stack, which
/// remembers it, and of the card while it is in exile. A permission of a resolved effect on the card
/// itself is used before a standing one, and then the spell is not cast this way.
#[allow(
    clippy::disallowed_methods,
    reason = "finds which of the card's faces is the one being cast"
)]
pub(crate) fn discount<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
) -> u8 {
    if s.object(slot).zone() == Zone::Stack {
        return s.cost_decrease(s.object_ref(slot));
    }
    let less = less_of_cast(s, t, player, slot, true);
    if less == 0 {
        return 0;
    }
    let turned = |ix| s.copiable(slot).turned(t, ix).face(t);
    let ix = (s.card_def(t, slot))
        .and_then(|def| def.face_ixs().find(|&ix| std::ptr::eq(turned(ix), face)))
        .unwrap_or(FaceIx::FRONT);
    if super::super::start::permission(s, t, player, slot, ix).is_some() {
        return 0;
    }
    less
}

/// The generic mana that the permission under which `player` casts the card in `slot` takes off its
/// cost, read while the card is still in exile. Only a resolved ability gives such a permission, so
/// one test while none lets `player` play exiled cards. 0 for a cast under no `standing` permission.
#[inline]
pub(in crate::casting) fn less_of_cast<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    standing: bool,
) -> u8 {
    if !standing {
        return 0;
    }
    let permitting = t.rules_of(RuleKind::CastExiledWithThis);
    if s.started_rules_for(player).common(permitting).is_empty() {
        return 0;
    }
    permission(s, t, player, slot).map_or(0, |terms| terms.less)
}

/// Starts on `spell`, just cast from exile or from the top of a library, what the permission it was
/// cast under says of it: the `counters` its permanent enters with ([`begin_with_counters`]), and
/// the generic mana it costs `less` ([CR 601.2f]): "The total cost is the mana cost or alternative
/// cost ..., plus all additional costs and cost increases, and minus all cost reductions."
///
/// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
#[inline]
pub(in crate::casting) fn begin_on_spell<L: Layout>(
    s: &mut State<L>,
    spell: Spell<L>,
    card: L::Card,
    counters: Option<(CounterKind, u8)>,
    less: u8,
) -> Result<(), Full> {
    if less > 0 {
        let cost = Continuous::Cost(spell, CostChange::Decrease(less));
        s.start_effect(card, cost, Duration::Indefinite)?;
    }
    counters.map_or(Ok(()), |counters| {
        begin_with_counters(s, spell, card, counters)
    })
}
