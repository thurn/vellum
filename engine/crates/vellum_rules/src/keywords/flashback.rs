//! Flashback (see [CR 702.34](https://yawgatog.com/resources/magic-rules/#R70234)).
//!
//! Implements: CR 702.34a

use vellum_card::{FaceIx, FlashbackCost, GraveyardKeyword, KeyedGrant, Objects, PermitStatus};
use vellum_kernel::reference::{Graveyard, Spell};

use crate::casting::permit;
#[cfg(doc)]
use crate::casting::start;
use crate::continuous::rule_change;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue};
use crate::resolution::Resolution;
use crate::state::{
    CastReplacement, Continuous, Duration, Free, MoveReplacement, ObjectRef, Permission, Permitted,
    State,
};
use crate::table::{Capability, GameTable};

/// The card in `object`'s slot gains `keyword` until end of turn, for `player`, its cost the
/// card's mana cost or the mana the keyword names. Flashback
/// ([CR 702.34a](https://yawgatog.com/resources/magic-rules/#R70234a)): "'Flashback
/// [cost]' means 'You may cast this card from your graveyard if the resulting spell is an
/// instant or sorcery spell by paying [cost] rather than paying its mana cost' and 'If the
/// flashback cost was paid, exile this card instead of putting it anywhere else any time
/// it would leave the stack.'" Harmonize (see CR 702.180a) is offered as the harmonize a face
/// prints is, with the mana cost for its cost ([`start::harmonized`]). Only its owner can cast
/// it from their graveyard, so `player` is its owner, or for a card in a shared graveyard,
/// which is each player's, the player the effect is for.
pub fn grant<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &Resolution<'_, L>,
    object: ObjectRef<L>,
    player: Seat,
    keyword: GraveyardKeyword,
) -> Result<(), Full> {
    let terms = match keyword {
        GraveyardKeyword::Flashback(cost) => terms(game.table, player, cost),
        GraveyardKeyword::Harmonize => Permission {
            status: PermitStatus::Harmonized,
            ..Permission::new(player)
        },
    };
    permit::permit(game, resolution, object, terms, Duration::EndOfTurn)
}

/// The terms on which `player` may cast a card with flashback of `cost`. A cost that is the card's
/// mana cost changes nothing about what is paid, and one of generic mana replaces the mana cost
/// with that much ([`Permission::free`] and [`Permission::increase`]). One with colored mana is a
/// cost of the game's card table, which the permission names by its number, so the cost ends
/// when the permission does.
fn terms(t: &GameTable, player: Seat, cost: FlashbackCost) -> Permission {
    let (free, increase, status) = match cost {
        FlashbackCost::ItsManaCost => (false, 0, PermitStatus::None),
        FlashbackCost::Generic(n) => (true, n, PermitStatus::None),
        FlashbackCost::Mana(cost) => {
            let place = (t.keyed_grants().flashback(cost))
                .expect("the card table numbers each flashback cost its cards give");
            (false, 0, PermitStatus::FlashbackFor(place))
        }
    };
    Permission {
        increase,
        status,
        free: Free::every(free),
        replacement: Some(CastReplacement::Flashback),
        ..Permission::new(player)
    }
}

/// The permission to cast the card in `slot` as `face` that a flashback a static ability grants
/// it gives `player` now ([`vellum_card::Modification::GrantFlashback`]), as Iroh, Grand Lotus
/// gives the instant and sorcery cards in its controller's graveyard during their turn
/// ([CR 702.34a](https://yawgatog.com/resources/magic-rules/#R70234a)): "'Flashback [cost]' means
/// 'You may cast this card from your graveyard if the resulting spell is an instant or sorcery
/// spell by paying [cost] rather than paying its mana cost'". It is read as the permission
/// [`grant`] starts is, so everything that asks how a card may be cast treats the two alike: a
/// flashback cost has the same terms from either. A card two effects give flashback has the last one's.
/// A cost with colored mana is passed over, as a way of its own to cast the card ([`numbers`]).
///
/// Out of line: only a game with an effect that reaches cards off the battlefield asks.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face the card would be cast as, whose types say if the spell may be cast"
)]
pub(crate) fn granted<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: FaceIx,
) -> Option<Permitted<L>> {
    let (terms, source, _) = granted_by(s, t, player, slot, &|cost| !has_colored(cost))?;
    let def = s.card_def(t, slot)?;
    if usize::from(face.get()) >= def.faces.len()
        || !def.face(face).is_instant_or_sorcery()
        || !has_cost(s, t, slot, face, terms)
    {
        return None;
    }
    Some(Permitted {
        card: s.object_ref(slot),
        terms,
        duration: Duration::Indefinite,
        source,
    })
}

/// Whether `terms` name a cost that can be paid for the card in `slot` cast as `face`: any terms
/// but flashback for the mana cost of a face that has none (see [CR 118.6]): "Some objects have no
/// mana cost. This represents an unpayable cost." Flashback {0} is a cost of its own, which can.
///
/// [CR 118.6]: https://yawgatog.com/resources/magic-rules/#R1186
#[allow(
    clippy::disallowed_methods,
    reason = "reads whether the face the card would be cast as prints a mana cost"
)]
pub(crate) fn has_cost<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    face: FaceIx,
    terms: Permission,
) -> bool {
    terms.is_free()
        || !terms.is_flashback()
        || s.card_def(t, slot).is_none_or(|def| {
            usize::from(face.get()) >= def.faces.len() || def.face(face).has_mana_cost
        })
}

/// The flashback cost a static ability gives the card in `slot`, which `player` may cast for
/// it now, or none: one that is paid under a permission ([`granted`]), or else one with colored
/// mana ([`numbers`]). A card in a graveyard has only its front face's
/// characteristics (see CR 712.6a), so a front face that is no instant or sorcery gives none.
#[allow(
    clippy::disallowed_methods,
    reason = "a card in a graveyard has only its front face's characteristics"
)]
pub fn granted_cost<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> Option<FlashbackCost> {
    let colored = granted(s, t, player, slot, FaceIx::FRONT).is_none();
    if colored
        && !(t.can(Capability::GivesFlashbackForMana)
            && s.card_def(t, slot)?.front().is_instant_or_sorcery())
    {
        return None;
    }
    let accepts = |cost| has_colored(cost) == colored;
    granted_by(s, t, player, slot, &accepts).map(|(_, _, cost)| cost)
}

/// Whether `cost` is one of the game's card table, which a cast names by its number ([`numbers`]).
fn has_colored(cost: FlashbackCost) -> bool {
    matches!(cost, FlashbackCost::Mana(_))
}

/// The flashback costs with colored mana that effects give the card in `slot` and `player` may
/// cast it for now ([`FlashbackCost::Mana`]): bit `n` is the cost numbered `n` among the game's
/// [`vellum_card::KeyedGrants`]. Each is a way of its own to cast the card, so a card with several
/// flashback costs may be cast for any of them (see [CR 118.9a]): "Only one alternative cost can be
/// applied to any one spell as it's being cast." Only a game with
/// [`Capability::GivesFlashbackForMana`] looks for any.
///
/// [CR 118.9a]: https://yawgatog.com/resources/magic-rules/#R1189a
#[inline]
pub(crate) fn numbers<L: Layout>(s: &State<L>, t: &GameTable, player: Seat, slot: L::Slot) -> u8 {
    if t.can(Capability::GivesFlashbackForMana) {
        given_numbers(s, t, player, slot)
    } else {
        0
    }
}

/// [`numbers`] in a game whose cards give such a cost.
#[cold]
#[inline(never)]
fn given_numbers<L: Layout>(s: &State<L>, t: &GameTable, player: Seat, slot: L::Slot) -> u8 {
    let resolved = (s.cast_permissions())
        .filter(|p| p.card.slot == slot && rule_change::may_use(s, t, player, p))
        .fold(0, |numbers, p| {
            if let PermitStatus::FlashbackFor(place) = p.terms.status {
                numbers | 1 << place.number()
            } else {
                numbers
            }
        });
    let standing =
        |given: FlashbackCost| granted_by(s, t, player, slot, &|cost| cost == given).is_some();
    (t.keyed_grants().iter())
        .filter(|(_, grant)| *grant == KeyedGrant::flashback(grant.cost))
        .filter(|(_, grant)| standing(FlashbackCost::Mana(grant.cost)))
        .fold(resolved, |numbers, (number, _)| numbers | 1 << number)
}

/// The terms on which a static ability lets `player` cast the card in `slot` for a flashback cost
/// that `accepts`, the card whose ability grants them, and that cost.
fn granted_by<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    accepts: &dyn Fn(FlashbackCost) -> bool,
) -> Option<(Permission, L::Card, FlashbackCost)> {
    if !s.reaches_elsewhere() || !rule_change::plays_as_held(s, t, player, slot) {
        return None;
    }
    let card = s.card_in(s.object_ref(slot), Graveyard)?;
    let (reach, cost) = s.flashback_from(t, card, accepts)?;
    Some((
        terms(t, player, cost),
        s.definition(reach.source).record(t).0,
        cost,
    ))
}

/// Notes that the static ability that gives the card in `slot` flashback did what it says, as
/// the card is cast under `permission` for it, or `for_mana` for a cost with colored mana
/// ([`crate::coverage`]).
#[allow(
    clippy::disallowed_methods,
    reason = "marks the flashback ability covered, by its place on the granting permanent's face"
)]
pub(crate) fn hit_granted<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    permission: Option<Permitted<L>>,
    for_mana: bool,
) {
    if (for_mana || permission.is_some_and(|p| p.terms.is_flashback()))
        && let Some(card) = s.card_in(s.object_ref(slot), Graveyard)
        && let Some((reach, _)) = s.flashback_from(t, card, &|cost| has_colored(cost) == for_mana)
    {
        let face = s.definition(reach.source).face(t);
        crate::coverage::hit(&face.abilities[usize::from(reach.ability)]);
    }
}

/// Starts on `spell`, just cast for a flashback cost printed on its card, or one with colored mana
/// that an effect gave it ([`vellum_card::CastingOption::Flashback`]), the replacement that exiles it as it leaves
/// the stack ([CR 702.34a](https://yawgatog.com/resources/magic-rules/#R70234a)): "If the
/// flashback cost was paid, exile this card instead of putting it anywhere else any time it
/// would leave the stack." `card` is the spell's card, the source of the replacement, which
/// ends with the spell. Flashback an effect grants for another cost starts the same replacement
/// from its permission instead.
#[cold]
#[inline(never)]
pub(crate) fn begin_paid<L: Layout>(
    s: &mut State<L>,
    spell: Spell<L>,
    card: L::Card,
) -> Result<(), Full> {
    let goes = Continuous::Move(spell.into(), MoveReplacement::Flashback);
    s.start_effect(card, goes, Duration::Indefinite)
}

/// Whether the spell was cast for a flashback cost: the replacement that paying one starts
/// is on it ([CR 702.34a](https://yawgatog.com/resources/magic-rules/#R70234a): "If the
/// flashback cost was paid, exile this card instead of putting it anywhere else any time it
/// would leave the stack.").
pub fn paid<L: Layout>(s: &State<L>, spell: ObjectRef<L>) -> bool {
    s.move_replacements(spell)
        .any(|r| r == MoveReplacement::Flashback)
}

/// Whether an effect currently gives the card in `slot` flashback: a resolved permission
/// ([`grant`]) or a static ability reaching into its graveyard ([`State::flashback_from`]).
/// Used both when checking whether restricted mana may pay for a spell before it is cast and
/// at cast time to remember that the card had flashback once it moves to the stack.
#[cold]
#[inline(never)]
pub(crate) fn granted_to<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    s.cast_permissions()
        .any(|p| p.card.slot == slot && p.terms.is_flashback())
        || (s.reaches_elsewhere()
            && s.card_in(s.object_ref(slot), Graveyard)
                .is_some_and(|card| s.flashback_from(t, card, &|_| true).is_some()))
}

/// [`Effect::GainGraveyardCast`](vellum_card::Effect::GainGraveyardCast): "[Cards] gain
/// [flashback or harmonize] until end of turn. The [keyword] cost is equal to its mana cost", or
/// "gains flashback {2}{R}{G} until end of turn":
/// [`grant`], each card for its owner, who alone can cast it from their graveyard. A card in a
/// shared graveyard has no owner and is in each player's graveyard, so it is granted to the
/// effect's controller, who cast the spell or controls the ability that grants it. The
/// outcome is the cards.
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    cards: Objects,
    keyword: GraveyardKeyword,
) -> Result<Outcome<L>, Full> {
    let cards = run.scene().objects(cards);
    for &slot in run.in_game_order(cards)?.iter() {
        let taker = run.taker();
        let s = run.state();
        let player = s.object(slot).owner().unwrap_or(taker);
        let card = s.object_ref(slot);
        let (game, resolution) = run.resolving();
        grant(game, resolution, card, player, keyword)?;
    }
    Ok(Outcome::acted_on(run.state(), cards))
}
