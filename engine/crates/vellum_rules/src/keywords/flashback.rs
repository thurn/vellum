//! Flashback (see [CR 702.34](https://yawgatog.com/resources/magic-rules/#R70234)).
//!
//! Implements: CR 702.34a

use vellum_card::{FaceIx, FlashbackCost, GraveyardKeyword, Objects, PermitStatus};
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
use crate::table::GameTable;

/// The card in `object`'s slot gains `keyword` until end of turn, for `player`, its cost the
/// card's mana cost or the generic mana the keyword names. Flashback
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
        GraveyardKeyword::Flashback(cost) => terms(player, cost),
        GraveyardKeyword::Harmonize => Permission {
            status: PermitStatus::Harmonized,
            ..Permission::new(player)
        },
    };
    permit::permit(game, resolution, object, terms, Duration::EndOfTurn)
}

/// The terms on which `player` may cast a card with flashback of `cost`. A cost that is the card's
/// mana cost changes nothing about what is paid, and one of generic mana replaces the mana cost
/// with that much ([`Permission::free`] and [`Permission::increase`]).
fn terms(player: Seat, cost: FlashbackCost) -> Permission {
    let (free, increase) = match cost {
        FlashbackCost::ItsManaCost => (false, 0),
        FlashbackCost::Generic(n) => (true, n),
    };
    Permission {
        increase,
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
/// flashback cost has the same terms from either. A card two effects give flashback has the first one's.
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
    let (terms, source, _) = granted_by(s, t, player, slot)?;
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
/// it now, or none ([`granted`]). A card in a graveyard has only its front face's
/// characteristics (see CR 712.6a), so a front face that is no instant or sorcery gives none.
pub fn granted_cost<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> Option<FlashbackCost> {
    granted(s, t, player, slot, FaceIx::FRONT)?;
    granted_by(s, t, player, slot).map(|(_, _, cost)| cost)
}

/// The terms of [`granted`], the card whose ability grants them, and the flashback cost.
fn granted_by<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> Option<(Permission, L::Card, FlashbackCost)> {
    if !s.reaches_elsewhere() || !rule_change::plays_as_held(s, t, player, slot) {
        return None;
    }
    let card = s.card_in(s.object_ref(slot), Graveyard)?;
    let (reach, cost) = s.flashback_from(t, card)?;
    Some((
        terms(player, cost),
        s.definition(reach.source).record(t).0,
        cost,
    ))
}

/// Notes that the static ability that gives the card in `slot` flashback did what it says, as
/// the card is cast under `permission` for it ([`crate::coverage`]).
#[allow(
    clippy::disallowed_methods,
    reason = "marks the flashback ability covered, by its place on the granting permanent's face"
)]
pub(crate) fn hit_granted<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    permission: Option<Permitted<L>>,
) {
    if permission.is_some_and(|p| p.terms.is_flashback())
        && let Some(card) = s.card_in(s.object_ref(slot), Graveyard)
        && let Some((reach, _)) = s.flashback_from(t, card)
    {
        let face = s.definition(reach.source).face(t);
        crate::coverage::hit(&face.abilities[usize::from(reach.ability)]);
    }
}

/// Starts on `spell`, just cast for a flashback cost printed on its card
/// ([`vellum_card::CastingOption::Flashback`]), the replacement that exiles it as it leaves
/// the stack ([CR 702.34a](https://yawgatog.com/resources/magic-rules/#R70234a)): "If the
/// flashback cost was paid, exile this card instead of putting it anywhere else any time it
/// would leave the stack." `card` is the spell's card, the source of the replacement, which
/// ends with the spell. Flashback an effect grants starts the same replacement from its
/// permission instead.
#[cold]
#[inline(never)]
pub(crate) fn begin_printed<L: Layout>(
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

/// [`Effect::GainGraveyardCast`](vellum_card::Effect::GainGraveyardCast): "[Cards] gain
/// [flashback or harmonize] until end of turn. The [keyword] cost is equal to its mana cost", or
/// "gains flashback {0} until end of turn":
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
