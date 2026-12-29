//! The static abilities that work while their card is in a graveyard, listed with those of the
//! permanents, as Wonder's "As long as this card is in your graveyard and you control an Island,
//! creatures you control have flying" is.
//!
//! See CR 113.6b: "An ability that states which zones it functions in functions only from those
//! zones." Only a game with a card that has one ([`Capability::GraveyardStatics`]) comes here. In
//! such a game a card takes a timestamp as it is put into a graveyard, and each move into or out
//! of one marks the layer results stale ([`Inputs::GRAVEYARD_STATICS`]).
//!
//! Implements: none. Lists the abilities for the parent module's layers.
//!
//! [`Capability::GraveyardStatics`]: crate::table::Capability::GraveyardStatics

use vellum_card::{Ability, LayerSpec};
use vellum_kernel::derive::Rederive;
use vellum_kernel::elsewhere;
use vellum_kernel::static_ability::Inputs;

use super::{Apply, Applying, Target, apply, granted};
use crate::bitboard::Bitboard;
use crate::card::AbilityIx;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{GrantRef, GrantSource, LayerChange, State, Zone, ZoneKey};
use crate::table::GameTable;

/// Lists the continuous effect of each such ability among the effects to apply, for each player
/// in whose graveyard its card is: a shared graveyard is each player's. Its "as long as" is read
/// as its layer applies ([`members`]). It has its card's timestamp, given as the card entered the
/// graveyard (see CR 613.7a and see CR 613.7d).
#[cold]
#[inline(never)]
pub(super) fn list<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    list: &mut Option<Applying<L>>,
) -> Result<(), Full> {
    // The order is nothing: each effect has its card's timestamp.
    let mut listed = Ok(());
    for you in s.players().in_seat_order() {
        let cards = s.zone(ZoneKey::Of(you, Zone::Graveyard));
        (_, listed) = cards.fold((&mut *list, listed), |(list, listed), slot| {
            let card = list_card(s, t, list, you, slot);
            (list, listed.and(card))
        });
    }
    listed
}

/// [`list`] for the card in `slot`, in the graveyard of `you`.
fn list_card<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    list: &mut Option<Applying<L>>,
    you: Seat,
    slot: L::Slot,
) -> Result<(), Full> {
    for (order, spec) in effects(s, t, slot) {
        let &[modification] = spec.modifications else {
            unreachable!("the card table refuses such an effect in several parts");
        };
        let (source, face) = s.definition(slot).record(t);
        let words = s.words_of(slot);
        let change = match LayerChange::resolve(modification, t, you, &words, &|_| None)? {
            vellum_kernel::effects::Resolved::Apply(LayerChange::Grant(index, words)) => {
                let grant = GrantRef::<L>::on_face(t, source, face, index).grant;
                LayerChange::Grant(grant, words)
            }
            vellum_kernel::effects::Resolved::Apply(change) => change,
            vellum_kernel::effects::Resolved::Skip => continue,
            vellum_kernel::effects::Resolved::ReadInLayers => {
                granted::unresolved_static_change(modification, face, AbilityIx::new(order), 0)
            }
        };
        list.get_or_insert_with(Default::default).push(Apply {
            layer: change.layer(),
            timestamp: s.object(slot).timestamp(),
            order,
            part: 0,
            target: Target::Graveyard { you, slot },
            source,
            change,
            from: None,
            grant_source: Some(GrantSource::Permanent(slot)),
            parts: 1,
        })?;
    }
    Ok(())
}

/// What the abilities of the cards in graveyards read that no layer writes, with the graveyards
/// themselves: a card that joins or leaves one may bring or take an effect.
#[cold]
#[inline(never)]
pub(super) fn inputs<L: Layout>(s: &State<L>, t: &GameTable) -> Inputs {
    let graveyards = Inputs::GRAVEYARDS.union(Inputs::GRAVEYARD_STATICS);
    s.in_zone(Zone::Graveyard).fold(graveyards, |inputs, slot| {
        effects(s, t, slot).fold(inputs, |inputs, (_, spec)| {
            inputs.union(Inputs::of_effect(spec))
        })
    })
}

/// The abilities of the card in `slot`, in a graveyard, that work there: each one's place on its
/// face and its continuous effect.
fn effects<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> impl Iterator<Item = (u8, &'static LayerSpec)> {
    (abilities(s, t, slot).iter().zip(0..))
        .filter_map(|(ability, order)| Some((order, elsewhere::in_graveyard(ability)?)))
}

#[allow(
    clippy::disallowed_methods,
    reason = "a card in a graveyard has the abilities of its face there, by their place on it"
)]
fn abilities<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> &'static [Ability] {
    s.definition(slot).face(t).abilities
}

/// The ability of the card in `slot` that `a`, an effect [`list`] made, is.
pub(super) fn ability_of<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    a: &Apply<L>,
    slot: L::Slot,
) -> &'static Ability {
    &abilities(s, t, slot)[usize::from(a.order)]
}

/// The permanents `a`, an effect of the card in `slot` in the graveyard of `you`, applies to now:
/// those its filter accepts while its "as long as" holds, read against the layer results so far.
pub(super) fn members<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    a: &Apply<L>,
    you: Seat,
    slot: L::Slot,
) -> Bitboard<L::Slot> {
    apply::members_for_player(s, t, you, None, s.words_of(slot), ability_of(s, t, a, slot))
}
