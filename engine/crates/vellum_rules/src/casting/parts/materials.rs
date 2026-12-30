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
use crate::card::{Chosen, CostAction, CostPart, Filter, Measure, Words};
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::objects::linked;
use crate::replacement::event::{EventKind, Reason, Sink};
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
    is_materials(super::part_at(s, t, super::top(s), paying.part))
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
    if let Measure::EachOf(kinds) = chosen.measure {
        let kinds = Kinds::of(s, t, player, itself, chosen, kinds, words);
        return kinds.completable(s, Bitboard::EMPTY);
    }
    let able = candidates(s, t, player, itself, chosen, words);
    if let Measure::SharedCardType(n) = chosen.measure {
        return super::shared_card_type::payable(s, t, able, n);
    }
    let (Measure::Count(n) | Measure::AtLeast(n)) = chosen.measure else {
        unreachable!("the card table refuses materials of another measure");
    };
    s.count_objects(able) >= u64::from(n)
}

/// The objects that may stand for each kind of materials that are one of each of several kinds
/// ([`Measure::EachOf`]): "a Dinosaur, a Merfolk, a Pirate, and a Vampire".
pub(super) struct Kinds<L: Layout> {
    /// The objects that each kind's filter accepts, those already picked among them. The places
    /// past `count` are empty.
    accepted: [Bitboard<L::Slot>; Measure::MOST_OF_EACH],
    count: usize,
}

impl<L: Layout> Kinds<L> {
    /// Which objects are of each of `kinds`, where `of` finds those one filter accepts.
    fn each(kinds: &'static [Filter], of: &dyn Fn(Filter) -> Bitboard<L::Slot>) -> Self {
        let mut accepted = [Bitboard::EMPTY; Measure::MOST_OF_EACH];
        for (place, &filter) in accepted.iter_mut().zip(kinds) {
            *place = of(filter);
        }
        Kinds {
            accepted,
            count: kinds.len().min(Measure::MOST_OF_EACH),
        }
    }

    /// Which of the permanents `player` may take as `chosen`, a part that does `action` to one of
    /// each of `kinds`, are of each kind: "Sacrifice a Swamp and a Forest". A permanent whose
    /// types two of the filters accept stands for either, and for one of them.
    #[cold]
    #[inline(never)]
    #[allow(
        clippy::too_many_arguments,
        reason = "the part, its kinds and who pays"
    )]
    pub(super) fn of_permanents(
        s: &State<L>,
        t: &GameTable,
        player: Seat,
        itself: L::Slot,
        action: CostAction,
        chosen: &Chosen,
        kinds: &'static [Filter],
        words: Words,
    ) -> Self {
        Self::each(kinds, &|filter| {
            let chosen = Chosen { filter, ..*chosen };
            candidates_through(s, t, player, itself, action, &chosen, words)
        })
    }

    /// Which of the objects `player` may exile as `chosen` ([`candidates`]) are of each of
    /// `kinds`.
    pub(super) fn of(
        s: &State<L>,
        t: &GameTable,
        player: Seat,
        itself: L::Slot,
        chosen: &Chosen,
        kinds: &'static [Filter],
        words: Words,
    ) -> Self {
        Self::each(kinds, &|filter| {
            let chosen = Chosen { filter, ..*chosen };
            candidates(s, t, player, itself, &chosen, words)
        })
    }

    /// Whether every kind can have an object of its own, all of `picked` among them (see
    /// [CR 601.2h]): "Partial payments are not allowed. Unpayable costs can't be paid."
    ///
    /// Both halves are Hall's condition, asked of every set of the kinds. As many objects as the
    /// set has kinds are of one of those kinds, so all the kinds can be filled; and no more
    /// objects of `picked` than that are of those kinds alone, so all of `picked` have a place.
    /// Where some choice does the first and some choice the second, one choice does both
    /// (the Mendelsohn-Dulmage theorem). A stack of tokens counts as all of them for the first,
    /// and in `picked` each slot is one object, a token taken from its stack.
    ///
    /// [CR 601.2h]: https://yawgatog.com/resources/magic-rules/#R6012h
    pub(super) fn completable(&self, s: &State<L>, picked: Bitboard<L::Slot>) -> bool {
        (1_u32..1 << self.count).all(|set| {
            let (mut within, mut outside) = (Bitboard::EMPTY, Bitboard::EMPTY);
            for (i, &accepted) in self.accepted[..self.count].iter().enumerate() {
                if set & (1 << i) == 0 {
                    outside |= accepted;
                } else {
                    within |= accepted;
                }
            }
            let kinds = set.count_ones();
            s.count_objects(within) >= u64::from(kinds)
                && u64::from((picked & !outside).count()) <= u64::from(kinds)
        })
    }

    /// The objects of `able` after which, with `picked`, the rest of the kinds can still be
    /// filled.
    pub(super) fn leaving_the_rest(
        &self,
        s: &State<L>,
        picked: Bitboard<L::Slot>,
        able: Bitboard<L::Slot>,
    ) -> Bitboard<L::Slot> {
        able.filter(|slot| {
            let mut picked = picked;
            picked.insert(slot);
            self.completable(s, picked)
        })
    }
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
    if t.listens_anywhere().hears(EventKind::ExiledToCraft) {
        crate::stack::trigger::craft_materials(s, t, objects)?;
    }
    let found = s.with_piles(objects);
    let mut game = Game::new(s, t, sink);
    crate::zones::move_all_by(&mut game, player, objects, Zone::Exile, Reason::Exile)?;
    let exiled = game
        .state
        .only_cards(found & game.state.in_zone(Zone::Exile));
    linked::link(&mut game, exiled, source, LinkKind::ExiledWith)?;
    for &slot in s.in_game_order(t, exiled)?.iter() {
        s.remember(slot, Memo::CraftMaterial)?;
    }
    Ok(())
}

/// Links `cards`, which the cost of the activated ability on top of the stack has just exiled, to
/// the ability's source, where the face the ability is printed on reads the cards exiled with it.
/// The link names the permanent as it was activated, so it holds where the same cost has already
/// exiled that permanent, and the ability's effect or delayed trigger finds the cards:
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
    reason = "reads whether the abilities of the face activated are linked"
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
    // The faces of a double-faced card may be linked: "exiled with it" on the back face reads
    // what the front face's cost exiled.
    let def = t.def(entry.card());
    if !printed || !def.faces.iter().any(vellum_card::Face::reads_exiled_with) {
        return Ok(());
    }
    let exiled = cards & s.in_zone(Zone::Exile);
    linked::link(
        &mut Game::new(s, t, sink),
        exiled,
        source,
        LinkKind::ExiledWith,
    )
}
