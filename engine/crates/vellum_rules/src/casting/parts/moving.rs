//! Pays cost parts that move their chosen objects and checks whether those moves supply
//! cards for later parts of the same payment.
//!
//! Implements: none. The rules for these parts are implemented in their own modules.

use vellum_kernel::UnsignedNumber as _;
use vellum_kernel::reference::{Graveyard, Hand};

use crate::bitboard::Bitboard;
use crate::card::{Behavior, CastingKind, Castings, Cost, CostAction, CostPart, Face, Measure};
use crate::casting::cost_choice::parts_payable;
use crate::engine::interchangeable;
use crate::fixed::Full;
use crate::game::{Game, life};
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::replacement::event::{EventKind, Reason, Sink};
use crate::state::{PayingObjects, Pending, StackEntry, StackItem, State, Zone};
use crate::table::{Capability, GameTable};
use vellum_card::Act;

use super::super::splice;
use super::super::steps::top;
use super::graveyard::Share;
use super::{Chosen, announced, candidates, graveyard_start, itself, remember_cost_pick};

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

fn only_chooses(part: &CostPart) -> bool {
    matches!(part, CostPart::Choose(_) | CostPart::Behold(_))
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
/// discarded. Return permanents before paying costs that use cards from hand. Pay sacrifices and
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
        .filter(|part| only_chooses(part))
        .chain(splice::cost_parts(s, t, slot, face, costs).filter(|part| returns_to_hand(part)))
        .chain(splice::cost_parts(s, t, slot, face, costs).filter(|part| uses_up_objects(part)))
        .chain(
            splice::cost_parts(s, t, slot, face, costs)
                .filter(|part| !supplies_cost_objects(part) && !only_chooses(part)),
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
/// permanents or puts X counters on one ([`CostPart::bounds_x`]). Before X is announced it is 0, the least it can be.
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
    let payment = Payment {
        t,
        player,
        spell,
        x,
    };
    payment.can_finish(s, parts.as_slice())
}

/// Whether the parts of casting `face` can be paid together with `x` as the X that one of them
/// takes cards or permanents for, or puts counters for ([`CostPart::bounds_x`]), if one does. A permission to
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
    let takes_x = face.additional_cost.iter().any(CostPart::bounds_x)
        || costs
            .paid(face, t.keyed_grants())
            .any(|option| option.parts().iter().any(CostPart::moves_x_objects));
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
        x: entry.x.to_u8_saturating(),
    };
    let mut completable = Bitboard::EMPTY;
    for &slot in s.in_game_order(t, able)?.as_slice() {
        let mut next = *paying;
        // One more than the fewest that "any number" takes leaves none to pick.
        next.left = next.left.saturating_sub(1);
        if chosen.zone == Zone::Graveyard {
            remember_cost_pick(s.graveyard(player), &mut next, slot);
        } else {
            next.chosen.insert(slot);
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
        if chosen.zone == Zone::Graveyard && matches!(chosen.measure, Measure::Count(_) | Measure::ExactlyX));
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
    /// The X announced, which a part may take cards or permanents for
    /// ([`CostPart::moves_x_objects`]).
    pub(super) x: u8,
}

impl<L: Layout> Payment<'_, L> {
    pub(super) fn can_finish(&self, s: &State<L>, parts: &[CostPartRef]) -> Result<bool, Full> {
        // Chosen before anything else is paid ([`ordered_parts`]), which changes nothing.
        if let Some((&CostPartRef(CostPart::Behold(quality)), tail)) = parts.split_first() {
            let words = s.words_as_spell(self.spell);
            return Ok(
                super::behold::payable(s, self.t, self.player, self.spell, quality, words)
                    && self.can_finish(s, tail)?,
            );
        }
        if let Some((&CostPartRef(CostPart::BeholdAndExile(quality)), tail)) = parts.split_first() {
            return self.can_behold_and_exile(s, quality, tail);
        }
        if let Some((&CostPartRef(CostPart::Choose(objects)), tail)) = parts.split_first() {
            return Ok(
                super::choose::payable(s, self.t, self.player, self.spell, objects)
                    && self.can_finish(s, tail)?,
            );
        }
        if let Some((&CostPartRef(part @ CostPart::Chosen(action, chosen)), tail)) =
            parts.split_first()
            && supplies_cost_objects(part)
        {
            // "Any number" is paid with the fewest it takes, none, and "all" leaves no choice.
            let n = if chosen.measure == Measure::All {
                0
            } else if part.moves_x_objects() {
                self.x
            } else if let Measure::Count(n) | Measure::AtLeast(n) = chosen.measure {
                n
            } else {
                unreachable!("a spell's moving cost is counted or takes X objects");
            };
            let able = candidates(s, self.t, self.player, self.spell, *action, chosen);
            return self.choose_moving(s, part, able, &PayingObjects::start(0, n), tail);
        }
        self.remaining_fit(s, parts, None, Bitboard::EMPTY)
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
        if s.count_objects(able) < u64::from(picks.left) {
            return Ok(false);
        }
        if tail.is_empty() {
            return Ok(true);
        }
        // X may be most of a wide board, which has too many sets to try each. Where no later part
        // can take what this one moves, counting says whether each part has its own objects.
        if let CostPart::Chosen(_, chosen) = part
            && part.moves_x_objects()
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
            able.remove(slot);
            let mut next = *picks;
            next.chosen.insert(slot);
            next.left -= 1;
            if self.choose_moving(s, part, able, &next, tail)? {
                return Ok(true);
            }
            able = able.filter(|other| !interchangeable(s, slot, other));
        }
        Ok(false)
    }

    #[allow(
        clippy::too_many_lines,
        reason = "one arm for each kind of cost or move"
    )]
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
                    } else if part.moves_x_objects() {
                        self.x
                    } else {
                        unreachable!("a spell's chosen costs are counted or take X objects");
                    };
                    let action = announced(*action, self.x);
                    let able =
                        candidates(s, self.t, self.player, self.spell, action, chosen) & !picked;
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
                CostPart::OpponentGainsLife(_) => {
                    if splice::gainers(s, self.t, self.player).next().is_none() {
                        return Ok(false);
                    }
                }
                // A choice was made before the parts that share objects ([`ordered_parts`]).
                // X life may be 0 life.
                CostPart::Life(_)
                | CostPart::LifeX
                | CostPart::Choose(_)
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
                | CostPart::DiscardHand
                | CostPart::RevealHand
                | CostPart::GetPoison(_)
                | CostPart::Mill(_)
                | CostPart::ExileTop(_)
                | CostPart::Materials(_)
                | CostPart::Behold(_)
                | CostPart::BeholdAndExile(_)
                | CostPart::SpendOnlyOnX(_)
                | CostPart::ItsManaCost
                | CostPart::PaidCardManaCost
                | CostPart::GenericMana(_)
                | CostPart::Granter(_) => {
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
                    let able =
                        candidates(s, self.t, self.player, self.spell, *action, chosen) & !picked;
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
    s.count_objects(cards) >= u64::from(needed)
        && tail
            .iter()
            .enumerate()
            .all(|(index, &(other_zone, more, others))| {
                other_zone != zone
                    || subsets_fit(s, &tail[index + 1..], zone, needed + more, cards | others)
            })
}

/// Has the object that the spell or ability on top of the stack puts onto the battlefield
/// attacking remember what the creature its cost returns, among `objects`, is attacking. Read
/// before the creature moves, since it is a new object in its owner's hand with no combat role
/// (see CR 400.7).
///
/// For an ability, that is its source in its owner's hand, which the ability puts onto the
/// battlefield attacking the same one (see [CR 702.49c]): "The creature put onto the
/// battlefield with the ninjutsu ability enters attacking the same player, planeswalker, or
/// battle as the creature that was returned to its owner's hand."
///
/// For a permanent spell cast for its sneak cost, it is the spell itself (see [CR 702.190b]):
/// "A permanent spell whose sneak cost was paid enters the battlefield tapped and attacking
/// (see rule 506.3a). It will be attacking the same player, planeswalker, or battle as the
/// creature that was returned to its owner’s hand to pay the sneak cost of the spell that
/// became that permanent."
///
/// [CR 702.49c]: https://yawgatog.com/resources/magic-rules/#R70249c
/// [CR 702.190b]: https://yawgatog.com/resources/magic-rules/#R702190b
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the casting options of the face the spell is cast with"
)]
fn remember_attacked<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    objects: Bitboard<L::Slot>,
) -> Result<(), Full> {
    let entry = top(s);
    let enters_attacking = if let Some(spell) = entry.spell() {
        let face = t.def(entry.card()).face(entry.face());
        let sneak = !face.is_instant_or_sorcery()
            && entry
                .costs()
                .kinds(face, t.keyed_grants())
                .contains(CastingKind::Sneak);
        sneak.then_some(spell.slot)
    } else {
        let ninjutsu = entry.ability_in(t).is_some_and(|ability| {
            matches!(ability.body(), Behavior::Data(effect) if effect.enters_attacking_what_cost_attacked())
        });
        entry
            .source()
            .filter(|source| ninjutsu && s.object(source.slot).zone() == Zone::Hand)
            .map(|source| source.slot)
    };
    let Some(enters) = enters_attacking else {
        return Ok(());
    };
    // Ninjutsu and sneak return one creature, and no cost that enters attacking returns more.
    let target = objects
        .sole()
        .and_then(|slot| s.object(slot).attack_target());
    match target {
        Some(target) => s.remember_cost_attacked(enters, target),
        None => Ok(()),
    }
}

/// Has `player` discard `cards` of their hand at once, to pay a cost. See CR 701.9a: "To discard a
/// card, move it from its owner's hand to that player's graveyard."
fn discard_together<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    cards: Bitboard<L::Slot>,
) -> Result<(), Full> {
    crate::zones::move_all_by(game, player, cards, Zone::Graveyard, Reason::Discard)?;
    let heard = game.table.listens_anywhere();
    if heard.hears(crate::replacement::event::EventKind::DiscardBatch) {
        let by = game.sink.moved_by;
        crate::stack::trigger::discard_batch(game.state, game.table, player, by, cards)?;
    }
    Ok(())
}

/// Does the part's action to all the objects chosen for it, at once.
#[allow(
    clippy::too_many_lines,
    reason = "one arm for each kind of cost or move"
)]
pub(crate) fn pay_with_all<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    action: CostAction,
    chosen: &Chosen,
    player: Seat,
    objects: Bitboard<L::Slot>,
) -> Result<(), Full> {
    // A card revealed as a cost stays in its owner's hand, shown to every player.
    if matches!(action, CostAction::Choose | CostAction::Reveal) {
        super::choose::reveal_chosen(s, sink, player, objects);
        return Ok(());
    }
    if action == CostAction::PutExiledWithThis {
        return super::process::pay_exiled_with(s, t, sink, player, objects);
    }
    // Every way of collecting evidence ends here, so this is where "whenever you collect
    // evidence" sees it (see CR 701.59a), once however many cards, an empty set included.
    let collects = CostPart::Chosen(action, *chosen).evidence().is_some();
    if (action, chosen.zone) == (CostAction::Tap, Zone::Battlefield) {
        // Station's "Tap another untapped creature you control" (see CR 702.184a).
        let mut permanents = s.permanents_in(objects);
        while let Some(permanent) = s.next_permanent(&mut permanents) {
            crate::replacement::event::tap_together(s, t, sink, permanent)?;
        }
        return Ok(());
    }
    // "Untap two tapped creatures you control" (see CR 701.26b), through the untap that every other
    // untap takes, so what triggers when a permanent becomes untapped sees it.
    if (action, chosen.zone) == (CostAction::Untap, Zone::Battlefield) {
        let mut permanents = s.permanents_in(objects);
        while let Some(permanent) = s.next_permanent(&mut permanents) {
            crate::replacement::event::untap(s, t, sink, permanent)?;
        }
        return Ok(());
    }
    let mut game = Game::new(s, t, sink);
    match (action, chosen.zone) {
        (CostAction::Sacrifice, Zone::Battlefield) => {
            let permanents = game.state().permanents_in(objects);
            crate::actions::sacrifice::sacrifice_all(&mut game, permanents)
        }
        (CostAction::ReturnToHand | CostAction::BeamUp { .. }, Zone::Battlefield) => {
            // Only the cost of casting or activating has a spell or ability to remember it
            // for: an effect that offers the same payment as it resolves, and a cost of
            // attacking or of turning face up, put nothing onto the battlefield attacking.
            if t.can_either(Capability::Ninjutsu, Capability::SneakWindow)
                && matches!(game.state.pending(), Pending::Casting(_))
            {
                remember_attacked(game.state, t, objects)?;
            }
            // See CR 400.3: "it goes to its owner's corresponding zone."
            crate::zones::move_all(&mut game, objects, Zone::Hand, Reason::Effect)
        }
        (CostAction::Discard, Zone::Hand) => discard_together(&mut game, player, objects),
        // "Put three cards from your graveyard on the bottom of your library".
        (CostAction::Bottom, Zone::Graveyard) => {
            let cards = game.state().cards_in(player, Graveyard).intersect(objects);
            assert_eq!(cards.slots(), objects, "every pick is a graveyard card");
            // One move, so "one or more cards leave your graveyard" sees it once.
            let entry = crate::replacement::event::Entry::default();
            let (s, t, sink) = (&mut *game.state, game.table, &mut *game.sink);
            let (to, place) = (Zone::Library, crate::zone::Place::Bottom);
            crate::replacement::event::move_batch_to_by(
                s,
                t,
                sink,
                player,
                objects,
                to,
                place,
                Reason::Effect,
                entry,
            )
        }
        (CostAction::PutOnTop, Zone::Hand) => {
            let Some(slot) = objects.sole() else {
                return Ok(());
            };
            let object = game.state().object_ref(slot);
            crate::zones::library::put_into(&mut game, player, object, crate::zone::Place::Top)
        }
        // "Exile a creature you control" (see CR 118.1): the permanents its payer chose.
        (CostAction::Exile, Zone::Battlefield) => {
            crate::zones::move_all_by(&mut game, player, objects, Zone::Exile, Reason::Exile)
        }
        (CostAction::Exile, Zone::Graveyard) => {
            let cards = game.state().cards_in(player, Graveyard).intersect(objects);
            assert_eq!(
                cards.slots(),
                objects,
                "every exile pick is a graveyard card"
            );
            crate::zones::exile_cards_for_cost(&mut game, player, cards)?;
            if collects && t.listens_anywhere().hears(EventKind::Acted) {
                crate::stack::trigger::player_acted(s, t, player, Act::CollectsEvidence)?;
            }
            Ok(())
        }
        // "Exile an instant or sorcery spell you control": it leaves the stack without
        // resolving, which is not countering it (see CR 701.13a).
        (CostAction::Exile, Zone::Stack) => {
            crate::actions::exile::exile(&mut game, player, objects)
        }
        (CostAction::Exile, Zone::Hand) => {
            let cards = game.state().cards_in(player, Hand).intersect(objects);
            assert_eq!(cards.slots(), objects, "every exile pick is a card in hand");
            crate::zones::exile_cards_for_cost(&mut game, player, cards)
        }
        (CostAction::ExileAny, Zone::Graveyard) => {
            let cards = game.state().in_zone(Zone::Graveyard) & objects;
            assert_eq!(cards, objects, "every exile pick is a graveyard card");
            crate::zones::move_all_by(&mut game, player, objects, Zone::Exile, Reason::Exile)
        }
        (CostAction::Process, Zone::Exile) => super::process::pay(&mut game, player, objects),
        // Blight (see CR 701.68a): every counter on the one creature chosen. A cost puts
        // them, not an effect, and the replacements of counters put still apply.
        (CostAction::PutCounters(kind, n), Zone::Battlefield) => {
            let creature = objects
                .sole()
                .and_then(|slot| game.state().permanent_at(slot));
            match creature {
                Some(creature) => {
                    let by = crate::zones::counters::Putter::other(player);
                    crate::zones::counters::add(&mut game, creature, kind, n.into(), by)
                }
                None => Ok(()),
            }
        }
        _ => unreachable!("the card table refuses a cost the engine cannot pay"),
    }
}

/// Whether the parts of the cost of casting `face` with the options `costs` that each take a
/// number of objects from one zone can all be paid together, each object paying for one part
/// ([CR 601.2h]): "The player pays the total cost. ... Partial payments are not allowed."
/// Abhorrent Oculus cast with escape takes six cards from its caster's graveyard and three
/// others, so it needs nine.
/// [`payable`] answers for each part alone. Here every set of the parts that share a zone
/// must have, among the objects any of them accepts, as many as the set's parts take
/// together. By Hall's theorem that is exactly when the objects can be shared out. A spell
/// has at most a few parts, so the sets are few. `alternative` is the one paid of a choice of
/// costs, whose parts count too: a spell that forages and has escape exiles six cards.
///
/// [CR 601.2h]: https://yawgatog.com/resources/magic-rules/#R6012h
pub(super) fn parts_share_enough<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    costs: Castings,
    alternative: Option<&'static Cost>,
) -> bool {
    const MOST: usize = 8;
    let mut counted: [(Zone, u32, Bitboard<L::Slot>); MOST] =
        [(Zone::Graveyard, 0, Bitboard::EMPTY); MOST];
    let mut len = 0;
    let mut evidence = false;
    let parts = splice::cost_parts(s, t, slot, face, costs);
    for part in parts.chain(alternative.iter().flat_map(|cost| cost.parts())) {
        evidence |= super::graveyard::collects(part);
        if let CostPart::Chosen(action, chosen) = part
            && let Measure::Count(n) = chosen.measure
            && len < MOST
        {
            let cards = candidates(s, t, player, slot, *action, chosen);
            counted[len] = (chosen.zone, u32::from(n), cards);
            len += 1;
        }
    }
    if len > 1 && !costs_fit(s, &counted[..len]) {
        return false;
    }
    if !evidence {
        return true;
    }
    let parts = splice::cost_parts(s, t, slot, face, costs);
    let parts = parts.chain(alternative.iter().flat_map(|cost| cost.parts()));
    let x = super::graveyard::targets_evidence(s, slot);
    let share = Share::of(s, t, player, slot, parts, x);
    share.is_single() || share.fits(s, t, super::graveyard::cards(s, player, slot))
}
