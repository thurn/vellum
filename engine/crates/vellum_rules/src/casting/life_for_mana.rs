//! Paying life equal to a spell's mana value rather than its mana cost, as a permission to cast
//! it from the top of a library, or from among the cards a permanent exiled, asks (`vellum_card`'s
//! [`Governed::CastFromLibraryTop`](vellum_card::Governed) and `CastExiledWithThis` with
//! `pay_life`), or one that a resolved effect gave
//! ([`CastTerms::pay_life_mana_value`](vellum_card::CastTerms::pay_life_mana_value)).
//!
//! Implements: none. Pays an alternative cost the rule change names (see CR 118.9).
//!
//! The spell is cast with [`Castings::FREE`], the alternative cost a rule change gives, and
//! keeps [`CostChange::LifeForMana`] while it is on the stack. The rest of its cost, additional
//! costs and cost increases, is paid as any spell's is. The life is paid as the first of the
//! parts that are not mana, as the life for Phyrexian mana is ([`super::phyrexian`]).

use crate::card::{Castings, CostPart, Face, FaceIx, KeyedGrant};
use crate::fixed::Full;
use crate::game::{Game, life};
use crate::ids::Seat;
use crate::layout::{Layout, UnsignedNumber as _};
use crate::replacement::event::Sink;
use crate::state::{Continuous, CostChange, Duration, StackEntry, StackItem, State, Zone};
use crate::table::{Capabilities, Capability, GameTable};
use vellum_kernel::reference::Spell;

use super::steps::top;

/// Whether the game has a permission that may replace a spell's mana cost with life equal to its
/// mana value from a library, exile, or graveyard.
#[inline]
pub(super) fn may_replace_mana(t: &GameTable) -> bool {
    t.can_either(Capability::LibraryTop, Capability::CastsExiled)
        || (t.can(Capability::CastsFromGraveyard) && t.can(Capability::AlternativeCostRule))
}

/// Whether the game has any rule change that lets a player pay life equal to a spell's mana value
/// instead of its mana cost.
#[inline]
pub(super) fn in_game(t: &GameTable) -> bool {
    const CAPS: Capabilities = Capabilities::any_of([
        Capability::LibraryTop,
        Capability::CastsExiled,
        Capability::LifeForManaValue,
    ]);
    t.can_any(CAPS)
        || (t.can(Capability::CastsFromGraveyard) && t.can(Capability::AlternativeCostRule))
}

/// Whether `costs` uses a granted alternative cost that pays life equal to the spell's mana value
/// ([`vellum_card::Governed::LifeForManaValueOnce`]).
#[inline]
pub(super) fn is_granted(t: &GameTable, costs: Castings) -> bool {
    t.can(Capability::LifeForManaValue)
        && costs
            .granted_keyed()
            .and_then(|number| t.keyed_grants().get(number))
            .is_some_and(KeyedGrant::pays_life_for_mana_value)
}

/// Whether the cast of `face` of the card in `slot` with `costs`, which is still where it is
/// cast from, is one for life.
#[inline]
pub(super) fn chosen<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: FaceIx,
    costs: Castings,
) -> bool {
    is_granted(t, costs)
        || (costs.is_free_alone()
            && may_replace_mana(t)
            && super::legal::costs_life(s, t, player, slot, face))
}

/// Notes on `spell`, just put on the stack, that it is cast for life.
#[cold]
#[inline(never)]
pub(super) fn begin<L: Layout>(s: &mut State<L>, spell: Spell<L>) -> Result<(), Full> {
    let card = top(s).card();
    let cost = Continuous::Cost(spell, CostChange::LifeForMana);
    s.start_effect(card, cost, Duration::Indefinite)
}

/// Whether `player` has the life that casting `face` of the card in `slot` with `costs` takes
/// for its mana value, beside the life its other costs take (see CR 119.4): "the player may do
/// so only if their life total is greater than or equal to the amount of the payment." It is
/// true of a cast that pays no life for its mana. Asked only for a free cast in a game with a rule
/// about the top of a library ([`Capability::LibraryTop`]) or the cards a permanent exiled
/// ([`Capability::CastsExiled`]).
#[cold]
#[inline(never)]
pub(super) fn payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    costs: Castings,
) -> bool {
    debug_assert!(costs.is_free() || is_granted(t, costs));
    let owed = if is_granted(t, costs) {
        true
    } else {
        match s.object(slot).zone() {
            Zone::Stack => s.has_cost_change(s.object_ref(slot), CostChange::LifeForMana),
            Zone::Library | Zone::Exile | Zone::Graveyard => {
                costs.is_free_alone() && super::legal::face_costs_life(s, t, player, slot, face)
            }
            Zone::Hand
            | Zone::Battlefield
            | Zone::Nowhere
            | Zone::Merged
            | Zone::Outside
            | Zone::Ante
            | Zone::Command => false,
        }
    };
    if !owed {
        return true;
    }
    payable_for_life(s, t, player, slot, face, costs)
}

/// Whether `player` has enough life to pay `face`'s mana value plus any life in `costs` (see
/// CR 119.4). Used both for lasting permissions and for an immediate `may_cast_on` offer with
/// [`vellum_card::CastTerms::pay_life_mana_value`].
#[cold]
#[inline(never)]
pub(super) fn payable_for_life<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    costs: Castings,
) -> bool {
    let settled = super::costs::defined_x::settled(s, t, player, slot, face);
    let value = settled.as_ref().unwrap_or(face).cost.mana_value();
    let others = face
        .cost_parts(costs, t.keyed_grants())
        .map(|part| if let CostPart::Life(n) = part { *n } else { 0 });
    let total = others.fold(value, u8::saturating_add);
    life::can_pay_to_cast(s, t, player, total)
}

/// The life that the spell `entry`, if it is cast for life, takes for its mana value.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the mana cost of the face being cast (see CR 709.3b)"
)]
pub(super) fn owed<L: Layout>(s: &State<L>, t: &GameTable, entry: &StackEntry<L>) -> Option<u8> {
    let StackItem::Spell {
        object, card, face, ..
    } = entry.item
    else {
        return None;
    };
    (in_game(t) && s.has_cost_change(object, CostChange::LifeForMana)).then(|| {
        let face = t.def(card).face(face);
        let value = face.cost.mana_value();
        // The X that its text defines is part of its mana value, whatever is paid for it.
        if face.defined_x().is_some() {
            let x = entry.x.to_u8_saturating();
            value.saturating_add(x.saturating_mul(face.cost.x))
        } else {
            value
        }
    })
}

/// Pays the life of the spell being cast, if it is cast for life, and says whether it is. The
/// cast is marked by [`Casting::phyrexian_life`](crate::state::Casting::phyrexian_life), which such a cast has
/// no other use for, so that a cast in any other game asks nothing more.
#[cold]
#[inline(never)]
pub(super) fn pay<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<bool, Full> {
    let entry = top(s);
    let player = entry.controller();
    let Some(amount) = owed(s, t, entry) else {
        return Ok(false);
    };
    if amount > 0 {
        life::pay(&mut Game::new(s, t, sink), player, L::Life::from(amount))?;
    }
    Ok(true)
}
