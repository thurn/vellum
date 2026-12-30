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
//! and give the permanents they become counters. One may be for a single card on each of the
//! player's turns, a spell among them cast only without paying its mana cost. One may let any
//! number of lands be played but one spell be cast each turn ([`use_one_spell`]). "Exiled with"
//! links two abilities (see CR 607.2a), so such a permanent finds only the cards that it exiled
//! itself.
//!
//! One more lets its controller play one card each turn, among those with a counter that an ability
//! they controlled exiled ([`Governed::PlayFromExileOnceEachTurn`]). Beginning to play the card uses
//! it ([`use_once_each_turn`]).
//!
//! Implements: none. A permission to cast is the casting module's (see CR 601.3).
//!
//! [CR 611.3a]: https://yawgatog.com/resources/magic-rules/#R6113a

use vellum_card::{CastingOption, CounterKind, ExiledCasts, Filter, Governed, OneAtATime, Types};
use vellum_kernel::memos::{AbilityKey, LinkKind};
use vellum_kernel::reference::Spell;

use crate::bitboard::Bitboard;
use crate::card::{Castings, Face, FaceIx};
use crate::casting::land::face::land_face;
use crate::continuous::rule_change;
use crate::filter::{Evaluate, is_for};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::{Continuous, Duration, Permission, RuleKind, State, Zone, ZoneKey};
use crate::table::{Capability, GameTable};

mod for_less;
mod foreign;
mod limited;
pub(crate) mod once_per_type;
mod one_play;
mod yours;
pub(crate) use for_less::discount;
pub(super) use for_less::{begin_on_spell, less_of_cast};
pub(super) use limited::{offers, paying};
pub(super) use one_play::{begin_from_exile, commit_spell, use_for_land};

/// The cards in exile each permanent lets `player` cast, with what it says of casting them: any number
/// of them ([`any_number`]), or one more this turn ([`once_each_turn`]).
#[cold]
#[inline(never)]
fn permitted<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    face: Option<&Face>,
) -> impl Iterator<Item = (Bitboard<L::Slot>, ExiledCasts)> {
    let once = once_each_turn(s, t, player).map(|(_, cards, any_color)| {
        let terms = ExiledCasts {
            any_color,
            ..PLAYABLE
        };
        (cards, terms)
    });
    OneAtATime(any_number(s, t, player, face).chain(once))
}

/// The cards in exile each permanent lets `player` cast as often as they like, with what it says of
/// casting them: those it exiled itself, for good or until it leaves the battlefield, or those its
/// filter accepts, read for its controller ("cards you don't own").
/// A permission for only some spells ([`ExiledCasts::owned`]) lets a card be cast as those of its
/// faces that it accepts: as `face`, or as any of them if none is given. One for a single card on
/// each of the player's turns ([`ExiledCasts::once_on_your_turn`]) allows none on another player's
/// turn, and none once its permanent has been used this turn. One for a single spell each turn
/// ([`ExiledCasts::one_spell_each_turn`]) allows none once `player` has cast it, and its lands are
/// then those of [`lands_after_spell`].
#[cold]
#[inline(never)]
fn any_number<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    face: Option<&Face>,
) -> impl Iterator<Item = (Bitboard<L::Slot>, ExiledCasts)> {
    let linked = rule_change::makers(s, t, RuleKind::CastExiledWithThis).filter_map(
        move |(maker, id, you)| {
            let rule = t.rule(id);
            // One that asks for another cost makes ways of its own ([`paying`]).
            let terms = rule.what.exiled_casts()?;
            if !is_for(&rule.players, player, you) {
                return None;
            }
            if let Some(linked) = terms.linked {
                let cards = limited::cards(s, t, (maker, id), player, linked, face)?;
                return Some((cards, terms));
            }
            if foreign::is_one_each_turn(terms) {
                return Some((foreign::cards(s, t, (maker, id), player, terms)?, terms));
            }
            if (terms.once_on_your_turn
                && (s.turn().active() != player
                    || rule_change::unused_ability(s, t, maker, id).is_none()))
                || (terms.one_spell_each_turn
                    && rule_change::unused_by(s, t, maker, id, player).is_none())
            {
                return None;
            }
            let mut cards = s.exiled_by_abilities_of(s.object_ref(maker));
            if terms.own {
                // The player who exiled a card is the one who may look at it.
                cards = cards.filter(|slot| s.may_look_in_exile(player, slot));
            }
            if terms.own_this_turn {
                cards = cards.filter(|slot| s.exiled_this_turn_by(slot, player));
            }
            if let Some(spells) = terms.owned {
                cards = owned_by(s, t, cards, player, spells, face);
            }
            Some((cards, terms))
        },
    );
    OneAtATime(
        linked
            .chain(of_emblems(s, t, player))
            .chain(started(s, t, player, face))
            .chain(playable(s, t, player))
            .chain(yours::permitted(s, t, player, face))
            .chain(once_per_type::permitted(s, t, player, face)),
    )
}

/// The cards in exile among which a permanent still lets `player` play lands though they have cast
/// their one spell from among them this turn ([`ExiledCasts::one_spell_each_turn`]): "You can't cast
/// more than one spell this way each turn" says nothing of lands, which are not cast (see
/// CR 305.1).
fn lands_after_spell<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Bitboard<L::Slot> {
    rule_change::makers(s, t, RuleKind::CastExiledWithThis)
        .filter(|&(maker, id, you)| {
            you == player
                && (t.rule(id).what.exiled_casts()).is_some_and(|terms| terms.one_spell_each_turn)
                && rule_change::unused_by(s, t, maker, id, player).is_none()
        })
        .fold(Bitboard::EMPTY, |all, (maker, ..)| {
            all | s.exiled_by_abilities_of(s.object_ref(maker))
        })
}

/// Uses up, for this turn, the permission under which `player` casts the card in `slot`, still in
/// exile, as `face`, if a permanent gives it for one spell each turn
/// ([`ExiledCasts::one_spell_each_turn`]) and nothing else lets the card be cast. The spell is cast
/// whatever becomes of it on the stack, so one that is countered has used it. Says whether it used
/// one up. One test in a game with no such permission.
#[inline]
pub(super) fn use_one_spell<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: FaceIx,
) -> Result<bool, Full> {
    if !t.can(Capability::CastsExiled) || s.object(slot).zone() != Zone::Exile {
        return Ok(false);
    }
    use_spell_permit(s, t, player, slot, face)
}

#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
fn use_spell_permit<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: FaceIx,
) -> Result<bool, Full> {
    let permit =
        rule_change::makers(s, t, RuleKind::CastExiledWithThis).find_map(|(maker, id, you)| {
            let limited =
                (t.rule(id).what.exiled_casts()).is_some_and(|terms| terms.one_spell_each_turn);
            let exiled = s.exiled_by_abilities_of(s.object_ref(maker));
            (limited && you == player && exiled.contains(slot))
                .then(|| rule_change::unused_by(s, t, maker, id, player))
                .flatten()
                .map(|ability| (maker, ability))
        });
    let Some((maker, ability)) = permit else {
        return Ok(false);
    };
    let face = s.copiable(slot).turned(t, face).face(t);
    let otherwise = printed(s, t, player, slot, Some(face))
        || any_number(s, t, player, Some(face)).any(|(cards, terms)| {
            cards.contains(slot)
                && !terms.one_spell_each_turn
                && !terms.one_play
                && !terms.pay_life
                && !terms.free
        });
    if otherwise {
        return Ok(false);
    }
    s.mark_ability_used(maker, ability)?;
    Ok(true)
}

/// The cards exiled with the permanent that gave `player` each of their emblems that lets them be
/// played, with what the emblem says of casting them: "You may play cards exiled with [the
/// planeswalker]" (see [CR 114.4]): "Abilities of emblems function in the command zone." The
/// permanent may have left, and each emblem means the cards of the one that gave it alone.
///
/// [CR 114.4]: https://yawgatog.com/resources/magic-rules/#R1144
fn of_emblems<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> impl Iterator<Item = (Bitboard<L::Slot>, ExiledCasts)> {
    let emblems = if t.can(Capability::LinksEmblems) {
        s.emblems_of(player)
    } else {
        Bitboard::EMPTY
    };
    emblems
        .sorted(|slot| slot)
        .into_iter()
        .filter_map(move |emblem| {
            let rules = s.definition(emblem).rules(t);
            let id = (rules
                .common(t.rules_of(RuleKind::CastExiledWithThis))
                .iter())
            .next()?;
            let terms = (t.rule(id).what.exiled_casts()).filter(|terms| terms.linked.is_none())?;
            Some((s.exiled_with_giver(emblem), terms))
        })
}

/// The cards that a permanent exiled, for each resolved ability of it that lets `player` play them
/// for a while, with what the ability says of casting them: "Until end of turn, you may play cards
/// exiled with [this]." The permanent may have left, and the cards are read whenever this is asked,
/// so one that it exiled after the ability resolved is among them (see [CR 611.2c]): "A continuous
/// effect generated by the resolution of a spell or ability that doesn't modify the characteristics or
/// change the controller of any objects modifies the rules of the game, so it can affect objects that
/// weren't affected when that continuous effect began."
///
/// [CR 611.2c]: https://yawgatog.com/resources/magic-rules/#R6112c
fn started<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    face: Option<&Face>,
) -> impl Iterator<Item = (Bitboard<L::Slot>, ExiledCasts)> {
    s.started_group_rules(player, t.rules_of(RuleKind::CastExiledWithThis))
        .filter_map(move |(id, _, source)| {
            // Only a permanent has the limits of a [`Governed::LinkedCast`] read ([`limited`]).
            let terms = (t.rule(id).what.exiled_casts()).filter(|terms| terms.linked.is_none())?;
            let mut cards = s.linked(LinkKind::ExiledWith, source?);
            if let Some(spells) = terms.owned {
                cards = owned_by(s, t, cards, player, spells, face);
            }
            Some((cards, terms))
        })
}

/// The cards of `cards` that `player` owns and that can be cast as `face`, or as any of their faces
/// if none is given, as a spell that `spells` accepts ([`ExiledCasts::owned`]). A filter of every
/// spell limits only who owns the card, so a land card passes it.
fn owned_by<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    cards: Bitboard<L::Slot>,
    player: Seat,
    spells: Filter,
    face: Option<&Face>,
) -> Bitboard<L::Slot> {
    cards.filter(|slot| {
        s.object(slot).owner() == Some(player)
            && (spells == Filter::Any
                || face.map_or_else(
                    || castable_faces(s, t, slot).any(|face| rule_change::accepts(spells, face, 0)),
                    |face| rule_change::accepts(spells, face, 0),
                ))
    })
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

/// A printed permission works in face-up exile, and only for the face that prints it.
/// See [CR 113.6b]: "An ability that states which zones it functions in functions only from
/// those zones." With no face chosen yet, any castable face makes the card a candidate.
///
/// [CR 113.6b]: https://yawgatog.com/resources/magic-rules/#R1136b
fn printed<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: Option<&Face>,
) -> bool {
    if !t.can(Capability::CastsSelfFromExile) {
        return false;
    }
    let object = s.object(slot);
    let permits = |face: &Face| {
        face.casting
            .iter()
            .any(|option| matches!(option, CastingOption::FromExile))
    };
    object.zone() == Zone::Exile
        && object.owner() == Some(player)
        && !object.face().is_face_down()
        && face.map_or_else(|| castable_faces(s, t, slot).any(permits), permits)
}

/// Whether the card in `slot` lets its owner cast it from exile as `face` on terms no worse than
/// those of `other`, an effect's permission: that effect may add to the cost, ask for life or use
/// up a number of casts, as Elite Spellbinder makes the card it exiled cost {2} more. The player
/// chooses which permission to use (see CR 601.3), and would take the card's own. An effect that
/// waives the mana cost, or widens which mana pays it, still offers something more. One test in a
/// game with no such card.
#[inline]
pub(super) fn prefers_printed<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    face: FaceIx,
    other: Permission,
) -> bool {
    t.can(Capability::CastsSelfFromExile)
        && !other.waives_mana_cost()
        && other.spends.change().is_none()
        && printed_as(s, t, other.player, slot, face)
}

/// [`printed`] for one face of the card by its index.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
fn printed_as<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: FaceIx,
) -> bool {
    let face = s.copiable(slot).turned(t, face).face(t);
    printed(s, t, player, slot, Some(face))
}

/// The exiled cards each permanent lets `player` play whoever exiled them
/// ([`Governed::PlayFromExile`], [`Governed::CastFromExile`]), with what it says of casting them.
fn playable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> impl Iterator<Item = (Bitboard<L::Slot>, ExiledCasts)> {
    rule_change::makers(s, t, RuleKind::PlayFromExile)
        .filter(move |&(_, _, you)| you == player)
        .filter_map(move |(maker, id, you)| {
            let what = t.rule(id).what;
            let (cards, terms) = if let Governed::PlayFromExile { cards, any_mana } = what {
                let terms = ExiledCasts {
                    any_mana,
                    ..PLAYABLE
                };
                (cards, terms)
            } else if let Governed::CastFromExile {
                cards,
                snow_as_any_color,
            } = what
            {
                let terms = ExiledCasts {
                    snow_as_any_color,
                    lands: false,
                    ..PLAYABLE
                };
                (cards, terms)
            } else {
                return None;
            };
            Some((accepted(s, t, maker, you, cards), terms))
        })
}

/// A permission to play cards, lands too, for their own costs.
const PLAYABLE: ExiledCasts = ExiledCasts {
    lands: true,
    ..ExiledCasts::PLAIN
};

/// The cards in exile that `cards` accepts, read for `you`, who controls the permanent in `maker`.
fn accepted<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    maker: L::Slot,
    you: Seat,
    cards: vellum_card::Filter,
) -> Bitboard<L::Slot> {
    let words = s.words_of(maker);
    (s.players().in_seat_order())
        .fold(Bitboard::EMPTY, |all, owner| {
            all | s.zone(ZoneKey::Of(owner, Zone::Exile))
        })
        .filter(|slot| cards.matches(s, t, slot, you, &words))
}

/// A permanent that lets a player play one card from exile this turn, with the key of its ability.
type Permitter<L> = (<L as Layout>::Slot, AbilityKey<L>);

/// The permanents whose permission to play one card from exile each turn `player` has not used this
/// turn ([`Governed::PlayFromExileOnceEachTurn`]), one for each such rule change, with the cards it
/// is for and whether mana may be spent on them as though it were mana of any color. "If it was exiled
/// by an ability you controlled" asks who controlled the ability as it exiled the card
/// ([`State::exiled_by_ability_of`]), whatever has become of its source.
fn once_each_turn<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> impl Iterator<Item = (Permitter<L>, Bitboard<L::Slot>, bool)> {
    let rules = if t.can(Capability::ReadsExilers) {
        t.rules_of(RuleKind::PlayFromExile)
    } else {
        crate::state::Rules::NONE
    };
    rules.iter().filter_map(move |id| {
        let Governed::PlayFromExileOnceEachTurn { cards, any_color } = t.rule(id).what else {
            return None;
        };
        let permitter = rule_change::unused_this_turn(s, t, RuleKind::PlayFromExile, id, player)?;
        let cards = accepted(s, t, permitter.0, player, cards)
            .filter(|slot| s.exiled_by_ability_of(slot, player));
        Some((permitter, cards, any_color))
    })
}

/// Uses up the permission for one card each turn that `player` relies on to play the card in `slot`,
/// still in exile, as `face`, or as a land if none is given. One that lets it be played any number of
/// times is relied on first, unless only the permission for each turn lets mana be spent on the spell
/// as though it were mana of any color. The player would choose (see CR 601.3). One test in a game
/// with no such permission.
#[inline]
pub(super) fn use_once_each_turn<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: Option<FaceIx>,
) -> Result<bool, Full> {
    if !t.can(Capability::ReadsExilers) || s.object(slot).zone() != Zone::Exile {
        return Ok(false);
    }
    use_permitter(s, t, player, slot, face)
}

#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
fn use_permitter<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: Option<FaceIx>,
) -> Result<bool, Full> {
    let Some((permitter, _, any_color)) =
        once_each_turn(s, t, player).find(|(_, cards, _)| cards.contains(slot))
    else {
        return Ok(false);
    };
    let face = face.map(|face| s.copiable(slot).turned(t, face).face(t));
    let unlimited = |terms: &ExiledCasts| {
        if face.is_some() {
            !terms.pay_life
                && !terms.free
                && !terms.one_play
                && (terms.any_mana || terms.any_color || !any_color)
        } else {
            terms.lands && !terms.one_play
        }
    };
    if face.is_none() && lands_after_spell(s, t, player).contains(slot) {
        return Ok(false);
    }
    if (face.is_some() && !any_color && printed(s, t, player, slot, face))
        || any_number(s, t, player, face)
            .any(|(cards, terms)| cards.contains(slot) && unlimited(&terms))
    {
        return Ok(false);
    }
    let (maker, ability) = permitter;
    s.mark_ability_used(maker, ability)?;
    Ok(true)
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

/// [`permission`] to cast the card as the face that `face` gives: one permission may be for a
/// creature card's Adventure alone, and says nothing of what is spent on the creature spell.
#[inline]
pub(super) fn permission_as<'a, L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: impl FnOnce() -> &'a Face,
) -> Option<ExiledCasts> {
    if !t.can(Capability::CastsExiled) || s.object(slot).zone() != Zone::Exile {
        return None;
    }
    best_permission(s, t, player, slot, Some(face()))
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
        .chain(printed(s, t, player, slot, face).then_some(ExiledCasts::PLAIN))
        .reduce(|a, b| ExiledCasts {
            flash: a.flash || b.flash,
            any_mana: a.any_mana || b.any_mana,
            any_color: a.any_color || b.any_color,
            snow_as_any_color: a.snow_as_any_color || b.snow_as_any_color,
            lands: a.lands || b.lands,
            // Only a permission that asks for no life lets the spell be cast without it.
            pay_life: a.pay_life && b.pay_life,
            // Only a permission for some spells restricts which face is cast.
            owned: a.owned.and(b.owned),
            spells: a.spells.and(b.spells),
            // The player would choose the permission that gives no counters.
            enters_with: a.enters_with.and(b.enters_with),
            // Only a permission that lets the spell be cast for its costs lets it be cast for them,
            // whatever else one that lets it be cast for nothing says (see [`gives_free`]).
            free: a.free && b.free,
            once_on_your_turn: a.once_on_your_turn && b.once_on_your_turn,
            one_spell_each_turn: a.one_spell_each_turn && b.one_spell_each_turn,
            own: a.own && b.own,
            own_this_turn: a.own_this_turn && b.own_this_turn,
            one_foreign_spell: a.one_foreign_spell && b.one_foreign_spell,
            one_play_on_own_turn: a.one_play_on_own_turn && b.one_play_on_own_turn,
            // The player would choose the permission that takes the most off.
            less: a.less.max(b.less),
            linked: a.linked.and(b.linked),
            one_play: a.one_play && b.one_play,
        })
}

/// The exiled cards on which `player` may spend mana from snow sources as though it were mana of any
/// color, for the reference that checks payments.
pub(crate) fn snow_as_any_color_from_exile<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> Bitboard<L::Slot> {
    if !t.can(Capability::CastsExiled) {
        return Bitboard::EMPTY;
    }
    (permitted(s, t, player, None))
        .filter(|(_, terms)| terms.snow_as_any_color)
        .fold(Bitboard::EMPTY, |all, (cards, _)| all | cards)
}

/// For an exiled card without a front-face permission, whether a permanent offers a cast
/// with an added cost and whether each cast must check its face and costs with [`permits`].
/// Read the permanent's terms once for all the ways it can restrict the cast.
#[cold]
#[inline(never)]
pub(super) fn cast_checks<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    by_face: bool,
) -> (bool, bool) {
    let beside = limited::asks_beside(s, t, player, slot);
    let check = match permission(s, t, player, slot) {
        Some(terms) => {
            terms.pay_life
                || terms.free
                || terms.owned.is_some()
                || terms.spells.is_some()
                || terms.linked.is_some()
                || printed(s, t, player, slot, None)
        }
        // An added cost alone leaves no plain cast unless an effect permits a face.
        None => beside && !by_face,
    };
    (beside, check)
}

/// Whether a permanent lets `player` cast the card in `slot`, in exile, as `face` now without paying
/// its mana cost ([`ExiledCasts::free`]).
#[cold]
#[inline(never)]
pub(super) fn gives_free<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
) -> bool {
    s.object(slot).zone() == Zone::Exile
        && permitted(s, t, player, Some(face))
            .any(|(cards, terms)| terms.free && cards.contains(slot))
}

/// Uses up, for this turn, the permission under which `player` plays the card in `slot`, still in
/// exile, if a permanent gives it for one card on each of their turns
/// ([`ExiledCasts::once_on_your_turn`]) or for one spell each turn ([`vellum_card::LinkedCast::once`]). It is used as the card is played, so a spell that is
/// countered has used it too. The caller has found that no other permission allows the play.
#[cold]
#[inline(never)]
pub(super) fn use_once<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> Result<(), Full> {
    let used =
        rule_change::makers(s, t, RuleKind::CastExiledWithThis).find_map(|(maker, id, you)| {
            let terms = t.rule(id).what.exiled_casts()?;
            let exiled = s.exiled_by_abilities_of(s.object_ref(maker));
            if you != player || !exiled.contains(slot) {
                return None;
            }
            if terms.linked.is_some_and(|linked| linked.once) {
                rule_change::unused_by(s, t, maker, id, player)
            } else {
                (terms.once_on_your_turn)
                    .then(|| rule_change::unused_ability(s, t, maker, id))
                    .flatten()
            }
            .map(|ability| (maker, ability))
        });
    match used {
        Some((maker, ability)) => s.mark_ability_used(maker, ability),
        None => Ok(()),
    }
}

/// Whether a permanent lets `player` cast the card in `slot`, in exile, as `face` with `costs`: for
/// its mana cost, or without paying it where the permission says so ([`ExiledCasts::free`]). A
/// permission for some spells is asked of the spell the card would be ([CR 601.3e]):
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
    costs: Castings,
) -> bool {
    best_permission(s, t, player, slot, Some(face))
        .is_some_and(|terms| !terms.pay_life && (!terms.free || costs.is_free()))
}

/// The counters that the permanent enters with if `player` casts the card in `slot` as `face` now
/// under a permanent's permission, read while the card is still in exile or on top of a library. One
/// test in a game with no permanent that lets the cards it exiled, or that top card, be cast.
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
    costs: Castings,
) -> Option<(CounterKind, u8)> {
    if t.can(Capability::LibraryTop) && s.object(slot).zone() == Zone::Library {
        return super::legal::counter_of_cast(s, t, player, slot, face, costs)
            .map(|kind| (kind, 1));
    }
    if !t.can(Capability::CastsExiled) || s.object(slot).zone() != Zone::Exile {
        return None;
    }
    let face = s.copiable(slot).turned(t, face).face(t);
    best_permission(s, t, player, slot, Some(face))?.enters_with
}

/// Starts "that creature enters with a finality counter on it" on `spell`, just cast from exile
/// or from the top of a library under a permission that says so ([`counters_of_cast`]). It is about the spell, so it holds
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

/// Ends what lasts "until this card is cast from exile" ([`Duration::UntilCastFromExile`]) as the spell
/// on top of the stack, a card cast from exile, becomes cast: the mana the effect let a land make has
/// paid for the spell by now. One test in a game with no such effect.
#[inline]
pub(super) fn end_until_cast<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    from: Zone,
) -> Result<(), Full> {
    if !t.can(Capability::UntilCastFromExile) || from != Zone::Exile {
        return Ok(());
    }
    end_held(s, t, sink)
}

#[cold]
#[inline(never)]
fn end_held<L: Layout>(s: &mut State<L>, t: &GameTable, sink: &mut Sink<L>) -> Result<(), Full> {
    let entry = super::steps::top(s);
    if let Some(spell) = entry.spell()
        && s.end_until_cast(spell.slot)
    {
        crate::continuous::layers::refresh(s, t, sink)?;
    }
    Ok(())
}

/// Whether `player` may cast the card in `slot` only for life equal to its mana value, as an
/// effect's permission on the card asks ([`CastTerms::pay_life_mana_value`]), or as the permanent
/// that exiled it does, and under no other permission. A card in a hand is cast as any other is. One
/// test in a game with neither.
///
/// [`CastTerms::pay_life_mana_value`]: vellum_card::CastTerms::pay_life_mana_value
#[inline]
pub(super) fn asks_life<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> bool {
    if !t.can(Capability::CastsExiled) || s.object(slot).zone() == Zone::Hand {
        return false;
    }
    match super::start::permission(s, t, player, slot, FaceIx::FRONT) {
        Some(granted) => granted.terms.is_for_life(),
        None => permission(s, t, player, slot).is_some_and(|terms| terms.pay_life),
    }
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
        .fold(lands_after_spell(s, t, player), |all, (cards, _)| {
            all | cards
        })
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

/// The cards a permanent or their own text lets `player` cast from exile, before timing and costs.
pub(crate) fn spells_in_exile<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> Bitboard<L::Slot> {
    if !t.can(Capability::CastsExiled) {
        return Bitboard::EMPTY;
    }
    let own = if t.can(Capability::CastsSelfFromExile) {
        s.zone(ZoneKey::Of(player, Zone::Exile))
            .filter(|slot| printed(s, t, player, slot, None))
    } else {
        Bitboard::EMPTY
    };
    permitted(s, t, player, None)
        .fold(
            own | limited::paying_any(s, t, player),
            |all, (cards, _)| all | cards,
        )
        .filter(|slot| {
            s.object(slot).zone() == Zone::Exile && castable_faces(s, t, slot).next().is_some()
        })
}
