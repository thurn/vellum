//! Whether the parts of a cost that are not mana can be paid, asked before a spell or ability
//! is offered, and whether an activation pays them before its mana. Paying them is the parent
//! module's.
//!
//! Implements: none. The rules are the parent module's and those it names.

use crate::bitboard::Bitboard;
use crate::card::Measure;
use crate::state::Zone;

use super::eligibility::candidates_casting;
use super::graveyard::Share;
use super::moving::costs_fit;
use super::{
    Capability, Castings, Cost, CostPart, Face, Full, GameTable, Layout, Seat, State,
    activation_payment, behold, choose, counter_parts_fit, escalate, graveyard, graveyard_top,
    life, moving, opponent, paid_card, payable, random_discard, splice, top, unattach_from_source,
};

/// Whether `player` has the objects to pay every part of the cost of casting `face` of the
/// card in `slot` with the options `costs`.
#[inline]
pub(in crate::casting) fn spell_payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    costs: Castings,
) -> Result<bool, Full> {
    if t.can(Capability::CostedModes) && !escalate::payable(s, t, player, slot, face, costs)? {
        return Ok(false);
    }
    // A commander taxed in life needs that life beside the rest (see CR 119.4).
    if t.can(Capability::CommanderTaxInLife)
        && crate::casting::commander::life_owed(s, t, player, slot) > 0
        && !life::can_pay_to_cast(
            s,
            t,
            player,
            u8::try_from(crate::casting::owed::beside_cast(
                s, t, player, slot, face, costs, 0,
            ))
            .unwrap_or(u8::MAX),
        )
    {
        return Ok(false);
    }
    other_parts_payable(s, t, player, slot, face, costs)
}

/// [`spell_payable`] for every part but escalate's ([`escalate`]).
#[inline]
pub(super) fn other_parts_payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    costs: Castings,
) -> Result<bool, Full> {
    // A cast for life uses the same free option or a granted life-for-mana-value option (see CR 119.4).
    if (costs.is_free() || crate::casting::life_for_mana::is_granted(t, costs))
        && life_unpayable(s, t, player, slot, face, costs)
    {
        return Ok(false);
    }
    if splice::no_cost_parts(s, t, slot, face, costs) {
        return Ok(true);
    }
    spell_parts_payable(s, t, player, slot, face, costs)
}

/// Whether a spell cast for life in place of its mana cost costs more life than `player` can pay
/// (see CR 119.4). Out of line, so that [`other_parts_payable`] is small enough to compile into
/// the check of every spell's cost.
#[cold]
#[inline(never)]
fn life_unpayable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    costs: Castings,
) -> bool {
    crate::casting::life_for_mana::in_game(t)
        && !crate::casting::life_for_mana::payable(s, t, player, slot, face, costs)
}

#[cold]
#[inline(never)]
fn spell_parts_payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    costs: Castings,
) -> Result<bool, Full> {
    // The permanent that settles X is compared with its own. It is the face's whole additional
    // cost, so what is left to check is what the casting options add, as escape does.
    if t.can(Capability::XTargets)
        && crate::casting::x_from_cost::settles(face, costs, t.keyed_grants())
    {
        let bare = Face {
            additional_cost: &[],
            ..*face
        };
        // The part of an alternative cost is the whole of that option, the one its face lists.
        // What other options add, as retrace does, is still to be paid.
        let others = if face.additional_cost.is_empty() {
            costs.without(0)
        } else {
            costs
        };
        return Ok(crate::casting::x_from_cost::spell_part_payable(
            s,
            t,
            player,
            slot,
            (face, costs),
        ) && other_parts_payable(s, t, player, slot, &bare, others)?);
    }
    if moving::has_moving_parts(s, t, slot, face, costs) {
        return moving::payable(s, t, player, slot, face, costs, 0);
    }
    let mut has_object_cost = false;
    let mut shares_objects = false;
    for part in splice::cost_parts(s, t, slot, face, costs) {
        let part = if part.is_evidence_of_targets() {
            graveyard::with_targets(part, graveyard::targets_evidence(s, slot))
        } else {
            part
        };
        let fits = match part {
            CostPart::Chosen(action, chosen) => {
                shares_objects |= has_object_cost;
                has_object_cost = true;
                payable(s, t, player, slot, *action, chosen)
            }
            CostPart::Behold(_) | CostPart::BeholdAndExile(_) | CostPart::BeholdMany { .. } => {
                behold::part_payable(s, t, player, slot, part, s.words_as_spell(slot))
            }
            CostPart::Life(n) => life::can_pay_to_cast(s, t, player, *n),
            CostPart::ExileTopOfGraveyard { .. } => {
                shares_objects |= has_object_cost;
                has_object_cost = true;
                let words = s.words_as_spell(slot);
                graveyard_top::cards(s, t, player, Some(slot), part, &words).is_some()
            }
            // X may be 0 (see CR 119.4b): "Players can always pay 0 life, no matter what their
            // (or their team’s) life total is". The X offered later stops at the caster's life
            // ([`super::x_options`]).
            CostPart::LifeX
            // The total mana already includes this amount (see CR 601.2f).
            | CostPart::ManaForEach(..)
            | CostPart::ManaForOthersInGraveyard(_)
            // The total mana says it for the X announced later ([`super::costs`]).
            | CostPart::SpendOnlyOnXColors(_)
            | CostPart::SpendOnlyOnX(_)
            // X may be 0; the X offered later stops at the hand ([`x_objects_fit`]).
            | CostPart::DiscardAtRandomX
            // An empty hand can be revealed too (see CR 701.20a).
            | CostPart::RevealHand
            | CostPart::RollDie(_)
            // An empty hand is discarded too (see CR 701.9a).
            | CostPart::DiscardHand
            | CostPart::TargetOpponentDraws(_) => true,
            CostPart::PayCounters(kind, _) => counter_parts_fit(s, t, player, *kind, || {
                splice::cost_parts(s, t, slot, face, costs)
            }),
            CostPart::StickerKicker => super::sticker_kicker::payable(s, t, player),
            CostPart::Choose(objects) => choose::payable(s, t, player, slot, objects),
            CostPart::DiscardAtRandom(n) => random_discard::covers(s, player, slot, (*n).into()),
            CostPart::OpponentGainsLife(_) | CostPart::EachOtherPlayerGainsLife(_) => opponent::payable(s, t, player, part),
            // Some alternative's parts can be paid: its mana is the total cost's
            // ([`crate::casting::cost_choice::spell_refusal`]).
            CostPart::OneOf(alternatives) => (alternatives.iter())
                .any(|cost| alternative_payable(s, t, player, slot, face, costs, cost)),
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
            | CostPart::Materials(_)
            | CostPart::ItsManaCost
            | CostPart::ManaCostOf(_)
            | CostPart::PaidCardManaCost
            | CostPart::GenericMana(_)
            | CostPart::Granter(_)
            | CostPart::UnattachFromSource(_) => {
                unreachable!("the card table refuses a spell's cost the engine cannot pay")
            }
        };
        if !fits {
            return Ok(false);
        }
    }
    // An object can pay for only one part. A single part has already found enough objects.
    Ok(!shares_objects || parts_share_enough(s, t, player, slot, face, costs, None))
}

/// Whether `player` has what it takes to pay the parts of `cost`, an alternative of the choice
/// of costs of `face`, together with the other parts of casting the card in `slot`.
pub(in crate::casting) fn alternative_payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    costs: Castings,
    cost: &'static Cost,
) -> bool {
    crate::casting::cost_choice::parts_payable(s, t, player, slot, cost, s.words_as_spell(slot))
        && parts_share_enough(s, t, player, slot, face, costs, Some(cost))
}

/// Whether the ability being activated pays its mana before its other costs. An ability that
/// moves a chosen permanent off the battlefield pays its mana first, so that permanent may tap
/// for that mana ([`activation_payment::takes_objects`]), and so does one that untaps chosen
/// permanents, which may be ones tapped for that mana. An ordinary activation cost can remove a spending permission. In a game with
/// that rule, pay the mana of a colored activation first, as the order in [CR 601.2h] permits.
/// Both depend on the game's capabilities, so the same ability can pay in a different order on
/// another table. False when no ability is being activated.
///
/// [CR 601.2h]: https://yawgatog.com/resources/magic-rules/#R6012h
#[inline]
pub fn mana_before_parts<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    // The permanent that a cost exiles, taps or sacrifices because it granted the ability
    // ([`CostPart::Granter`]) may raise what another source makes, as The Dominion
    // Bracelet's +1/+1 does a creature that taps for its power, so the mana abilities are activated while it is still there (see CR 601.2g).
    if t.can(Capability::ReadsGranter)
        && top(s)
            .ability_in(t)
            .is_some_and(|ability| ability.cost().takes_granter())
    {
        return true;
    }
    // A card in the hand may make mana, or a mana ability may take it, so that mana comes before the
    // hand is discarded.
    if t.can_either(Capability::HandMana, Capability::CardOutlet)
        && top(s)
            .ability_in(t)
            .is_some_and(|ability| ability.cost().discards_hand())
    {
        return true;
    }
    // A pick of a face-down pile in exile becomes a random card of it, which is seen as it moves
    // (see CR 406.4): "the chosen card isn't revealed until after that cost is fully paid."
    if t.can(Capability::ProcessesExiled)
        && (top(s).ability_in(t))
            .is_some_and(|ability| ability.cost().parts().iter().any(CostPart::processes))
    {
        return true;
    }
    // A card chosen for its mana cost is exiled before a mana ability could take it, and an
    // attached permanent chosen to unattach is unattached before mana abilities can move it.
    if paid_card::of_entry(t, top(s)) || unattach_from_source::of_entry(t, top(s)) {
        return false;
    }
    activation_payment::needs_planner(t)
        && top(s).ability_in(t).is_some_and(|ability| {
            let cost = ability.cost();
            activation_payment::takes_objects(t, cost)
                || (activation_payment::has_rule(t) && activation_payment::mana_before_parts(cost))
        })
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
fn parts_share_enough<L: Layout>(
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
            let cards = candidates_casting(s, t, player, slot, face, *action, chosen);
            counted[len] = (chosen.zone, u32::from(n), cards);
            len += 1;
        }
        // Its own cards are settled, so another part must find others.
        if matches!(part, CostPart::ExileTopOfGraveyard { .. })
            && len < MOST
            && let words = s.words_as_spell(slot)
            && let Some(cards) = super::graveyard_top::cards(s, t, player, Some(slot), part, &words)
        {
            counted[len] = (Zone::Graveyard, s.unstacked(cards).count(), cards);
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
