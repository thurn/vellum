//! Craft's materials ([`CostPart::Materials`]): objects chosen from among the permanents the
//! player controls and the cards in their graveyard together, exiled at once, and linked to the
//! craft card.
//!
//! Implements: CR 702.167a, CR 702.167b, CR 702.167c
//!
//! [CR 702.167a](https://yawgatog.com/resources/magic-rules/#R702167a): "It means “[Cost],
//! Exile this permanent, Exile [materials] from among permanents you control and/or cards in
//! your graveyard: Return this card to the battlefield transformed under its owner’s control.
//! Activate only as a sorcery.”"
//! [CR 702.167b](https://yawgatog.com/resources/magic-rules/#R702167b): "If an object in the
//! [materials] of a craft ability is described using only a card type or subtype without the
//! word “card,” it refers to either a permanent on the battlefield that is that type or subtype
//! or a card in a graveyard that is that type or subtype."
//! [CR 702.167c](https://yawgatog.com/resources/magic-rules/#R702167c): "This refers to cards
//! in exile that were exiled to pay the activation cost of the craft ability that put this
//! permanent onto the battlefield."

use crate::bitboard::Bitboard;
use crate::card::{Chosen, CostAction, CostPart, Measure, Words};
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::replacement::event::{Reason, Sink};
use crate::state::{ObjectRef, State, Zone};
use crate::table::GameTable;
use vellum_kernel::memos::{LinkKind, Memo};

use super::eligibility::candidates_through;
use super::{CastStep, Pending};

/// Whether `part` is craft's materials.
pub(super) fn is_materials(part: Option<&CostPart>) -> bool {
    matches!(part, Some(CostPart::Materials(_)))
}

/// The objects `player` may exile as materials: the cards in their graveyard and the
/// permanents they control that `chosen`'s filter accepts, never `itself`, the craft
/// permanent.
pub(super) fn candidates<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    itself: L::Slot,
    chosen: &Chosen,
    words: Words,
) -> Bitboard<L::Slot> {
    let in_graveyard = Chosen {
        zone: Zone::Graveyard,
        ..*chosen
    };
    let on_battlefield = Chosen {
        zone: Zone::Battlefield,
        ..*chosen
    };
    let exile = CostAction::Exile;
    candidates_through(s, t, player, itself, exile, &in_graveyard, words)
        | candidates_through(s, t, player, itself, exile, &on_battlefield, words)
}

/// Whether the choice open in `s` is of craft's materials, whose candidates may lie on the
/// battlefield and in the graveyard at once (see CR 702.167a).
#[must_use]
pub fn choosing_materials<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    let Pending::Casting(c) = s.pending() else {
        return false;
    };
    let CastStep::Objects(paying) = c.step else {
        return false;
    };
    is_materials(super::part_at(t, super::top(s), paying.part))
}

/// Whether `player` has the materials a craft ability of the object in `itself` needs
/// (see [CR 118.3](https://yawgatog.com/resources/magic-rules/#R1183)): "A player can't pay a
/// cost without having the necessary resources to pay it fully."
pub(crate) fn materials_payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    itself: L::Slot,
    chosen: &Chosen,
    words: Words,
) -> bool {
    let (Measure::Count(n) | Measure::AtLeast(n)) = chosen.measure else {
        unreachable!("the card table refuses materials of another measure");
    };
    s.count_objects(candidates(s, t, player, itself, chosen, words)) >= u64::from(n)
}

/// Exiles the materials chosen, all at once, and links each card that is then in exile to
/// `source`, the craft permanent as it was when its ability was activated. A token chosen
/// ceases to exist in exile (see CR 111.7), so nothing refers to it.
pub(super) fn pay<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    source: ObjectRef<L>,
    objects: Bitboard<L::Slot>,
) -> Result<(), Full> {
    let mut game = Game::new(s, t, sink);
    crate::zones::move_all_by(&mut game, player, objects, Zone::Exile, Reason::Exile)?;
    let exiled = objects & s.in_zone(Zone::Exile);
    link(s, t, source, exiled)?;
    for &slot in s.in_game_order(t, exiled)?.iter() {
        s.remember(slot, Memo::CraftMaterial)?;
    }
    Ok(())
}

/// Links `cards`, which the cost of the activated ability on top of the stack has just exiled, to
/// the ability's source as it is now, where the source's face reads the cards exiled with it:
/// "Collect evidence 6: This Vehicle becomes an artifact creature until end of turn" beside "you
/// may cast an instant or sorcery spell from among cards exiled with it" (see [CR 607.2a]): "If an
/// object has an activated or triggered ability printed on it that instructs a player to exile one
/// or more cards and an ability printed on it that refers either to “the exiled cards” or to cards
/// “exiled with [this object],” these abilities are linked." Any other ability links nothing.
///
/// [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads whether the abilities printed on the source are linked"
)]
pub(in crate::casting) fn link_activation<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    cards: Bitboard<L::Slot>,
) -> Result<(), Full> {
    let entry = super::top(s);
    let Some(source) = entry.source() else {
        return Ok(());
    };
    let printed = matches!(
        entry.item,
        crate::state::StackItem::Activated { of, .. }
            if matches!(of.ability, vellum_card::FaceAbility::Own(_))
    );
    if !printed || !s.is_current(source) || !s.copiable(source.slot).face(t).reads_exiled_with() {
        return Ok(());
    }
    let exiled = cards & s.in_zone(Zone::Exile);
    crate::objects::linked::link(
        &mut Game::new(s, t, sink),
        exiled,
        source,
        LinkKind::ExiledWith,
    )
}

/// Links each of `cards`, now in exile, to `source` (see CR 702.167c): the materials, and the
/// craft card itself, exiled by its own cost. The link names the permanent as it was, which
/// is no longer current, so the ability's effect finds the card in exile (see
/// [CR 400.7j](https://yawgatog.com/resources/magic-rules/#R4007j)): "If the cost of a spell or
/// ability causes an object to move to a public zone, that spell or ability’s effects can find
/// that object."
pub(super) fn link<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    source: ObjectRef<L>,
    cards: Bitboard<L::Slot>,
) -> Result<(), Full> {
    let memo = Memo::linked(LinkKind::ExiledWith, source);
    for &slot in s.in_game_order(t, cards)?.iter() {
        s.remember(slot, memo)?;
    }
    Ok(())
}
