//! Playing cards from exile under a permanent's standing permission: "During your turn, you may
//! cast cards exiled with Azula and you may cast them as though they had flash. Mana of any type
//! can be spent to cast those spells." Another says which cards by a filter and lets them be
//! played, lands too: "During your turn, you may play cards you don't own with stash counters on
//! them from exile". [`super::any_mana`] reads what one says of paying for the spell.
//!
//! A permission a resolved effect grants is an Effects entry on the card
//! ([`super::start::permission`]). This one is a static ability's (see [CR 611.3a]), so it is
//! read of the permanents that say it whenever it is asked about, and lasts while the permanent
//! stays, its condition holds and the card stays in exile. It may let its controller play land
//! cards too, and may ask for life rather than a spell's mana cost
//! ([`super::life_for_mana`]). One may be for only some spells among the cards its controller owns,
//! and give the permanents they become counters. "Exiled with" links two abilities (see CR 607.2a), so such a
//! permanent finds only the cards that it exiled itself.
//!
//! Implements: none. A permission to cast is the casting module's (see CR 601.3).
//!
//! [CR 611.3a]: https://yawgatog.com/resources/magic-rules/#R6113a

use vellum_card::{CounterKind, ExiledCasts, Governed, OneAtATime, Types};
use vellum_kernel::memos::LinkKind;
use vellum_kernel::reference::Spell;

use crate::bitboard::Bitboard;
use crate::card::{Face, FaceIx};
use crate::continuous::rule_change;
use crate::engine::land_face;
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{Continuous, Duration, RuleKind, State, Zone, ZoneKey};
use crate::table::{Capability, GameTable};

/// The cards in exile each permanent lets `player` cast, with what it says of casting them: those
/// it exiled itself, or those its filter accepts, read for its controller ("cards you don't own").
/// A permission for only some spells ([`ExiledCasts::owned`]) lets a card be cast as those of its
/// faces that it accepts: as `face`, or as any of them if none is given.
#[cold]
#[inline(never)]
fn permitted<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    face: Option<&Face>,
) -> impl Iterator<Item = (Bitboard<L::Slot>, ExiledCasts)> {
    let linked = rule_change::makers(s, t, RuleKind::CastExiledWithThis)
        .filter(move |&(_, _, you)| you == player)
        .map(move |(maker, id, _)| {
            let terms = (t.rule(id).what.exiled_casts())
                .expect("a rule change of the kind that lets exiled cards be cast");
            let mut cards = s.linked(LinkKind::ExiledWith, s.object_ref(maker));
            if let Some(spells) = terms.owned {
                cards = cards.filter(|slot| {
                    s.object(slot).owner() == Some(player)
                        && face.map_or_else(
                            || {
                                castable_faces(s, t, slot)
                                    .any(|face| rule_change::accepts(spells, face, 0))
                            },
                            |face| rule_change::accepts(spells, face, 0),
                        )
                });
            }
            (cards, terms)
        });
    OneAtATime(linked.chain(playable(s, t, player)))
}

/// The faces of the card in `slot` that can be cast as spells. A land card is never cast (see
/// [CR 305.9]): "If an object is both a land and another card type, it can be played only as a
/// land. It can't be cast as a spell."
///
/// [CR 305.9]: https://yawgatog.com/resources/magic-rules/#R3059
#[allow(
    clippy::disallowed_methods,
    reason = "reads each face the card may be cast as"
)]
fn castable_faces<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> impl Iterator<Item = &'static Face> {
    s.card_def(t, slot)
        .into_iter()
        .flat_map(|def| def.face_ixs().map(|ix| def.face(ix)))
        .filter(|face| face.playable() && !face.types.intersects(Types::LAND))
}

/// The exiled cards each permanent lets `player` play whoever exiled them
/// ([`Governed::PlayFromExile`]), with what it says of casting them.
fn playable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> impl Iterator<Item = (Bitboard<L::Slot>, ExiledCasts)> {
    rule_change::makers(s, t, RuleKind::PlayFromExile)
        .filter(move |&(_, _, you)| you == player)
        .map(move |(maker, id, you)| {
            let Governed::PlayFromExile { cards, any_mana } = t.rule(id).what else {
                unreachable!("a rule change of the kind that lets exiled cards be played");
            };
            let words = s.words_of(maker);
            let cards = s
                .players()
                .in_seat_order()
                .fold(Bitboard::EMPTY, |all, owner| {
                    all | s.zone(ZoneKey::Of(owner, Zone::Exile))
                })
                .filter(|slot| cards.matches(s, t, slot, you, &words));
            let terms = ExiledCasts {
                flash: false,
                any_mana,
                lands: true,
                pay_life: false,
                owned: None,
                enters_with: None,
            };
            (cards, terms)
        })
}

/// The permission permanents give `player` to cast the card in `slot` now, as one of its faces, if
/// one does: the best of what each says of casting it. One test in a game with no such card.
#[inline]
pub(crate) fn permission<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> Option<ExiledCasts> {
    if !t.can(Capability::CastsExiled) || s.object(slot).zone() != Zone::Exile {
        return None;
    }
    best_permission(s, t, player, slot, None)
}

/// [`permission`] for a card in exile, to cast it as `face` if one is given. Out of line: only a
/// game with such a card comes here.
#[cold]
#[inline(never)]
fn best_permission<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: Option<&Face>,
) -> Option<ExiledCasts> {
    permitted(s, t, player, face)
        .filter(|(cards, _)| cards.contains(slot))
        .map(|(_, terms)| terms)
        .reduce(|a, b| ExiledCasts {
            flash: a.flash || b.flash,
            any_mana: a.any_mana || b.any_mana,
            lands: a.lands || b.lands,
            // Only a permission that asks for no life lets the spell be cast without it.
            pay_life: a.pay_life && b.pay_life,
            // Only a permission for some spells restricts which face is cast.
            owned: a.owned.and(b.owned),
            // The player would choose the permission that gives no counters.
            enters_with: a.enters_with.and(b.enters_with),
        })
}

/// Whether the permissions for the card in `slot`, in exile, may be for only some of its faces, so
/// that each cast asks [`permits`]: where no other effect lets it be cast. One test in a game with
/// no permanent that lets the cards it exiled be cast.
#[inline]
pub(super) fn asks_face<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> bool {
    permission(s, t, player, slot).is_some_and(|terms| terms.owned.is_some())
        && super::start::permission(s, t, player, slot, FaceIx::FRONT).is_none()
}

/// Whether a permanent lets `player` cast the card in `slot`, in exile, as `face` for its mana
/// cost. A permission for some spells is asked of the spell the card would be ([CR 601.3e]):
/// "These alternative characteristics replace the object’s characteristics for this
/// determination."
///
/// [CR 601.3e]: https://yawgatog.com/resources/magic-rules/#R6013e
pub(super) fn permits<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
) -> bool {
    best_permission(s, t, player, slot, Some(face)).is_some_and(|terms| !terms.pay_life)
}

/// The counters that the permanent enters with if `player` casts the card in `slot` as `face` now
/// under a permanent's permission, read while the card is still in exile. One test in a game with
/// no permanent that lets the cards it exiled be cast.
#[inline]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
pub(super) fn counters_of_cast<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: FaceIx,
) -> Option<(CounterKind, u8)> {
    if !t.can(Capability::CastsExiled) || s.object(slot).zone() != Zone::Exile {
        return None;
    }
    let face = s.copiable(slot).turned(t, face).face(t);
    best_permission(s, t, player, slot, Some(face))?.enters_with
}

/// Starts "that creature enters with a finality counter on it" on `spell`, just cast from exile
/// under a permission that says so ([`counters_of_cast`]). It is about the spell, so it holds
/// whatever becomes of the permanent that gave the permission, and a copy of the spell, which was
/// not cast (see CR 707.10), has none.
#[cold]
#[inline(never)]
pub(super) fn begin_with_counters<L: Layout>(
    s: &mut State<L>,
    spell: Spell<L>,
    card: L::Card,
    (kind, count): (CounterKind, u8),
) -> Result<(), Full> {
    let effect = Continuous::EntersWith(spell, kind, count.into());
    s.start_effect(card, effect, Duration::Indefinite)
}

/// Whether `player` may cast the card in `slot` only for life equal to its mana value, as the
/// permanent that exiled it asks, and under no other permission. One test in a game with no
/// permanent that lets the cards it exiled be cast.
#[inline]
pub(super) fn asks_life<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> bool {
    permission(s, t, player, slot).is_some_and(|terms| terms.pay_life)
        && super::start::permission(s, t, player, slot, FaceIx::FRONT).is_none()
}

/// The land cards in exile that a permanent lets `player` play now
/// (see [CR 116.2a]): "To play a land, a player puts that land onto the battlefield from the zone it
/// was in (usually that player's hand)." The caller has found that `player` may play a land now.
///
/// [CR 116.2a]: https://yawgatog.com/resources/magic-rules/#R1162a
pub(crate) fn lands<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Bitboard<L::Slot> {
    if !t.can(Capability::CastsExiled) {
        return Bitboard::EMPTY;
    }
    playable_lands(s, t, player)
}

#[cold]
#[inline(never)]
fn playable_lands<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Bitboard<L::Slot> {
    permitted(s, t, player, None)
        .filter(|(_, terms)| terms.lands)
        .fold(Bitboard::EMPTY, |all, (cards, _)| all | cards)
        .filter(|slot| {
            s.object(slot).zone() == Zone::Exile
                && land_face(s, t, slot).is_some()
                && !rule_change::prohibits_land_from_zone(s, t, slot, Zone::Exile, player)
        })
}

/// The cards in exile that a permanent lets `player` cast or play as a land now, whatever their
/// timing and costs: the table shows them beside the player's hand.
pub fn castable_from_exile<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> Bitboard<L::Slot> {
    if !t.can(Capability::CastsExiled) {
        return Bitboard::EMPTY;
    }
    spells_in_exile(s, t, player) | playable_lands(s, t, player)
}

/// The cards in exile that a permanent lets `player` cast now, whatever their timing and costs.
pub(crate) fn spells_in_exile<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> Bitboard<L::Slot> {
    if !t.can(Capability::CastsExiled) {
        return Bitboard::EMPTY;
    }
    permitted(s, t, player, None)
        .fold(Bitboard::EMPTY, |all, (cards, _)| all | cards)
        .filter(|slot| {
            s.object(slot).zone() == Zone::Exile && castable_faces(s, t, slot).next().is_some()
        })
}
