//! Power and toughness modifications from static abilities that reach other zones (see CR 613.4c).
//!
//! Implements: none. Applies reaching layer 7c modifications to objects off the battlefield.

use vellum_card::{Filter, Layer, Words, Zone};

use crate::copiable::Copiable;
use crate::effects::LayerChange;
use crate::ids::Seat;
use crate::layout::{Layout, Number as _, Queue as _};
use crate::query::zone_characteristics::SoFar;
use crate::state::State;
use crate::table::GameTable;

impl<L: Layout> State<L> {
    /// Applies every active reaching [`LayerChange::ModifyPt`] effect in [`State::elsewhere`]
    /// whose filter accepts the object in `at` with copiable `what` (see [CR 613.4c]:
    /// "Layer 7c: Effects and counters that modify power and/or toughness (but don't set power
    /// and/or toughness to a specific number or value) are applied."). When `prospective_controller`
    /// is `Some(controller)` for a card not yet on the stack (see CR 601.2a), `Filter::Whose`
    /// checks `controller` instead of the card's current owner.
    ///
    /// [CR 613.4c]: https://yawgatog.com/resources/magic-rules/#R6134c
    #[cold]
    #[inline(never)]
    #[allow(
        clippy::too_many_arguments,
        reason = "layer 7c reach query needs object, zone, prospective controller and recorder"
    )]
    pub(crate) fn apply_reach_pt(
        &self,
        t: &GameTable,
        at: (L::Slot, Zone),
        what: Copiable<L>,
        object_words: &Words,
        prospective_controller: Option<Seat>,
        power: &mut L::Pt,
        toughness: &mut L::Pt,
        record: &mut dyn FnMut(Layer, L::Pt, L::Pt),
    ) {
        let mut so_far = None;
        let prospective = prospective_controller.filter(|_| self.object(at.0).zone != Zone::Stack);
        for &reach in self.elsewhere.iter() {
            let Some((filter, LayerChange::ModifyPt(dp, dt))) = self.reach_change(t, reach) else {
                continue;
            };
            let current = *so_far.get_or_insert_with(|| {
                self.layer_elsewhere(t, at, what, *object_words, |_, _, _| {})
            });
            let you = self.reach_controller(reach);
            let words = self.words_of(reach.source);
            let matches = match prospective {
                Some(controller) => {
                    passes_prospective(&filter, self, t, at, controller, you, &words, &current)
                }
                None => crate::filter::passes_so_far(&filter, self, t, at, you, &words, &current),
            };
            if matches {
                *power = L::Pt::saturating_from_i64(power.to_i64() + i64::from(dp));
                *toughness = L::Pt::saturating_from_i64(toughness.to_i64() + i64::from(dt));
                record(Layer::PtModifying, *power, *toughness);
            }
        }
    }
}

/// [`crate::filter::passes_so_far`] for a card evaluated as a prospective spell controlled by
/// `controller` before it moves to the stack (see CR 601.2a).
#[allow(
    clippy::too_many_arguments,
    reason = "mirrors passes_so_far with prospective spell controller"
)]
#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "every filter other than Whose and combinators delegates to passes_so_far"
)]
fn passes_prospective<L: Layout>(
    filter: &Filter,
    s: &State<L>,
    t: &GameTable,
    at: (L::Slot, Zone),
    controller: Seat,
    you: Seat,
    words: &Words,
    so_far: &SoFar,
) -> bool {
    match *filter {
        Filter::Whose(players) => crate::filter::is_for(players, controller, you),
        Filter::Not(inner) => !passes_prospective(inner, s, t, at, controller, you, words, so_far),
        Filter::All(all) => all
            .iter()
            .all(|f| passes_prospective(f, s, t, at, controller, you, words, so_far)),
        Filter::AnyOf(any) => any
            .iter()
            .any(|f| passes_prospective(f, s, t, at, controller, you, words, so_far)),
        _ => crate::filter::passes_so_far(filter, s, t, at, you, words, so_far),
    }
}
