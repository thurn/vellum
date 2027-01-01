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

use super::{accepting, among_all, each_type, one_among, outside, permitter};
use crate::bitboard::Bitboard;
use crate::casting::costs::x_range_start;
use crate::casting::land::face::{any_face_accepted as land_accepted, land_face};
use crate::casting::steps::top;
use crate::continuous::rule_change;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::EntryChange;
use crate::state::{
    Continuous, CostChange, Duration, GrantRef, LayerChange, Memo, StackItem, State, Zone,
};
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

/// The permanents whose unused permission lets `player` play a land from their graveyard now, in
/// battlefield order, and none outside their own turn. With `land`, those that accept that
/// land card ([`Ability::play_matching_from_graveyard_each_turn`]).
///
/// [`Ability::play_matching_from_graveyard_each_turn`]: vellum_card::Ability::play_matching_from_graveyard_each_turn
pub(super) fn land_permitters<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    land: Option<L::Slot>,
) -> impl Iterator<Item = L::Slot> {
    let takes = move |ability: &vellum_card::Ability| {
        ability.graveyard_play().is_some()
            && match (land, ability.graveyard_play_lands()) {
                (Some(land), Some(&lands)) => land_accepted(s, t, player, land, lands),
                (None, _) | (_, None) => true,
            }
    };
    let yours = s.turn().active() == player;
    s.battlefield().iter().copied().filter(move |&slot| {
        yours
            && s.controller(slot) == player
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
    if land_permitters(s, t, player, None).next().is_none() {
        return among | each_type::lands(s, t, player);
    }
    let zone = Zone::Graveyard;
    let buried = rule_change::graveyard_to_play(s, t, player).filter(|slot| {
        land_face(s, t, slot).is_some()
            && land_permitters(s, t, player, Some(slot)).next().is_some()
            && !rule_change::prohibits_land_from_zone(s, t, slot, zone, player)
    });
    among | buried | outside::lands(s, t, player)
}

/// The permanents whose permissions let `player` play the land card in `slot` from a graveyard, in the
/// order they are used where they are alike in what they say of it: an allowance for a land alone
/// first, which leaves this one for a spell. Of those, the one for only some cards ([`among_all`])
/// comes first. Then of those shared with a spell, the one for only some cards ([`one_among`]).
pub(super) fn permitters_of_land<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> impl Iterator<Item = L::Slot> {
    let own = !among_all::is_foreign(s, t, player, slot);
    among_all::land_permitters(s, t, player, slot)
        .chain(each_type::land_permitter(s, t, player).filter(|_| own))
        .chain(one_among::land_permitters(s, t, player, slot))
        .chain(land_permitters(s, t, player, Some(slot)).filter(move |_| own))
}

/// Uses a permanent's permission, for the land in `slot` that `player` plays from a graveyard, and says
/// what the land enters with: the permission of `chosen`, the permanent they chose
/// ([`super::which`]), or the first that lets them play it ([`permitters_of_land`]).
#[cold]
#[inline(never)]
pub(in crate::casting) fn play_land<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    chosen: Option<L::Slot>,
) -> Result<Option<EntryChange<L>>, Full> {
    let Some(permitter) = chosen.or_else(|| permitters_of_land(s, t, player, slot).next()) else {
        return Ok(None);
    };
    let found = (s.abilities(t, permitter)).find(|(_, ability)| {
        ability.plays_among_graveyards().is_some()
            || ability.grants_each_type_from_graveyard()
            || ability.plays_one_among_graveyard().is_some()
            || ability.graveyard_play().is_some()
    });
    let Some((_, ability)) = found else {
        return Ok(None);
    };
    #[cfg(debug_assertions)]
    crate::coverage::hit(ability);
    // One with an allowance for a land alone remembers its use apart from that for a spell.
    let for_land =
        ability.plays_among_graveyards().is_some() || ability.grants_each_type_from_graveyard();
    let used = each_type::land_number().filter(|_| for_land);
    let gains = permission(s, t, permitter).map(|(play, card, face)| EntryChange {
        modifications: play.changed,
        card,
        face,
    });
    s.remember(permitter, Memo::CastFromGraveyard(used))?;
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

/// Uses the permission of `permitter` for `spell`, just begun from `player`'s graveyard under it as
/// they chose, and starts what it says of the spell. Where the permission accepts only some values
/// of X, the spell may have only those.
#[cold]
#[inline(never)]
pub(super) fn use_at_once<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    permitter: L::Slot,
    spell: Spell<L>,
) -> Result<(), Full> {
    let source = top(s).card();
    if let Some((face, Some(least))) = spell_on_top(s, t) {
        let allows = |x| accepting(s, t, player, permitter, (spell.slot(), face, x)).is_some();
        if !allows(u8::MAX) {
            let values: Vec<u8> = (least..u8::MAX).filter(|&x| allows(x)).collect();
            for x in values {
                let only = Continuous::Cost(spell, CostChange::OfferedX(x));
                s.start_effect(source, only, Duration::Indefinite)?;
            }
        }
    }
    change(s, t, permitter, spell)?;
    #[cfg(debug_assertions)]
    if let Some((_, ability)) =
        (s.abilities(t, permitter)).find(|(_, ability)| ability.graveyard_cast().is_some())
    {
        crate::coverage::hit(ability);
    }
    s.remember(permitter, Memo::CastFromGraveyard(None))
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
