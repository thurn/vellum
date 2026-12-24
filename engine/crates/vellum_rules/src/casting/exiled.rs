//! Casting the cards a permanent exiled, under its own standing permission: "During your turn,
//! you may cast cards exiled with Azula and you may cast them as though they had flash. Mana of
//! any type can be spent to cast those spells."
//!
//! A permission a resolved effect grants is an Effects entry on the card
//! ([`super::start::permission`]). This one is a static ability's (see [CR 611.3a]), so it is
//! read of the permanents that say it whenever it is asked about, and lasts while the permanent
//! stays, its condition holds and the card stays in exile. It may let its controller play land
//! cards too, and may ask for life rather than a spell's mana cost
//! ([`super::life_for_mana`]). The two abilities are linked (see
//! CR 607.2a), so a permanent finds only the cards that it exiled itself.
//!
//! Implements: none. A permission to cast is the casting module's (see CR 601.3).
//!
//! [CR 611.3a]: https://yawgatog.com/resources/magic-rules/#R6113a

use vellum_card::{Governed, Types};
use vellum_kernel::memos::LinkKind;
use vellum_kernel::reference::Spell;

use crate::bitboard::Bitboard;
use crate::card::FaceIx;
use crate::continuous::rule_change;
use crate::engine::land_face;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{Continuous, CostChange, Duration, RuleKind, State, Zone};
use crate::table::{Capability, GameTable};

/// What a permanent says of casting the cards it exiled ([`Governed::CastExiledWithThis`]).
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

/// The cards in exile each permanent lets `player` cast, with what it says of casting them.
#[cold]
#[inline(never)]
fn permitted<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> impl Iterator<Item = (Bitboard<L::Slot>, Exiled)> {
    rule_change::makers(s, t, RuleKind::CastExiledWithThis)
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
        })
}

/// The permission a permanent gives `player` to cast the card in `slot`, if one that exiled it
/// says so now. One test in a game with no such card.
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
    permitted(s, t, player).find_map(|(cards, terms)| cards.contains(slot).then_some(terms))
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

/// The land cards in exile that a permanent that exiled them lets `player` play now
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

/// The cards in exile that a permanent that exiled them lets `player` cast now, or play as a
/// land, whatever their timing and costs: the table shows them beside the player's hand. A land
/// card is never cast (see [CR 305.9]): "If an object is both a land and another card type, it
/// can be played only as a land. It can't be cast as a spell."
///
/// [CR 305.9]: https://yawgatog.com/resources/magic-rules/#R3059
#[allow(
    clippy::disallowed_methods,
    reason = "reads each face the card may be cast as"
)]
pub fn castable_from_exile<L: Layout>(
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
        | playable_lands(s, t, player)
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
    if any_type {
        let paid = Continuous::Cost(spell, CostChange::AnyType);
        s.start_effect(card, paid, Duration::Indefinite)?;
    }
    Ok(())
}
