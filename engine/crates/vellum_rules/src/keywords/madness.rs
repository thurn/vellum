//! Madness ([CR 702.35]): a discarded card exiled instead, which its owner may then cast for
//! its madness cost.
//!
//! [CR 702.35]: https://yawgatog.com/resources/magic-rules/#R70235
//!
//! A card with madness lists its discard as [`Ability::madness`], a replacement that works in
//! the hand, and its cost as [`CastingOption::Madness`], which supplies the triggered ability
//! [`MADNESS_CAST`]. A discard of the card moves it to exile rather than to the graveyard
//! ([`into_exile`]), and is still a discard, so "whenever a player discards a card" sees it.
//! Once the batch has moved, the trigger waits for the next time a player would receive
//! priority ([`trigger`]). As it resolves its owner is asked whether to cast the card for its
//! madness cost ([`whether`]), and the cast is offered only for that cost
//! (`casting::costs::only_sets`); a card that is not cast is put into its owner's graveyard.
//!
//! The discard reads the face of each card it moves only in a game with an option that
//! supplies a triggered ability ([`Capability::CastResolutionTriggers`]), so a game with no
//! card with madness, dash, warp or casualty pays nothing for it.
//!
//! A rule change may give some cards madness, for their mana cost ([`Governed::GrantMadness`]).
//! Which madness exiles a card is settled as it is discarded ([`Madness`]), and the ability that
//! then triggers says which it was ([`GIVEN_MADNESS_CAST`]), so the card may still be cast for
//! that cost once the permanent that gave it madness has left.
//!
//! Implements: CR 702.35
//!
//! [`Ability::madness`]: vellum_card::Ability::madness
//! [`CastingOption::Madness`]: vellum_card::CastingOption::Madness

use vellum_card::{
    CastingIx, CastingOption, FaceIx, GIVEN_MADNESS_CAST, Governed, MADNESS_CAST, Prompt, Purpose,
    Words,
};
use vellum_kernel::Number as _;
use vellum_kernel::filter::Evaluate as _;

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::continuous::rule_change;
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::replacement;
use crate::replacement::event::{Reason, Sink};
use crate::resolution::Resolution;
use crate::stack::trigger;
use crate::state::{
    AbilityRef, PendingTrigger, RuleKind, State, TriggerInfo, TriggeredAbility, Zone, ZoneKey,
};
use crate::table::{Capability, GameTable};

/// Which madness ability a discarded card is exiled by, and may then be cast for the cost of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Madness {
    /// The one its face lists.
    Printed,
    /// The one a rule change gives it ([`Governed::GrantMadness`]), for its mana cost.
    Given,
}

/// The madness that exiles the card in `slot`, moving from `from` to `to` for `reason`, if it is a
/// card with madness being discarded ([CR 702.35a]): "If a player would discard this card, that
/// player discards it, but exiles it instead of putting it into their graveyard". It is applied
/// before the other replacements of the move, as its owner may choose (see CR 616.1): once the
/// card is going to exile, an effect that would exile it instead of putting it into a graveyard
/// no longer applies, and it has the same result.
///
/// [CR 702.35a]: https://yawgatog.com/resources/magic-rules/#R70235a
///
/// # Errors
///
/// Returns [`Full`] at a capacity limit, or where the run stops for the owner's choice of two.
#[inline]
pub(crate) fn into_exile<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    from: Zone,
    to: Zone,
    reason: Reason,
) -> Result<Option<Madness>, Full> {
    if !t.can(Capability::CastResolutionTriggers)
        || !matches!(reason, Reason::Discard | Reason::RandomDiscard)
        || from != Zone::Hand
        || to != Zone::Graveyard
    {
        return Ok(None);
    }
    let printed = option(s, t, slot);
    if s.is_given_madness(t, slot) {
        return given_or(s, t, sink, slot, printed).map(Some);
    }
    Ok(printed.map(|_| Madness::Printed))
}

/// Whether the madness that the face of the card in `slot` lists at `printed` has another cost than
/// one that a rule change gives it, the card's mana cost.
#[allow(
    clippy::disallowed_methods,
    reason = "a card in a hand has the casting options of its printed face"
)]
fn costs_differ<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot, printed: CastingIx) -> bool {
    let face = s.copiable(slot).face(t);
    !face.has_mana_cost || face.casting[printed.index()].cost() != face.cost
}

/// Whether the discard of some card in `player`'s hand would ask which of two madness abilities
/// exiles it ([`given_or`]). A payment or the cleanup step that may discard one then runs where it
/// can stop for the answer (`engine::mana_action`), as every resolution of such a game does. Only a
/// game with a card that gives madness reads the hand.
#[inline]
pub(crate) fn discard_may_ask<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    !t.rules_of(RuleKind::GrantMadness).is_empty() && holds_two(s, t, player)
}

/// [`discard_may_ask`] in a game with a card that gives madness, out of line.
#[cold]
#[inline(never)]
fn holds_two<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    s.zone(ZoneKey::Of(player, Zone::Hand)).any(|slot| {
        listed(s, t, slot).is_some_and(|(printed, _)| costs_differ(s, t, slot, printed))
            && s.is_given_madness(t, slot)
    })
}

/// Which madness exiles the card in `slot`, to which a rule change gives one: that one, or the one
/// its face lists at `printed`. Each replaces the same discard, so the card's owner chooses
/// (see [CR 616.1]): "If two or more replacement and/or prevention effects are attempting to modify the
/// way an event affects an object or player, the affected object's controller (or its owner if it
/// has no controller) or the affected player chooses one to apply". The choice shows the card for
/// its own and the permanent that gives the other. Two of the same cost are one choice.
///
/// [CR 616.1]: https://yawgatog.com/resources/magic-rules/#R6161
#[cold]
#[inline(never)]
fn given_or<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    printed: Option<CastingIx>,
) -> Result<Madness, Full> {
    let (Some(printed), Some(owner)) = (printed, s.object(slot).owner()) else {
        return Ok(Madness::Given);
    };
    if !costs_differ(s, t, slot, printed) {
        return Ok(Madness::Printed);
    }
    let giver = rule_change::makers(s, t, RuleKind::GrantMadness).find(|&(_, id, controller)| {
        controller == owner
            && matches!(t.rule(id).what, Governed::GrantMadness(cards)
                if cards.matches(s, t, slot, owner, &Words::NONE))
    });
    let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
    options.push(Opt::Object(slot))?;
    options.push(Opt::Object(giver.map_or(slot, |(giver, ..)| giver)))?;
    let question = Decision::options(
        owner,
        DecisionKind::ChooseObject,
        options,
        Prompt::new(Purpose::Replace),
    );
    Ok(match replacement::answer(s, sink, &question)?.as_index() {
        Some(1) => Madness::Given,
        _ => Madness::Printed,
    })
}

/// The index of the madness option of the card in `slot`, if its face has madness's discard
/// ([`vellum_card::Ability::madness`]) and a madness cost. A card in a hand has its printed
/// characteristics, and one in exile kept them.
#[cold]
#[inline(never)]
fn option<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> Option<CastingIx> {
    let (index, ability) = listed(s, t, slot)?;
    crate::coverage::hit(ability);
    Some(index)
}

/// [`option`] with the discard ability beside it, for a question that does not use the ability.
#[allow(
    clippy::disallowed_methods,
    reason = "a card in a hand or in exile has the abilities of its printed face"
)]
fn listed<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> Option<(CastingIx, &'static vellum_card::Ability)> {
    s.card_def(t, slot)?;
    let face = s.copiable(slot).face(t);
    let ability = face.abilities.iter().find(|a| a.is_madness())?;
    let index = (face.casting.iter()).position(|o| {
        matches!(
            o,
            CastingOption::Madness(_) | CastingOption::MadnessPaying { .. }
        )
    })?;
    Some((CastingIx::new(u8::try_from(index).ok()?), ability))
}

/// Has madness's triggered ability trigger for the card in `slot`, which a discard has just
/// exiled ([`into_exile`]), by the madness a rule change gave it if `given` ([CR 702.35a]): "When this card is exiled this way, its owner may
/// cast it by paying [cost] rather than paying its mana cost." Its owner controls it, and it
/// waits with the other triggered abilities until a player would receive priority (see
/// CR 603.3).
///
/// [CR 702.35a]: https://yawgatog.com/resources/magic-rules/#R70235a
#[cold]
#[inline(never)]
pub(crate) fn trigger<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    slot: L::Slot,
    given: bool,
) -> Result<(), Full> {
    let ability = if given {
        Some(TriggeredAbility::given_madness())
    } else {
        option(s, t, slot).map(TriggeredAbility::from_casting)
    };
    let (Some(ability), Some(owner)) = (ability, s.object(slot).owner()) else {
        return Ok(());
    };
    let (card, face) = s.definition(slot).record(t);
    let object = s.object_ref(slot);
    let pending = PendingTrigger {
        of: AbilityRef {
            source: Some(object),
            card,
            face,
            ability,
            controller: owner.into(),
        },
        info: TriggerInfo::new(Some(object), owner, L::Count::ZERO),
        words: None,
        batch: Default::default(),
    };
    trigger::enqueue(s, t, pending)
}

/// Asks `player` whether to cast one of `cards` for its madness cost, as madness's triggered
/// ability resolves ([CR 702.35a]): "its owner may cast it by paying [cost] rather than paying
/// its mana cost. If that player doesn't, they put this card into their graveyard." It is a
/// yes or no ([`Purpose::Madness`]), asked only when a cast is payable now; a yes leaves
/// `options` with only the casts, so the offer that follows always casts the card. Returns
/// whether to cast it.
///
/// [CR 702.35a]: https://yawgatog.com/resources/magic-rules/#R70235a
///
/// # Errors
///
/// Returns [`Stop::Pause`] for an unanswered choice and [`Stop::Full`] at a capacity limit.
#[cold]
#[inline(never)]
pub(crate) fn whether<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    options: &mut L::Queue<Opt<L>, OPTIONS>,
    player: Seat,
    cards: Bitboard<L::Slot>,
    madness: Madness,
) -> Result<bool, Stop> {
    // The madness cost a rule change gives is the mana cost of the card, which is that of its
    // front face, and each cast reads the cost of its own face.
    options.retain(|option| {
        matches!(option, Opt::Cast { how, .. }
            if madness == Madness::Printed || how.face() == FaceIx::FRONT)
    });
    if options.is_empty() {
        return Ok(false);
    }
    let mut answers = <L::Queue<Opt<L>, OPTIONS>>::default();
    answers.push(Opt::Yes)?;
    answers.push(Opt::No)?;
    let question = Decision::options(
        player,
        DecisionKind::YesNo,
        answers,
        Prompt::new(Purpose::Madness),
    )
    .about(cards);
    let choice = resolution.answer_cast_step(game, &question)?;
    Ok(question.candidates.option(choice) == Some(Opt::Yes))
}

/// Has the one card in `cards`, if it is in a graveyard, remember that `player` discarded it this turn, once
/// the resolving `ability` is madness's and put it there instead of casting it ([CR 702.35c]):
/// "After resolving a madness triggered ability, if the exiled card wasn't cast and was moved to a
/// public zone, effects referencing the discarded card can find that card." The discard itself
/// noted nothing, as the card went to exile. The ability resolves on the turn of the discard, since
/// no turn ends with it on the stack. Only a game with [`Capability::Mayhem`] writes anything.
///
/// [CR 702.35c]: https://yawgatog.com/resources/magic-rules/#R70235c
///
/// # Errors
///
/// [`Full`] if the memo store has no room.
#[inline]
pub(crate) fn remember_uncast<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    ability: &vellum_card::Ability,
    player: Seat,
    cards: Bitboard<L::Slot>,
) -> Result<(), Full> {
    if t.can(Capability::Mayhem)
        && cast_by(ability).is_some()
        && let Some(slot) = s.unstacked(cards).sole()
        && s.object(slot).zone() == Zone::Graveyard
    {
        s.remember_discarded(slot, player)?;
    }
    Ok(())
}

/// The madness whose triggered ability `ability` is ([`MADNESS_CAST`], [`GIVEN_MADNESS_CAST`]), if
/// it is one's.
#[inline]
pub(crate) fn cast_by(ability: &vellum_card::Ability) -> Option<Madness> {
    if std::ptr::eq(ability, &raw const MADNESS_CAST) {
        Some(Madness::Printed)
    } else if std::ptr::eq(ability, &raw const GIVEN_MADNESS_CAST) {
        Some(Madness::Given)
    } else {
        None
    }
}
