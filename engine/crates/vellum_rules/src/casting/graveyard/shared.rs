//! The permission to play one land or cast one spell from a graveyard in each of your turns
//! ([`Ability::play_from_graveyard_each_turn`](vellum_card::Ability::play_from_graveyard_each_turn)),
//! and what it says of the card played.
//!
//! The spell is found and its use kept as those of a permission for a spell alone are
//! ([`permitter`], [`Memo::CastFromGraveyard`]), and playing a land uses the same memo, so the
//! two share one use each turn. "If you do, it gains [abilities]" starts on the spell as it is
//! begun, while the permanent that says it is surely there, or as it becomes cast where the value
//! of X says which permission it uses, and goes on with the permanent it becomes (see CR 400.7a).
//! A land has it as it enters.
//!
//! Implements: none. A permission to play a card is its parent module's (see CR 601.3).

use vellum_card::{Face, FaceIx, GraveyardPlay, Modification, ObjectAbility, Words};
use vellum_kernel::reference::Spell;

use super::{among_all, each_type, one_among, outside, permitter};
use crate::bitboard::Bitboard;
use crate::casting::costs::x_range_start;
use crate::casting::land::face::{any_face_accepted as land_accepted, land_face};
use crate::casting::steps::top;
use crate::continuous::rule_change;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::EntryChange;
use crate::state::{Duration, GrantRef, LayerChange, Memo, StackItem, State, Zone};
use crate::table::GameTable;

/// The permission of the permanent in `slot`, with the card and the face that print it.
fn permission<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> Option<(&'static GraveyardPlay, L::Card, FaceIx)> {
    let (index, play) = s
        .abilities(t, slot)
        .find_map(|(index, ability)| Some((index, ability.graveyard_play()?)))?;
    let (card, face) = if matches!(index, ObjectAbility::Merged(..)) {
        let (card, face, ..) = s.merged_ability(t, slot, index)?;
        (card, face)
    } else {
        s.definition(slot).record(t)
    };
    Some((play, card, face))
}

/// The permanent whose unused permission lets `player` play a land from their graveyard now: the
/// first in battlefield order, and none outside their own turn. With `land`, one that accepts that
/// land card ([`Ability::play_matching_from_graveyard_each_turn`]).
///
/// [`Ability::play_matching_from_graveyard_each_turn`]: vellum_card::Ability::play_matching_from_graveyard_each_turn
fn land_permitter<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    land: Option<L::Slot>,
) -> Option<L::Slot> {
    let takes = |ability: &vellum_card::Ability| {
        ability.graveyard_play().is_some()
            && match (land, ability.graveyard_play_lands()) {
                (Some(land), Some(&lands)) => land_accepted(s, t, player, land, lands),
                (None, _) | (_, None) => true,
            }
    };
    if s.turn().active() != player {
        return None;
    }
    s.battlefield().iter().copied().find(|&slot| {
        s.controller(slot) == player
            && !s.cast_from_graveyard_this_turn(slot)
            && (s.abilities(t, slot)).any(|(_, ability)| takes(ability))
    })
}

/// The land cards that a permanent lets `player` play from their graveyard now: under this
/// permission, or as a card of one permanent type ([`each_type::lands`]). And those that it lets them
/// play from outside the game ([`outside::lands`]) or from any graveyard ([`among_all::lands`]),
/// or from among some cards of their own ([`one_among::lands`]). The caller asks whether
/// they have a land play left.
#[cold]
#[inline(never)]
pub(in crate::casting) fn lands<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> Bitboard<L::Slot> {
    let among = among_all::lands(s, t, player) | one_among::lands(s, t, player);
    if land_permitter(s, t, player, None).is_none() {
        return among | each_type::lands(s, t, player);
    }
    let zone = Zone::Graveyard;
    let buried = rule_change::graveyard_to_play(s, t, player).filter(|slot| {
        land_face(s, t, slot).is_some()
            && land_permitter(s, t, player, Some(slot)).is_some()
            && !rule_change::prohibits_land_from_zone(s, t, slot, zone, player)
    });
    among | buried | outside::lands(s, t, player)
}

/// Uses a permanent's permission, for the land in `slot` that `player` plays from a graveyard and that
/// nothing else lets them play from there, and says what the land enters with: an allowance for
/// a land alone first, which says nothing of it, and so leaves this one for a spell. Of those, the
/// one for only some cards ([`among_all`]) comes first. Then of those shared with a spell, the one for
/// only some cards ([`one_among`]).
#[cold]
#[inline(never)]
pub(in crate::casting) fn play_land<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> Result<Option<EntryChange<L>>, Full> {
    if among_all::play_land(s, t, player, slot)? || each_type::play_land(s, t, player)? {
        return Ok(None);
    }
    if one_among::play_land(s, t, player, slot)? {
        return Ok(None);
    }
    let Some(permitter) = land_permitter(s, t, player, Some(slot)) else {
        return Ok(None);
    };
    #[cfg(debug_assertions)]
    if let Some((_, ability)) =
        (s.abilities(t, permitter)).find(|(_, ability)| ability.graveyard_play().is_some())
    {
        crate::coverage::hit(ability);
    }
    let gains = permission(s, t, permitter).map(|(play, card, face)| EntryChange {
        modifications: play.changed,
        card,
        face,
    });
    s.remember(permitter, Memo::CastFromGraveyard(None))?;
    Ok(gains)
}

/// The face of the spell on top of the stack, and the least value of X its costs allow, if they
/// have an X.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
fn spell_on_top<'t, L: Layout>(s: &State<L>, t: &'t GameTable) -> Option<(&'t Face, Option<u8>)> {
    let entry = top(s);
    let StackItem::Spell { card, face, .. } = entry.item else {
        return None;
    };
    let face = t.def(card).face(face);
    let x = x_range_start(face, entry.costs(), t.keyed_grants(), false);
    Some((face, x))
}

/// Starts on `spell`, just begun from `player`'s graveyard under a permanent's permission, what
/// that says of it. Which permission that is depends on the value of X, so nothing starts yet on a
/// spell with one ([`settle`]).
#[cold]
#[inline(never)]
pub(super) fn begin<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    spell: Spell<L>,
) -> Result<(), Full> {
    if let Some((face, None)) = spell_on_top(s, t)
        && let Some(permitter) = permitter(s, t, player, spell.slot(), face, 0)
    {
        return change(s, t, permitter, spell);
    }
    Ok(())
}

/// Starts what the permission of `permitter` says of the spell on top of the stack, which becomes
/// cast under it, where that waited for the value of X ([`begin`]).
pub(super) fn settle<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    permitter: L::Slot,
) -> Result<(), Full> {
    if t.changes_land_plays()
        && let Some((_, Some(_))) = spell_on_top(s, t)
        && let Some(spell) = top(s).object().and_then(|object| s.spell(object))
    {
        return change(s, t, permitter, spell);
    }
    Ok(())
}

/// "It gains [abilities]", of `spell` and the permanent it becomes.
fn change<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    permitter: L::Slot,
    spell: Spell<L>,
) -> Result<(), Full> {
    let Some((play, card, face)) = permission(s, t, permitter) else {
        return Ok(());
    };
    for modification in play.changed {
        let Modification::Grant(index) = *modification else {
            unreachable!("the definition check holds these to granted abilities");
        };
        let grant = GrantRef::<L>::on_face(t, card, face, index).grant;
        let gains = LayerChange::Grant(grant, Words::NONE);
        s.start_layer_on_spell(card, spell, gains, Duration::Indefinite)?;
    }
    Ok(())
}
