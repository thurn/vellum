//! Pays cost parts that move their chosen objects and checks whether those moves supply
//! cards for later parts of the same payment.
//!
//! Implements: none. The rules for these parts are implemented in their own modules.

use vellum_kernel::UnsignedNumber as _;

use crate::bitboard::Bitboard;
use crate::card::{Castings, Cost, CostAction, CostPart, Face, Measure};
use crate::casting::cost_choice::parts_payable;
use crate::engine::interchangeable;
use crate::fixed::Full;
use crate::game::life;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::replacement::event::Sink;
use crate::state::{PayingObjects, StackEntry, StackItem, State, Zone};
use crate::table::GameTable;
use crate::zones::tokens::stack::one_apart;

use super::super::splice;
use super::graveyard::Share;
use super::{announced, graveyard_start, itself, pay_with_all, remember_cost_pick};

const INLINE_COST_PARTS: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) struct CostPartRef(&'static CostPart);

impl Default for CostPartRef {
    fn default() -> Self {
        // The compact queue exposes only entries that have been pushed.
        Self(&CostPart::Life(0))
    }
}

/// Whether `part` takes objects out of a hand or off the battlefield, and not into a hand.
fn uses_up_objects(part: &CostPart) -> bool {
    matches!(
        part,
        CostPart::Chosen(CostAction::Sacrifice | CostAction::Discard, _)
            | CostPart::BeholdAndExile(_)
    )
}

fn returns_to_hand(part: &CostPart) -> bool {
    matches!(
        part,
        CostPart::Chosen(CostAction::ReturnToHand | CostAction::BeamUp { .. }, _)
    )
}

/// Whether `part` is paid before any part that moves the objects its payer picks: it only chooses
/// objects, or takes the top cards of a graveyard as it is now.
fn comes_first(part: &CostPart) -> bool {
    matches!(
        part,
        CostPart::Choose(_)
            | CostPart::Behold(_)
            | CostPart::BeholdMany { .. }
            // The top cards are settled before another part takes or adds any.
            | CostPart::ExileTopOfGraveyard { .. }
    )
}

/// Whether `part` could be paid with cards that an earlier part of the same payment moved: cards
/// in a graveyard or a hand, or whatever is left for another part that moves objects.
fn takes_moved_cards(part: &CostPart) -> bool {
    supplies_cost_objects(part) || part.takes_from(Zone::Graveyard) || part.takes_from(Zone::Hand)
}

fn supplies_cost_objects(part: &CostPart) -> bool {
    returns_to_hand(part) || uses_up_objects(part)
}

pub(super) fn has_moving_parts<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    face: &Face,
    costs: Castings,
) -> bool {
    splice::cost_parts(s, t, slot, face, costs).any(supplies_cost_objects)
}

/// Choose what a part only chooses first, while every object is still where it is
/// ([`super::choose`], [`super::behold`]): the same Dragon may be beheld and then sacrificed or
/// discarded. The top cards of a graveyard are exiled then too ([`super::graveyard_top`]). Return permanents before paying costs that use cards from hand. Pay sacrifices and
/// discards before exiling cards. [CR 601.2h] lets a player pay these costs "in any order"
/// and says "Partial payments are not allowed."
///
/// [CR 601.2h]: https://yawgatog.com/resources/magic-rules/#R6012h
pub(in crate::casting) fn ordered_parts<'a, L: Layout>(
    s: &'a State<L>,
    t: &'a GameTable,
    slot: L::Slot,
    face: &'a Face,
    costs: Castings,
) -> impl Iterator<Item = &'static CostPart> + use<'a, L> {
    splice::cost_parts(s, t, slot, face, costs)
        .filter(|part| comes_first(part))
        .chain(splice::cost_parts(s, t, slot, face, costs).filter(|part| returns_to_hand(part)))
        .chain(splice::cost_parts(s, t, slot, face, costs).filter(|part| uses_up_objects(part)))
        .chain(
            splice::cost_parts(s, t, slot, face, costs)
                .filter(|part| !supplies_cost_objects(part) && !comes_first(part)),
        )
}

/// The parts, with evidence of the targets of the spell of the card in `spell` read as the X it
/// keeps for it.
pub(super) fn collect_parts<L: Layout>(
    s: &State<L>,
    spell: L::Slot,
    parts: impl Iterator<Item = &'static CostPart>,
) -> Result<L::Queue<CostPartRef, INLINE_COST_PARTS>, Full> {
    let mut ordered: L::Queue<CostPartRef, INLINE_COST_PARTS> = Default::default();
    for part in parts {
        let x = || super::graveyard::targets_evidence(s, spell);
        ordered.push(CostPartRef(if part.is_evidence_of_targets() {
            super::graveyard::with_targets(part, x())
        } else {
            part
        }))?;
    }
    Ok(ordered)
}

/// Whether the parts can be paid together, with `x` announced for one that takes X cards or
/// permanents or puts X counters on one ([`CostPart::bounds_x`], [`CostPart::moves_kept_x`]). Before X is announced it is 0, the least it can be.
pub(super) fn payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    spell: L::Slot,
    face: &Face,
    costs: Castings,
    x: u8,
) -> Result<bool, Full> {
    let parts = collect_parts(s, spell, ordered_parts(s, t, spell, face, costs))?;
    let x = x.max(super::half_up::owed(s, t, player, spell, face, costs)?);
    let payment = Payment {
        t,
        player,
        spell,
        face,
        x,
    };
    payment.can_finish(s, parts.as_slice())
}

/// Whether the parts of casting `face` can be paid together with `x` as the X that one of them
/// takes cards or permanents for, or puts counters for ([`CostPart::bounds_x`], [`CostPart::moves_kept_x`]), if one does. A permission to
/// cast the spell may ask for a counter from a creature, say, which is then not there to be
/// sacrificed too.
pub(in crate::casting) fn x_payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    costs: Castings,
    x: u64,
) -> Result<bool, Full> {
    let takes_x = (face.additional_cost.iter()).any(|part| part.bounds_x() || part.moves_kept_x())
        || costs
            .paid(face, t.keyed_grants())
            .any(|option| option.parts().iter().any(CostPart::moves_kept_x));
    if !takes_x {
        return Ok(true);
    }
    // The steps count the objects a part takes in a byte ([`super::step_count`]).
    let Ok(x) = u8::try_from(x) else {
        return Ok(false);
    };
    payable(s, t, player, slot, face, costs, x)
}

/// Check each offered pick against the rest of the payment before collapsing
/// interchangeable objects. A token can pay a sacrifice but supplies no card to
/// exile. The same applies to a card moved elsewhere by a replacement effect.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
pub(super) fn completable_choices<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    player: Seat,
    paying: &PayingObjects<L>,
    able: Bitboard<L::Slot>,
) -> Result<Bitboard<L::Slot>, Full> {
    let StackItem::Spell {
        card, face, costs, ..
    } = entry.item
    else {
        return Ok(able);
    };
    let face = t.def(card).face(face);
    if !has_moving_parts(s, t, itself(entry), face, costs) {
        return Ok(leaving_evidence(
            s, t, entry, player, paying, face, costs, able,
        ));
    }
    let after = ordered_parts(s, t, itself(entry), face, costs).skip(usize::from(paying.part));
    let parts = collect_parts(s, itself(entry), after)?;
    // The alternative chosen of a choice of costs is paid alone: its objects are not shared
    // out with the other parts'.
    if let Some(CostPartRef(CostPart::OneOf(_))) = parts.as_slice().first() {
        return Ok(able);
    }
    let Some((&CostPartRef(part @ CostPart::Chosen(_, chosen)), tail)) =
        parts.as_slice().split_first()
    else {
        unreachable!("the casting is paying a chosen part");
    };
    if tail.is_empty() {
        return Ok(able);
    }
    let payment = Payment {
        t,
        player,
        spell: itself(entry),
        face,
        x: entry.x.to_u8_saturating(),
    };
    let mut completable = Bitboard::EMPTY;
    for &slot in s.in_game_order(t, able)?.as_slice() {
        let mut next = *paying;
        // One more than the fewest that "any number" takes leaves none to pick.
        next.left = next.left.saturating_sub(1);
        // The pick takes one token of a stack, and the others may pay for the rest.
        let parted = one_apart(s, slot);
        let (s, one) = (parted.as_ref()).map_or((s, slot), |(after, one)| (after, *one));
        if chosen.zone == Zone::Graveyard {
            remember_cost_pick(s.graveyard(player), &mut next, one);
        } else {
            next.chosen.insert(one);
        }
        let rest = able & !next.chosen;
        let can_finish = if supplies_cost_objects(part) {
            payment.choose_moving(s, part, rest, &next, tail)?
        } else {
            let rest = if chosen.zone == Zone::Graveyard {
                let graveyard = s.graveyard(player);
                graveyard[graveyard_start(graveyard, &next)..]
                    .iter()
                    .copied()
                    .filter(|&slot| rest.contains(slot))
                    .collect()
            } else {
                rest
            };
            payment.remaining_fit(
                s,
                tail,
                Some((chosen.zone, u32::from(next.left), rest)),
                next.chosen,
            )?
        };
        if can_finish {
            completable.insert(slot);
        }
    }
    Ok(completable)
}

/// Those of `able`, the next picks of a number of cards from a graveyard, that leave enough mana
/// value there for the evidence a later part of the spell's cost collects ([`Share`]).
#[allow(clippy::too_many_arguments)]
fn leaving_evidence<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    player: Seat,
    paying: &PayingObjects<L>,
    face: &Face,
    costs: Castings,
    able: Bitboard<L::Slot>,
) -> Bitboard<L::Slot> {
    let mut parts = ordered_parts(s, t, itself(entry), face, costs).skip(usize::from(paying.part));
    let counts = matches!(parts.next(), Some(CostPart::Chosen(_, chosen))
    if chosen.zone == Zone::Graveyard && matches!(
        chosen.measure,
        Measure::Count(_) | Measure::ExactlyX | Measure::CountOf(_)
    ));
    let mut later =
        ordered_parts(s, t, itself(entry), face, costs).skip(usize::from(paying.part) + 1);
    if !counts || !later.any(super::graveyard::collects) {
        return able;
    }
    let spell = itself(entry);
    let x = super::graveyard::targets_evidence(s, spell);
    let share = Share::of(s, t, player, spell, parts, x);
    let cards = super::graveyard::cards(s, player, spell) & !paying.chosen;
    let graveyard = s.graveyard(player);
    able.filter(|slot| {
        let mut next = *paying;
        remember_cost_pick(graveyard, &mut next, slot);
        let above: Bitboard<L::Slot> = graveyard[graveyard_start(graveyard, &next)..]
            .iter()
            .copied()
            .collect();
        let mut rest = cards;
        rest.remove(slot);
        let mut share = share.clone();
        // The part's own other picks come first, from above this one.
        share.count_first(u32::from(paying.left) - 1, able & above);
        share.fits(s, t, rest)
    })
}

pub(super) struct Payment<'a, L: Layout> {
    pub(super) t: &'a GameTable,
    pub(super) player: Seat,
    pub(super) spell: L::Slot,
    /// The face being cast.
    pub(super) face: &'a Face,
    /// The X announced, which a part may take cards or permanents for
    /// ([`CostPart::moves_kept_x`]).
    pub(super) x: u8,
}

impl<L: Layout> Payment<'_, L> {
    pub(super) fn can_finish(&self, s: &State<L>, parts: &[CostPartRef]) -> Result<bool, Full> {
        // Chosen before anything else is paid ([`ordered_parts`]), which changes nothing.
        if let Some((&CostPartRef(part), tail)) = parts.split_first()
            && let Some(beheld) = part.beheld()
        {
            if matches!(part, CostPart::BeholdAndExile(_)) {
                return self.can_behold_and_exile(s, &beheld, tail);
            }
            return Ok(self.can_behold(s, &beheld) && self.can_finish(s, tail)?);
        }
        if let Some((&CostPartRef(CostPart::Choose(objects)), tail)) = parts.split_first() {
            return Ok(
                super::choose::payable(s, self.t, self.player, self.spell, objects)
                    && self.can_finish(s, tail)?,
            );
        }
        if let Some((&CostPartRef(part @ CostPart::ExileTopOfGraveyard { .. }), tail)) =
            parts.split_first()
        {
            return self.can_exile_top(s, part, tail);
        }
        if let Some((&CostPartRef(part @ CostPart::Chosen(action, chosen)), tail)) =
            parts.split_first()
            && supplies_cost_objects(part)
        {
            // "Any number" is paid with the fewest it takes, none, and "all" leaves no choice.
            let n = if chosen.measure == Measure::All {
                0
            } else if part.moves_kept_x() {
                self.x
            } else if let Measure::Count(n) | Measure::AtLeast(n) = chosen.measure {
                n
            } else {
                unreachable!("a spell's moving cost is counted or takes X objects");
            };
            let able = self.candidates(s, *action, chosen);
            return self.choose_moving(s, part, able, &PayingObjects::start(0, n), tail);
        }
        self.remaining_fit(s, parts, None, Bitboard::EMPTY)
    }

    /// Whether the cards on top of the graveyard pay `part` and leave enough for `tail`, tried on a
    /// scratch state as [`Self::choose_moving`] tries its picks.
    #[cold]
    fn can_exile_top(
        &self,
        s: &State<L>,
        part: &CostPart,
        tail: &[CostPartRef],
    ) -> Result<bool, Full> {
        let words = s.words_as_spell(self.spell);
        let spell = Some(self.spell);
        let Some(cards) = super::graveyard_top::cards(s, self.t, self.player, spell, part, &words)
        else {
            return Ok(false);
        };
        if tail.is_empty() {
            return Ok(true);
        }
        let mut paid = s.clone();
        crate::coverage::without_recording(|| {
            let sink = &mut Sink::off();
            super::graveyard_top::exile(&mut paid, self.t, sink, self.player, part, cards)
        })?;
        self.can_finish(&paid, tail)
    }

    /// Search combinations of the current part's picks. Try the actual move on
    /// a scratch state so ownership, merged cards and replacement effects match
    /// what the real payment will do.
    fn choose_moving(
        &self,
        s: &State<L>,
        part: &CostPart,
        mut able: Bitboard<L::Slot>,
        picks: &PayingObjects<L>,
        tail: &[CostPartRef],
    ) -> Result<bool, Full> {
        if s.each_token(able).count() < u64::from(picks.left) {
            return Ok(false);
        }
        if tail.is_empty() {
            return Ok(true);
        }
        // X may be most of a wide board, which has too many sets to try each. Where no later part
        // can take what this one moves, counting says whether each part has its own objects.
        if let CostPart::Chosen(_, chosen) = part
            && part.moves_kept_x()
            && !tail.iter().any(|part| takes_moved_cards(part.0))
        {
            let left = (chosen.zone, u32::from(picks.left), able);
            return self.remaining_fit(s, tail, Some(left), picks.chosen);
        }
        if picks.left == 0 {
            if picks.chosen.is_empty() {
                return self.can_finish(s, tail);
            }
            let CostPart::Chosen(action, chosen) = *part else {
                unreachable!("a moving cost chooses objects");
            };
            let mut paid = s.clone();
            crate::coverage::without_recording(|| {
                pay_with_all(
                    &mut paid,
                    self.t,
                    &mut Sink::off(),
                    action,
                    &chosen,
                    self.player,
                    picks.chosen,
                )
            })?;
            return self.can_finish(&paid, tail);
        }
        for &slot in s.in_game_order(self.t, able)?.as_slice() {
            // One like it was tried with every set of the others.
            if !able.contains(slot) {
                continue;
            }
            let mut next = *picks;
            next.left -= 1;
            // A pick takes one token of a stack, and the others may be picked after it.
            let completes = if let Some((after, one)) = one_apart(s, slot) {
                next.chosen.insert(one);
                self.choose_moving(&after, part, able, &next, tail)?
            } else {
                able.remove(slot);
                next.chosen.insert(slot);
                self.choose_moving(s, part, able, &next, tail)?
            };
            if completes {
                return Ok(true);
            }
            able.remove(slot);
            able = able.filter(|other| !interchangeable(s, slot, other));
        }
        Ok(false)
    }

    fn remaining_fit(
        &self,
        s: &State<L>,
        parts: &[CostPartRef],
        current: Option<(Zone, u32, Bitboard<L::Slot>)>,
        picked: Bitboard<L::Slot>,
    ) -> Result<bool, Full> {
        let mut counted: L::Queue<(Zone, u32, Bitboard<L::Slot>), INLINE_COST_PARTS> =
            Default::default();
        if let Some(current) = current {
            counted.push(current)?;
        }
        let mut choice: Option<&'static [Cost]> = None;
        let mut evidence = false;
        for &CostPartRef(part) in parts {
            match part {
                CostPart::Chosen(_, chosen)
                    if matches!(chosen.measure, Measure::TotalManaValue(_)) =>
                {
                    evidence = true;
                }
                CostPart::Chosen(action, chosen) => {
                    // "Exile X cards from your graveyard" takes cards that escape can't take too.
                    // "Any number" is paid with the fewest it takes, none, and "all" leaves
                    // no choice.
                    let n = if let Measure::Count(n) | Measure::AtLeast(n) = chosen.measure {
                        n
                    } else if chosen.measure == Measure::All {
                        0
                    } else if part.moves_kept_x() {
                        self.x
                    } else {
                        unreachable!("a spell's chosen costs are counted or take X objects");
                    };
                    let action = announced(*action, self.x);
                    let able = self.candidates(s, action, chosen) & !picked;
                    counted.push((chosen.zone, u32::from(n), able))?;
                }
                CostPart::Life(n) if !life::can_pay_to_cast(s, self.t, self.player, *n) => {
                    return Ok(false);
                }
                // It takes no object, so it shares none with another part.
                CostPart::DiscardAtRandom(n) => {
                    if !super::random_discard::covers(s, self.player, self.spell, (*n).into()) {
                        return Ok(false);
                    }
                }
                // A mana ability may have discarded a card since X was offered.
                CostPart::DiscardAtRandomX => {
                    let x = self.x.into();
                    if !super::random_discard::covers(s, self.player, self.spell, x) {
                        return Ok(false);
                    }
                }
                CostPart::OpponentGainsLife(_) | CostPart::EachOtherPlayerGainsLife(_) => {
                    if !super::life_given_payable(s, self.t, self.player, part) {
                        return Ok(false);
                    }
                }
                CostPart::StickerKicker => {
                    if !super::sticker_kicker::payable(s, self.t, self.player) {
                        return Ok(false);
                    }
                }
                CostPart::TargetOpponentDraws(_)
                | CostPart::Life(_)
                | CostPart::LifeX
                | CostPart::Choose(_)
                | CostPart::DiscardHand
                | CostPart::RevealHand
                | CostPart::ManaForEach(..)
                | CostPart::ManaForOthersInGraveyard(_) => {}
                CostPart::PayCounters(kind, _) => {
                    if !super::counter_parts_fit(s, self.t, self.player, *kind, || {
                        parts.iter().map(|part| part.0)
                    }) {
                        return Ok(false);
                    }
                }
                // Some alternative's parts can be paid together with the others, as below.
                CostPart::OneOf(alternatives) => choice = Some(*alternatives),
                CostPart::This(_)
                | CostPart::Loyalty(_)
                | CostPart::LoyaltyX
                | CostPart::LifeFor(_)
                | CostPart::GenericFor(_)
                | CostPart::PayCountersFor(..)
                | CostPart::PayCountersX(_)
                | CostPart::GetPoison(_)
                | CostPart::Mill(_)
                | CostPart::ExileTop(_)
                | CostPart::ExileTopOfGraveyard { .. }
                | CostPart::Materials(_)
                | CostPart::Behold(_)
                | CostPart::BeholdAndExile(_)
                | CostPart::BeholdMany { .. }
                | CostPart::SpendOnlyOnXColors(_)
                | CostPart::SpendOnlyOnX(_)
                | CostPart::ItsManaCost
                | CostPart::RollDie(_)
                | CostPart::ManaCostOf(_)
                | CostPart::PaidCardManaCost
                | CostPart::GenericMana(_)
                | CostPart::Granter(_)
                | CostPart::UnattachFromSource(_) => {
                    unreachable!("unsupported spell cost");
                }
            }
        }
        let fits = |alternative: &'static [CostPart]| -> Result<bool, Full> {
            let mut counted = counted.clone();
            for part in alternative {
                if let CostPart::Chosen(action, chosen) = part
                    && let Measure::Count(n) = chosen.measure
                {
                    let able = self.candidates(s, *action, chosen) & !picked;
                    counted.push((chosen.zone, u32::from(n), able))?;
                }
            }
            Ok(costs_fit(s, counted.as_slice())
                && (!evidence || self.evidence_fits(s, parts, counted.as_slice(), picked)))
        };
        let Some(alternatives) = choice else {
            return fits(&[]);
        };
        let words = s.words_as_spell(self.spell);
        for cost in alternatives {
            if parts_payable(s, self.t, self.player, self.spell, cost, words) && fits(cost.parts())?
            {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

impl<L: Layout> Payment<'_, L> {
    /// Whether the graveyard, but for the cards of `picked`, holds the evidence that `parts`
    /// collect beside the cards that the parts of `counted` take from it.
    #[cold]
    #[inline(never)]
    fn evidence_fits(
        &self,
        s: &State<L>,
        parts: &[CostPartRef],
        counted: &[(Zone, u32, Bitboard<L::Slot>)],
        picked: Bitboard<L::Slot>,
    ) -> bool {
        let evidence = (parts.iter())
            .map(|part| part.0)
            .filter(|part| part.evidence().is_some());
        let mut share = Share::of(s, self.t, self.player, self.spell, evidence, 0);
        for &(zone, n, able) in counted {
            if zone == Zone::Graveyard {
                share.count(n, able);
            }
        }
        let cards = super::graveyard::cards(s, self.player, self.spell);
        share.fits(s, self.t, cards & !picked)
    }
}

/// Each set of parts that take objects from one zone must have enough distinct
/// objects in their combined candidates to cover all those parts (Hall's theorem).
pub(super) fn costs_fit<L: Layout>(
    s: &State<L>,
    counted: &[(Zone, u32, Bitboard<L::Slot>)],
) -> bool {
    counted
        .iter()
        .enumerate()
        .all(|(index, &(zone, needed, cards))| {
            subsets_fit(s, &counted[index + 1..], zone, needed, cards)
        })
}

fn subsets_fit<L: Layout>(
    s: &State<L>,
    tail: &[(Zone, u32, Bitboard<L::Slot>)],
    zone: Zone,
    needed: u32,
    cards: Bitboard<L::Slot>,
) -> bool {
    s.each_token(cards).count() >= u64::from(needed)
        && tail
            .iter()
            .enumerate()
            .all(|(index, &(other_zone, more, others))| {
                other_zone != zone
                    || subsets_fit(s, &tail[index + 1..], zone, needed + more, cards | others)
            })
}
