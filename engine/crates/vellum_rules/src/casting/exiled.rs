//! Playing cards from exile under a permanent's standing permission: "During your turn, you may
//! cast cards exiled with Azula and you may cast them as though they had flash. Mana of any type
//! can be spent to cast those spells." Another says which cards by a filter and lets them be
//! played, lands too: "During your turn, you may play cards you don't own with stash counters on
//! them from exile". A rule change may also let mana of any type be spent on some spells
//! wherever they are cast from.
//!
//! A permission a resolved effect grants is an Effects entry on the card
//! ([`super::start::permission`]). This one is a static ability's (see [CR 611.3a]), so it is
//! read of the permanents that say it whenever it is asked about, and lasts while the permanent
//! stays, its condition holds and the card stays in exile. It may let its controller play land
//! cards too, and may ask for life rather than a spell's mana cost
//! ([`super::life_for_mana`]). "Exiled with" links two abilities (see CR 607.2a), so such a
//! permanent finds only the cards that it exiled itself.
//!
//! Implements: none. A permission to cast is the casting module's (see CR 601.3).
//!
//! [CR 611.3a]: https://yawgatog.com/resources/magic-rules/#R6113a

use vellum_card::{Governed, Types};
use vellum_kernel::layout::PaymentCost;
use vellum_kernel::memos::LinkKind;
use vellum_kernel::reference::Spell;

use crate::bitboard::Bitboard;
use crate::card::{Face, FaceIx, ManaCost};
use crate::continuous::rule_change;
use crate::engine::land_face;
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{Continuous, CostChange, Duration, RuleKind, State, Zone, ZoneKey};
use crate::table::{Capability, GameTable};

/// What a permanent says of casting the exiled cards it lets be cast
/// ([`Governed::CastExiledWithThis`], [`Governed::PlayFromExile`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each is one sentence the permission may say"
)]
pub(crate) struct Exiled {
    /// "You may cast them as though they had flash."
    pub(crate) flash: bool,
    /// "Mana of any type can be spent to cast those spells."
    pub(crate) any_mana: bool,
    /// "You may play" them: a land card may be played.
    lands: bool,
    /// "Pay life equal to its mana value rather than pay its mana cost."
    pay_life: bool,
}

/// The cards in exile each permanent lets `player` cast, with what it says of casting them: those
/// it exiled itself, or those its filter accepts, read for its controller ("cards you don't own").
#[cold]
#[inline(never)]
fn permitted<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> impl Iterator<Item = (Bitboard<L::Slot>, Exiled)> {
    let linked = rule_change::makers(s, t, RuleKind::CastExiledWithThis)
        .filter(move |&(_, _, you)| you == player)
        .map(move |(maker, id, _)| {
            let Governed::CastExiledWithThis {
                flash,
                any_mana,
                lands,
                pay_life,
            } = t.rule(id).what
            else {
                unreachable!("a rule change of the kind that lets exiled cards be cast");
            };
            let cards = s.linked(LinkKind::ExiledWith, s.object_ref(maker));
            let terms = Exiled {
                flash,
                any_mana,
                lands,
                pay_life,
            };
            (cards, terms)
        });
    linked.chain(playable(s, t, player))
}

/// The exiled cards each permanent lets `player` play whoever exiled them
/// ([`Governed::PlayFromExile`]), with what it says of casting them.
fn playable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> impl Iterator<Item = (Bitboard<L::Slot>, Exiled)> {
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
            let terms = Exiled {
                flash: false,
                any_mana,
                lands: true,
                pay_life: false,
            };
            (cards, terms)
        })
}

/// The permission permanents give `player` to cast the card in `slot` now, if one does: the best
/// of what each says of casting it. One test in a game with no such card.
#[inline]
pub(crate) fn permission<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> Option<Exiled> {
    if !t.can(Capability::CastsExiled) || s.object(slot).zone() != Zone::Exile {
        return None;
    }
    best_permission(s, t, player, slot)
}

/// [`permission`] for a card in exile. Out of line: only a game with such a card comes here.
#[cold]
#[inline(never)]
fn best_permission<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> Option<Exiled> {
    permitted(s, t, player)
        .filter(|(cards, _)| cards.contains(slot))
        .map(|(_, terms)| terms)
        .reduce(|a, b| Exiled {
            flash: a.flash || b.flash,
            any_mana: a.any_mana || b.any_mana,
            lands: a.lands || b.lands,
            // Only a permission that asks for no life lets the spell be cast without it.
            pay_life: a.pay_life && b.pay_life,
        })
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
    permitted(s, t, player)
        .filter(|(_, terms)| terms.lands)
        .fold(Bitboard::EMPTY, |all, (cards, _)| all | cards)
        .filter(|slot| {
            s.object(slot).zone() == Zone::Exile
                && land_face(s, t, slot).is_some()
                && !rule_change::prohibits_enter_from_zone(s, t, slot, Zone::Exile, Some(player))
        })
}

/// `cost`, the total cost for `player` to cast the card in `slot` as `face`, as they may pay it:
/// with mana of any type where a permanent that lets the card be cast from exile says so
/// ([`permission`]), or a rule change does of such spells ([`any_type_by_rule`]). A cost whose
/// Phyrexian symbols are not yet chosen keeps them, to be paid with life or with mana (see
/// CR 107.4f).
#[inline]
pub(super) fn as_paid<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    cost: ManaCost<u64>,
) -> ManaCost<u64> {
    if t.can_either(Capability::AnyTypeMana, Capability::CastsExiled)
        && cost.phyrexian() == 0
        && !super::color_for_life::possible(t)
        && takes_any_type(s, t, player, slot, face)
    {
        cost.as_any_type()
    } else {
        cost
    }
}

/// Whether mana of any type pays for `player` to cast the card in `slot` as `face`, as
/// [`as_paid`] says.
#[inline]
fn takes_any_type<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
) -> bool {
    permission(s, t, player, slot).is_some_and(|p| p.any_mana)
        || !t.rules_of(RuleKind::SpendAnyTypeToCast).is_empty()
            && any_type_by_rule(s, t, player, face)
}

/// [`as_paid`] in a game where life may pay for the symbols of a color, which has to see them:
/// `cost` is what is left of the total cost once life has.
#[inline]
pub(super) fn left_as_paid<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    cost: PaymentCost<L>,
) -> PaymentCost<L> {
    if super::color_for_life::possible(t)
        && t.can_either(Capability::AnyTypeMana, Capability::CastsExiled)
        && cost.phyrexian() == 0
        && takes_any_type(s, t, player, slot, face)
    {
        super::costs::any_type::<L>(cost).unwrap_or(cost)
    } else {
        cost
    }
}

/// Whether a rule change in force lets `player` spend mana of any type to cast spells like `face`
/// ([`Governed::SpendAnyTypeToCast`]), whatever zone or permission they cast it from.
#[cold]
#[inline(never)]
pub(super) fn any_type_by_rule<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    face: &Face,
) -> bool {
    !t.rules_of(RuleKind::SpendAnyTypeToCast).is_empty()
        && rule_change::permissions(s, t, player, RuleKind::SpendAnyTypeToCast)
            .iter()
            .any(|id| {
                let Governed::SpendAnyTypeToCast(spells) = t.rule(id).what else {
                    unreachable!("a rule change of the kind that lets mana of any type be spent");
                };
                rule_change::accepts(spells, face, 0)
            })
}

/// Whether the card in `slot`, about to be cast as `face`, begins as a spell that mana of any type
/// can be spent to cast: as the permanent that lets it be cast from exile says, where it is cast
/// under such a `standing` permission, or as a rule change says of such spells.
#[inline]
#[allow(clippy::disallowed_methods, reason = "reads the face being cast")]
pub(super) fn begins_any_type<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: FaceIx,
    standing: bool,
) -> bool {
    (standing && permission(s, t, player, slot).is_some_and(|p| p.any_mana))
        || (!t.rules_of(RuleKind::SpendAnyTypeToCast).is_empty()
            && any_type_by_rule(s, t, player, s.copiable(slot).turned(t, face).face(t)))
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

/// The cards in exile that a permanent lets `player` cast now, whatever their timing and costs. A
/// land card is never cast (see [CR 305.9]): "If an object is both a land and another card type, it
/// can be played only as a land. It can't be cast as a spell."
///
/// [CR 305.9]: https://yawgatog.com/resources/magic-rules/#R3059
#[allow(
    clippy::disallowed_methods,
    reason = "reads each face the card may be cast as"
)]
pub(crate) fn spells_in_exile<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> Bitboard<L::Slot> {
    if !t.can(Capability::CastsExiled) {
        return Bitboard::EMPTY;
    }
    permitted(s, t, player)
        .fold(Bitboard::EMPTY, |all, (cards, _)| all | cards)
        .filter(|slot| {
            s.object(slot).zone() == Zone::Exile
                && s.card_def(t, slot).is_some_and(|def| {
                    def.face_ixs().any(|f| {
                        let face = def.face(f);
                        face.playable() && !face.types.intersects(Types::LAND)
                    })
                })
        })
}

/// Starts, on `spell`, what the permission it was cast under says of paying for it: with
/// `any_type`, that mana of any type can be spent. The permission was about the card in exile,
/// which the spell no longer is, so it was read before the card moved. `card` is the spell's.
pub(super) fn begin_on_spell<L: Layout>(
    s: &mut State<L>,
    spell: Spell<L>,
    card: L::Card,
    any_type: bool,
) -> Result<(), Full> {
    if any_type && !s.paid_with_any_type(spell.into()) {
        let paid = Continuous::Cost(spell, CostChange::AnyType);
        s.start_effect(card, paid, Duration::Indefinite)?;
    }
    Ok(())
}
