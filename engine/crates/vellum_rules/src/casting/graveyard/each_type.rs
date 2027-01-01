//! The permission to play a land and cast a spell of each permanent type from a graveyard in each
//! of your turns ([`Ability::PLAY_FROM_GRAVEYARD_EACH_TYPE`]).
//!
//! Each permanent with the ability remembers which types were played under it this turn
//! ([`Memo::CastFromGraveyard`]), so that a second one gives a second allowance. A spell with
//! several types still open is cast as the one its caster chooses, before anything else of it is
//! announced, and keeps that choice while it is on the stack ([`CostChange::GraveyardType`]). The
//! type is used as the spell becomes cast. A land card is played, never cast, and uses the
//! allowance for a land, whatever else it is.
//!
//! Implements: none. A permission to play a card is its parent module's (see CR 601.3).

#[cfg(doc)]
use vellum_card::Ability;
use vellum_card::Types;
use vellum_kernel::chosen::CARD_TYPES;

use super::{Under, permitter};
use crate::bitboard::Bitboard;
use crate::card::{ChosenKind, Face, Prompt, Purpose};
use crate::casting::land::face::land_face;
use crate::casting::steps::top;
use crate::continuous::rule_change;
use crate::decision::Decision;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::catalog;
use crate::layout::Layout;
use crate::state::{Casting, Continuous, CostChange, Duration, Memo, StackItem, State, Zone};
use crate::table::GameTable;

/// The permanent types of a spell (see [CR 110.4]): "There are six permanent types: artifact,
/// battle, creature, enchantment, land, and planeswalker." A land card is never cast (see
/// CR 305.9).
///
/// [CR 110.4]: https://yawgatog.com/resources/magic-rules/#R1104
const OF_SPELLS: Types = Types::ARTIFACT
    .union(Types::BATTLE)
    .union(Types::CREATURE)
    .union(Types::ENCHANTMENT)
    .union(Types::PLANESWALKER);

/// Whether the card type numbered `card_type` ([`CARD_TYPES`]) is one of `types`.
fn is_one_of(card_type: u8, types: Types) -> bool {
    types.intersects(CARD_TYPES[usize::from(card_type)].0)
}

/// The number of the land type, which a use of the allowance for a land is remembered by.
pub(super) fn land_number() -> Option<u8> {
    numbers(Types::LAND).next()
}

/// The numbers of the card types of [`CARD_TYPES`] that are among `types`.
fn numbers(types: Types) -> impl Iterator<Item = u8> {
    (0u8..)
        .take(CARD_TYPES.len())
        .filter(move |&n| is_one_of(n, types))
}

/// The permanents that give `player` the permission now: those they control with the ability, in
/// battlefield order, and none outside their own turn.
fn permitters<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> impl Iterator<Item = L::Slot> {
    let yours = s.turn().active() == player;
    s.battlefield().iter().copied().filter(move |&slot| {
        yours
            && s.controller(slot) == player
            && (s.abilities(t, slot)).any(|(_, a)| a.grants_each_type_from_graveyard())
    })
}

/// The types among `types` that some permanent of `player`'s still lets them play a card of from
/// their graveyard this turn.
fn open_among<L: Layout>(s: &State<L>, t: &GameTable, player: Seat, types: Types) -> Types {
    permitters(s, t, player).fold(Types::NONE, |open, slot| {
        numbers(types)
            .filter(|&n| !s.graveyard_type_used(slot, n))
            .fold(open, |open, n| open.union(CARD_TYPES[usize::from(n)].0))
    })
}

/// The types that `player` may cast `face` from their graveyard as now. Its types are read of the
/// face being cast, so a card cast face down is a creature.
pub(super) fn open_types<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    face: &Face,
) -> Types {
    let types = numbers(face.types)
        .filter(|&n| is_one_of(n, OF_SPELLS))
        .fold(Types::NONE, |all, n| {
            all.union(CARD_TYPES[usize::from(n)].0)
        });
    if types.is_empty() || face.types.intersects(Types::LAND) {
        return Types::NONE;
    }
    open_among(s, t, player, types)
}

/// The number of the first type that `player` may cast `face` from their graveyard as now.
pub(super) fn first_open<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    face: &Face,
) -> Option<u8> {
    numbers(open_types(s, t, player, face)).next()
}

/// Whether `player` may still play a card of some permanent type from their graveyard this turn.
pub(super) fn any_open<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    !open_among(s, t, player, OF_SPELLS.union(Types::LAND)).is_empty()
}

/// Uses the permission for the type numbered `card_type` of the first permanent whose permission
/// for it is unused. Losing the permanent once the spell is begun changes nothing of the spell.
pub(super) fn use_type<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    card_type: u8,
) -> Result<(), Full> {
    let permitter = permitters(s, t, player).find(|&slot| !s.graveyard_type_used(slot, card_type));
    let Some(permitter) = permitter else {
        return Ok(());
    };
    #[cfg(debug_assertions)]
    if let Some((_, ability)) =
        (s.abilities(t, permitter)).find(|(_, a)| a.grants_each_type_from_graveyard())
    {
        crate::coverage::hit(ability);
    }
    s.remember(permitter, Memo::CastFromGraveyard(Some(card_type)))
}

/// The types the spell on top of the stack, just begun from `player`'s graveyard under a
/// permanent's permission, may be cast as. With `unless_another`, none where it relies on another
/// permission, a rule change's or a permanent's for one spell a turn, which is used first.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
fn open_for_top<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    unless_another: bool,
) -> Types {
    let entry = top(s);
    let StackItem::Spell {
        object, card, face, ..
    } = entry.item
    else {
        return Types::NONE;
    };
    let face = t.def(card).face(face);
    if unless_another {
        let x = super::least_x(s, t, player, face, entry.costs());
        if s.cast_from_graveyard_by(object).is_some()
            || permitter(s, t, player, object.slot, face, x).is_some()
        {
            return Types::NONE;
        }
    }
    open_types(s, t, player, face)
}

/// Settles the type of the spell on top of the stack, cast as `under` says, where only one is open,
/// and says whether its caster must choose among several ([`decision`]).
#[cold]
#[inline(never)]
pub(in crate::casting) fn asks<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    under: Under<L>,
) -> Result<bool, Full> {
    let chosen = matches!(under, Under::EachType);
    let mut open = numbers(open_for_top(s, t, player, !chosen));
    let Some(only) = open.next() else {
        return Ok(false);
    };
    if open.next().is_some() {
        return Ok(true);
    }
    choose(s, only)?;
    Ok(false)
}

/// The question which type the spell on top of the stack is cast as, which [`asks`] found open.
#[cold]
#[inline(never)]
pub(in crate::casting) fn decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
) -> Result<Decision<L>, Full> {
    let open = open_for_top(s, t, c.player, false);
    let spell = top(s)
        .object()
        .map_or(Bitboard::EMPTY, |object| Bitboard::single(object.slot));
    catalog::decision_among(
        t,
        c.player,
        ChosenKind::CardType,
        Prompt::new(Purpose::CardType),
        spell,
        catalog::of_bytes(|n| is_one_of(n, open)),
    )
}

/// Has the spell on top of the stack be cast as the type numbered `card_type`.
pub(in crate::casting) fn choose<L: Layout>(s: &mut State<L>, card_type: u8) -> Result<(), Full> {
    let entry = top(s);
    let card = entry.card();
    let spell = entry.spell().and_then(|spell| s.spell(spell));
    let spell = spell.expect("the spell being cast");
    let as_type = Continuous::Cost(spell, CostChange::GraveyardType(card_type));
    s.start_effect(card, as_type, Duration::Indefinite)
}

/// The land cards `player` may play from their graveyard under such a permission. The caller asks
/// whether they have a land play left.
#[cold]
#[inline(never)]
pub(super) fn lands<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Bitboard<L::Slot> {
    if open_among(s, t, player, Types::LAND).is_empty() {
        return Bitboard::EMPTY;
    }
    let zone = Zone::Graveyard;
    rule_change::graveyard_to_play(s, t, player).filter(|slot| {
        land_face(s, t, slot).is_some()
            && !rule_change::prohibits_land_from_zone(s, t, slot, zone, player)
    })
}

/// The permanent whose allowance for a land `player` has not used this turn, if they control one.
pub(super) fn land_permitter<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> Option<L::Slot> {
    let land = land_number()?;
    permitters(s, t, player).find(|&slot| !s.graveyard_type_used(slot, land))
}

/// The permanent whose permission lets `player` cast `face` from their graveyard as a spell of one of
/// its types, if one does.
pub(super) fn spell_permitter<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    face: &Face,
) -> Option<L::Slot> {
    let open = open_types(s, t, player, face);
    permitters(s, t, player).find(|&slot| numbers(open).any(|n| !s.graveyard_type_used(slot, n)))
}
