//! Mana payment for an activation when the game can grant a spending permission.
//!
//! Implements: CR 609.4b

use vellum_card::LentSpending;
use vellum_card::mana::{HybridCounts as _, SymbolCount};
use vellum_kernel::Number as _;
use vellum_kernel::UnsignedNumber as _;
use vellum_kernel::layout::PaymentCost;

use crate::bitboard::Bitboard;
use crate::card::{Ability, Chosen, Cost, CostAction, CostPart, ManaCost, Measure, Words};
use crate::continuous::rule_change::{self, SpendsToActivate, color_as};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::mana::toll::Toll;
use crate::mana::{self, Paying, Plans};
use crate::replacement::event::Sink;
use crate::state::{Casting, ObjectRef, RuleKind, StackEntry, StackItem, State, Zone};
use crate::table::{Capability, GameTable};

use super::added_part::Owed;
use super::cost_choice::parts_payable;
use super::costs::spent_by_entry;
use super::outlets::simulate;
use super::owed;
use super::parts;

mod payable;
pub(super) use payable::float_for_untaps;

/// A chosen permanent-removing part paid after mana: a sacrifice, an exile, a return to hand
/// (ninjutsu's), craft's materials, or counters taken from among permanents, which a mana ability
/// that removes counters could take first, or one that untaps permanents.
#[derive(Clone, Copy)]
enum ChosenRemoval {
    Sacrifice(&'static Chosen),
    Exile(&'static Chosen),
    Return(&'static Chosen),
    Materials(&'static Chosen),
    Counters(CostAction, &'static Chosen),
    /// Tapped permanents untapped (see CR 701.26b), which a mana ability may tap first, and what the
    /// cost does to the ability's source, which decides whether that may be one of them.
    Untap(&'static Chosen, parts::SourceStatus),
    /// A choice of costs, and the alternative chosen once the ability is announced.
    OneOf(&'static [Cost], Option<u8>),
}

impl ChosenRemoval {
    /// Whether tapping permanents changes nothing about whether it can be paid: it counts them
    /// by a filter that reads neither whether they are tapped nor their power or toughness.
    fn survives_taps(self) -> bool {
        let counts = |chosen: &Chosen| {
            matches!(
                chosen.measure,
                Measure::Count(_)
                    | Measure::AtLeast(_)
                    | Measure::All
                    | Measure::DifferentNames(_)
                    | Measure::EachOf(_)
                    | Measure::SharedCardType(_)
                    | Measure::TotalManaValueX
            ) && !chosen.filter.reads_tapped_or_size()
        };
        match self {
            Self::Sacrifice(chosen)
            | Self::Exile(chosen)
            | Self::Return(chosen)
            | Self::Materials(chosen) => counts(chosen),
            // A plan that only taps permanents may still remove counters for its mana.
            // Tapping permanents is what lets an untap be paid.
            Self::Counters(..) | Self::Untap(..) => false,
            Self::OneOf(costs, _) => costs.iter().flat_map(Cost::parts).all(|part| {
                matches!(part, CostPart::Chosen(action, chosen)
                    if !matches!(action, CostAction::Tap | CostAction::RemoveCounter(_) | CostAction::RemoveCountersFromOne)
                        && counts(chosen))
            }),
        }
    }
}

/// What one mana pays of a cost, as a cost of its own, and what is then left of the cost.
type UnitPaid<L> = (PaymentCost<L>, PaymentCost<L>);

/// Cards the ability's cost discards at random after every other part of it is paid.
#[derive(Clone, Copy)]
enum RandomDiscard {
    /// A fixed number of cards ([`CostPart::DiscardAtRandom`]).
    Fixed(u8),
    /// X cards ([`CostPart::DiscardAtRandomX`]), using the ability's announced X.
    X,
}

/// The ability's source and the permanent reserved for an ordinary part of its cost.
#[allow(
    clippy::struct_excessive_bools,
    reason = "each says one thing about the cost that has no other form"
)]
pub(super) struct ActivationPayment<L: Layout> {
    pub source: ObjectRef<L>,
    pub player: Seat,
    pub exclude: Bitboard<L::Slot>,
    needs_source: bool,
    excludes_source: bool,
    removal: Option<(ChosenRemoval, Words)>,
    /// The part that exiles cards from the player's graveyard, in a game where a mana ability
    /// may exile them first ([`Capability::CardOutlet`]).
    graveyard: Option<(Chosen, Words)>,
    /// The part that discards chosen cards, exiles them from the hand or reveals X of them, in a game where a card in the hand makes mana
    /// ([`Capability::HandMana`]) or a mana ability may take it ([`Capability::CardOutlet`]).
    hand: Option<(CostAction, &'static Chosen, Words)>,
    /// Cards the cost discards at random after the mana and every other part are paid
    /// ([`CostPart::DiscardAtRandom`] or [`CostPart::DiscardAtRandomX`]).
    random_discard: Option<RandomDiscard>,
    /// Whether the cards of `graveyard` and `hand` are taken before the mana is paid
    /// ([`parts::mana_before_parts`]), so that a plan has nothing left to keep for them.
    cards_first: bool,
    /// The life and energy the ability's cost still takes once its mana is paid ([`owed`]).
    owes: Toll,
    /// Whether it activates an exhaust ability not begun yet ([`Paying::activating_ability`]).
    exhausts: bool,
    /// Whether it activates an ability of an artifact ([`Paying::beginning`]).
    begins_artifact: bool,
    /// The permanents its cost moves, which no mana ability may ([`Paying::sparing`]).
    moved: Option<(L::Slot, L::Slot)>,
    /// Whether the ability's cost has `{X}` ([`Paying::with_x`]) or `{C}`
    /// ([`Paying::with_colorless`]) in it.
    contains_x: bool,
    contains_colorless: bool,
    /// Whether the ability's cost has {S}, so that the payment asks what made its mana.
    contains_snow: bool,
    /// Whether it is an ability that some mana names ([`Paying::activating`]).
    keyworded: mana::Keyworded,
    /// Which mana may be spent as though it were mana of any color to activate the ability, if it was
    /// lent so ([`vellum_card::Lends::spending`], see CR 609.4b).
    lent_spending: Option<LentSpending>,
    /// The X announced for the ability, or the one asked about, which a part paid with objects
    /// of total mana value X ([`Measure::TotalManaValueX`]) must come to.
    x: u64,
    /// What the ability reads of the mana spent to activate it ([`Paying::reads`]).
    reads: mana::MarksRead,
    /// What other permanents add to the cost, which is paid after the mana too.
    added: Option<Box<Owed<L>>>,
}

impl<L: Layout> ActivationPayment<L> {
    #[allow(
        clippy::inline_always,
        reason = "Callgrind counted more than 100,000 instructions when the rollout called this guard out of line"
    )]
    #[inline(always)]
    pub(super) fn of_entry(
        s: &State<L>,
        t: &GameTable,
        entry: &StackEntry<L>,
        cost: PaymentCost<L>,
        c: &Casting<L>,
    ) -> Option<Self> {
        let StackItem::Activated { of, .. } = entry.item else {
            return None;
        };
        // With {0} paid for the whole cost, only generic mana is left, which any mana pays.
        if !needs_planner(t) || c.pays_nothing() {
            return None;
        }
        Self::for_entry(
            s,
            t,
            entry,
            of.source?,
            cost,
            c.cost_choice(),
            c.lent_spending(),
            Owed::of_entry(s, t, entry, c),
        )
    }

    #[cold]
    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    fn for_entry(
        s: &State<L>,
        t: &GameTable,
        entry: &StackEntry<L>,
        source: ObjectRef<L>,
        cost: PaymentCost<L>,
        choice: Option<u8>,
        lent_spending: Option<LentSpending>,
        added: Option<Box<Owed<L>>>,
    ) -> Option<Self> {
        let ability = entry.ability_in(t)?;
        let has_removal = takes_objects(t, ability.cost());
        let any_color_applies = lent_spending.is_some() || has_spending_rule(t);
        if !has_removal && added.is_none() && (!any_color_applies || !has_symbols(cost)) {
            return None;
        }
        let mut payment = Self::new(
            source,
            entry.controller(),
            spent_by_entry(s, t, entry),
            ability,
            s.entry_words(entry),
        )
        .with_lent_spending(lent_spending)
        .choosing(choice)
        .adding(added);
        payment.cards_first = !parts::mana_before_parts(s, t);
        payment.owes = owed::after_mana(s, t, entry);
        let paying = Paying::entry(s, t, entry, false);
        payment.moved = paying.moved();
        payment.reads = paying.reads();
        Some(payment.with_x(entry.x.to_u64()))
    }

    pub(super) fn new(
        source: ObjectRef<L>,
        player: Seat,
        exclude: Bitboard<L::Slot>,
        ability: &Ability,
        words: Words,
    ) -> Self {
        let cost = ability.cost();
        let materials = cost.materials();
        let removal = cost
            .chosen_sacrifice()
            .map(ChosenRemoval::Sacrifice)
            .or_else(|| cost.chosen_exile().map(ChosenRemoval::Exile))
            .or_else(|| cost.chosen_return().map(ChosenRemoval::Return))
            .or_else(|| materials.map(ChosenRemoval::Materials))
            .or_else(|| {
                let source = parts::SourceStatus::of(cost);
                (cost.chosen_untap()).map(|chosen| ChosenRemoval::Untap(chosen, source))
            })
            .or_else(|| {
                cost.parts().iter().find_map(|part| {
                    let CostPart::Chosen(
                        action @ (CostAction::RemoveCounter(_) | CostAction::RemoveCountersFromOne),
                        chosen,
                    ) = part
                    else {
                        return None;
                    };
                    Some(ChosenRemoval::Counters(*action, chosen))
                })
            })
            .or_else(|| {
                let costs = super::cost_choice::among(cost.parts());
                (!costs.is_empty()).then_some(ChosenRemoval::OneOf(costs, None))
            })
            .map(|part| (part, words));
        Self {
            source,
            player,
            exclude,
            needs_source: needs_source(cost)
                || (removal.is_some()
                    && (cost.does(CostAction::Tap) || cost.does(CostAction::Sacrifice)))
                || materials.is_some(),
            excludes_source: cost.does(CostAction::Sacrifice)
                || cost.does(CostAction::ReturnToHand),
            removal,
            graveyard: cost.parts().iter().find_map(|part| {
                if let CostPart::Chosen(CostAction::Exile, chosen) = part
                    && chosen.zone == Zone::Graveyard
                    // The card that settles X was chosen already, and is among `exclude`.
                    && !ability.takes_x_from_cost()
                {
                    Some((*chosen, words))
                } else {
                    // Whichever cards are on top once the mana is made, it takes as many.
                    part.top_of_graveyard().map(|chosen| (chosen, words))
                }
            }),
            hand: cost.parts().iter().find_map(|part| {
                // The card that settles X was chosen already, and is among `exclude`.
                if let CostPart::Chosen(action, chosen) = part
                    && part.needs_hand_cards()
                    && !ability.takes_x_from_cost()
                {
                    Some((*action, chosen, words))
                } else {
                    None
                }
            }),
            random_discard: cost.parts().iter().find_map(|part| {
                if let CostPart::DiscardAtRandom(n @ 1..) = part {
                    Some(RandomDiscard::Fixed(*n))
                } else if *part == CostPart::DiscardAtRandomX {
                    Some(RandomDiscard::X)
                } else {
                    None
                }
            }),
            cards_first: false,
            owes: Toll::NONE,
            exhausts: false,
            begins_artifact: false,
            moved: None,
            contains_x: cost.mana.x > 0,
            contains_colorless: mana::has_colorless_symbol(&cost.mana),
            contains_snow: cost.mana.snow() > 0,
            keyworded: mana::Keyworded::of(ability),
            lent_spending: None,
            x: 0,
            reads: mana::MarksRead::default(),
            added: None,
        }
    }

    /// This payment with what other permanents add to the ability's cost.
    pub(super) fn adding(mut self, added: Option<Box<Owed<L>>>) -> Self {
        self.added = added;
        self
    }

    /// This payment for an ability lent so that `lent_spending` pays for it
    /// ([`vellum_card::Lends::spending`]).
    pub(super) const fn with_lent_spending(mut self, lent_spending: Option<LentSpending>) -> Self {
        self.lent_spending = lent_spending;
        self
    }

    /// This payment with the alternative at `choice` of the ability's choice of costs, or with none
    /// chosen yet.
    pub(super) const fn choosing(mut self, choice: Option<u8>) -> Self {
        if let Some((ChosenRemoval::OneOf(_, chosen), _)) = &mut self.removal {
            *chosen = choice;
        }
        self
    }

    /// This payment with `x` as the ability's X.
    pub(super) const fn with_x(mut self, x: u64) -> Self {
        self.x = x;
        self
    }

    /// This payment before any part of the cost is paid, which owes what `paying` does.
    pub(super) fn owing(mut self, paying: Paying<L>) -> Self {
        self.owes = paying.owes_all();
        self.exhausts = paying.exhausts;
        self.begins_artifact = paying.begins_artifact;
        self.moved = paying.moved();
        self.reads = paying.reads();
        self
    }

    /// Whether the cost untaps permanents its payer chooses.
    fn untaps(&self) -> bool {
        matches!(self.removal, Some((ChosenRemoval::Untap(..), _)))
    }

    fn paying(&self, s: &State<L>, t: &GameTable) -> Paying<L> {
        let paying = Paying::activating(s, t, self.source.slot, self.keyworded);
        let paying = (paying.owing_all(self.owes))
            .exhausting(self.exhausts)
            .with_artifact_begun(self.begins_artifact)
            .with_x(self.contains_x)
            .with_colorless(self.contains_colorless)
            .asking_snow(t, self.contains_snow)
            .reading_as(self.reads)
            .setting_permanents_apart(self.untaps());
        match self.moved {
            Some((one, other)) => paying.sparing(one, other),
            None => paying,
        }
    }

    /// Cost matching follows [CR 609.4b]: "this affects only how the player may pay a cost. It doesn't change
    /// that cost, and it doesn't change what mana was actually spent to pay that cost."
    ///
    /// See [CR 611.3b]: "The effect applies at all times that the permanent generating it is
    /// on the battlefield" and see [CR 601.2g]: "Mana abilities must be activated before costs
    /// are paid." An outlet's sacrifice can therefore end the permission before spending.
    ///
    /// [CR 609.4b]: https://yawgatog.com/resources/magic-rules/#R6094b
    /// [CR 611.3b]: https://yawgatog.com/resources/magic-rules/#R6113b
    /// [CR 601.2g]: https://yawgatog.com/resources/magic-rules/#R6012g
    fn spends(&self, s: &State<L>, t: &GameTable) -> SpendsToActivate {
        if s.permanent(self.source).is_none() {
            return rule_change::spends_for_anything(s, t, self.player);
        }
        rule_change::spends_to_activate(s, t, self.player, self.source.slot)
            .or_lent(self.lent_spending)
    }

    fn matching_cost(
        &self,
        s: &State<L>,
        t: &GameTable,
        cost: PaymentCost<L>,
    ) -> Result<(SpendsToActivate, PaymentCost<L>), Full> {
        let spends = self.spends(s, t);
        Ok((spends, Self::matched(spends, cost)?))
    }

    /// `cost` as [`SpendsToActivate::matched`] makes it, of a payment that may be larger than a
    /// printed cost.
    pub(super) fn matched(
        spends: SpendsToActivate,
        cost: PaymentCost<L>,
    ) -> Result<PaymentCost<L>, Full> {
        let mut symbols = [L::Mana::ZERO; 6];
        match spends {
            SpendsToActivate::AsPrinted => return Ok(cost),
            SpendsToActivate::ColorAs { from, to } => return Ok(cost.with_color_as(from, to)),
            SpendsToActivate::FromColor(color) => return Ok(cost.with_color_as_any(color)),
            SpendsToActivate::OnlyAs(color) => return Ok(cost.paid_only_as(color)),
            SpendsToActivate::AnyColor => symbols[5] = cost.symbols[5],
            SpendsToActivate::AnyType => {}
        }
        // No effect lets other mana pay {S}, which is no type of mana (see CR 107.4h).
        let kept = symbols[5].to_u64() + u64::from(cost.snow());
        let any = i64::try_from(cost.payment_symbols() - kept).map_err(|_| Full::here())?;
        let generic = cost
            .generic
            .to_i64()
            .checked_add(any)
            .and_then(L::Mana::try_from_i64)
            .ok_or_else(Full::here)?;
        Ok(ManaCost {
            generic,
            symbols,
            hybrid: Default::default(),
            x: cost.x,
        }
        .with_snow(cost.snow()))
    }

    #[cold]
    #[inline(never)]
    pub(super) fn plans(
        &self,
        s: &State<L>,
        t: &GameTable,
        sink: &mut Sink<L>,
        cost: &mut PaymentCost<L>,
        greedy: bool,
    ) -> Result<Plans<L>, Full> {
        let printed = *cost;
        let (spends, matched) = self.matching_cost(s, t, printed)?;
        let as_printed = |cost: &mut PaymentCost<L>, sink: &mut Sink<L>| {
            let (paying, exclude) = (self.paying(s, t), self.exclude);
            mana::plans_matching(s, t, self.player, cost, exclude, paying, |cost| {
                self.plans_matching(s, t, sink, cost, cost, greedy)
            })
        };
        // Mana is spent as mana of its own color where that pays the cost.
        if let SpendsToActivate::ColorAs { from, .. } = spends
            && color_as::own_color_first(s, self.player, from)
        {
            let plans = as_printed(cost, sink)?;
            if !plans.is_empty() {
                return Ok(plans);
            }
            *cost = printed;
        }
        // The first way is `matched`, and nearly always the only one, so the rollout allocates no
        // list for it.
        let several =
            (spends.ways(matched).nth(1)).map(|_| spends.ways(matched).collect::<Vec<_>>());
        let ways = (several.as_deref()).unwrap_or(std::slice::from_ref(&matched));
        if ways != [printed] {
            let (player, exclude, paying) = (self.player, self.exclude, self.paying(s, t));
            let mut paid = matched;
            let plans =
                mana::plans_among(s, t, player, &mut paid, ways, exclude, paying, &mut |way| {
                    self.plans_matching(s, t, sink, printed, way, greedy)
                })?;
            if !plans.is_empty() {
                *cost = paid;
                return Ok(plans);
            }
            if spends.limits() {
                return Ok(plans);
            }
        }
        // A source that ends the permission might have been assigned an off-color by the
        // relaxed matcher. Give it a chance to produce the printed color.
        as_printed(cost, sink)
    }

    fn plans_matching(
        &self,
        s: &State<L>,
        t: &GameTable,
        sink: &mut Sink<L>,
        cost: PaymentCost<L>,
        matched: PaymentCost<L>,
        greedy: bool,
    ) -> Result<Plans<L>, Full> {
        let paying = self.paying(s, t);
        let keeps_others = self.removal.is_none()
            && self.hand.is_none()
            && self.random_discard.is_none()
            && self.added.is_none();
        if matched == cost && !self.needs_source && keeps_others {
            return mana::plans(s, t, sink, self.player, cost, self.exclude, greedy, paying);
        }
        // A plan that only taps permanents and spends mana leaves the other costs as payable as
        // they are now, when what they choose reads nothing tapping changes: ask once, without
        // copying the state for each plan. Then two plans that sacrifice, exile or pay life for
        // the same sources leave them equally payable too, however many lands each taps: ask
        // once for each.
        let taps_alone = matched == cost && self.taps_keep_other_costs();
        let mut before = None;
        let mut by_changes = mana::ByChanges::new();
        mana::plans_accepting::<L, false, true>(
            s,
            t,
            sink,
            self.player,
            matched,
            self.exclude,
            greedy,
            paying,
            |sources, plan| {
                if taps_alone && sources.only_taps(plan) {
                    return Ok(*before.get_or_insert_with(|| self.other_costs_available(s, t)));
                }
                let check = || {
                    let mut spent = [L::Mana::ZERO; 6];
                    let after = simulate(s, t, |after, sink| {
                        spent = mana::pay_from_sources(
                            after,
                            t,
                            sink,
                            self.player,
                            matched,
                            sources,
                            plan,
                            paying,
                        )?;
                        Ok(())
                    })?;
                    Ok(self.other_costs_available(&after, t)
                        && (matched == cost
                            || self.spends(&after, t).is_changed()
                            || mana::amounts_pay(spent, cost)))
                };
                if taps_alone {
                    by_changes.answer(sources, plan, check)
                } else {
                    check()
                }
            },
        )
    }

    /// Whether tapping permanents for mana cannot change whether the costs other than mana can
    /// be paid ([`ChosenRemoval::survives_taps`]).
    fn taps_keep_other_costs(&self) -> bool {
        (self.removal).is_none_or(|(part, _)| part.survives_taps())
            && self.added.as_deref().is_none_or(Owed::survives_taps)
    }

    fn other_costs_available(&self, s: &State<L>, t: &GameTable) -> bool {
        (!self.needs_source || s.permanent(self.source).is_some())
            && self.added.as_ref().is_none_or(|added| added.payable(s, t))
            && self.removal.is_none_or(|(part, words)| match part {
                // X was announced, so a mana ability may not sacrifice one of the last X.
                ChosenRemoval::Sacrifice(chosen) if chosen.measure == Measure::ExactlyX => {
                    let (player, source) = (self.player, self.source.slot);
                    let sacrifice = CostAction::Sacrifice;
                    let able =
                        parts::candidates_through(s, t, player, source, sacrifice, chosen, words);
                    s.each_token(able).count() >= self.x
                }
                ChosenRemoval::Sacrifice(chosen) => {
                    let chosen = Chosen {
                        other: chosen.other || self.excludes_source,
                        ..*chosen
                    };
                    parts::payable_through(
                        s,
                        t,
                        self.player,
                        self.source.slot,
                        CostAction::Sacrifice,
                        &chosen,
                        words,
                    )
                }
                ChosenRemoval::Exile(chosen) if chosen.measure == Measure::TotalManaValueX => {
                    let (player, source) = (self.player, self.source.slot);
                    let exile = CostAction::Exile;
                    let able =
                        parts::candidates_through(s, t, player, source, exile, chosen, words);
                    parts::reaches_total(s, t, able, self.x)
                }
                ChosenRemoval::Exile(chosen) => parts::payable_through(
                    s,
                    t,
                    self.player,
                    self.source.slot,
                    CostAction::Exile,
                    chosen,
                    words,
                ),
                ChosenRemoval::Return(chosen) => parts::payable_through(
                    s,
                    t,
                    self.player,
                    self.source.slot,
                    CostAction::ReturnToHand,
                    chosen,
                    words,
                ),
                // X was announced, so a mana ability may not take one of the last X counters.
                ChosenRemoval::Counters(action, chosen) if chosen.measure == Measure::ExactlyX => {
                    let (player, source) = (self.player, self.source.slot);
                    let able =
                        parts::candidates_through(s, t, player, source, action, chosen, words);
                    parts::most_x(s, t, able, action) >= self.x
                }
                ChosenRemoval::Counters(action, chosen) => {
                    let (player, source) = (self.player, self.source.slot);
                    parts::payable_through(s, t, player, source, action, chosen, words)
                }
                ChosenRemoval::Untap(chosen, status) => {
                    let (player, source) = (self.player, self.source.slot);
                    parts::untap_payable(s, t, player, source, chosen, words, status)
                }
                ChosenRemoval::Materials(chosen) => {
                    parts::materials_payable(s, t, self.player, self.source.slot, chosen, words)
                }
                ChosenRemoval::OneOf(costs, chosen) => {
                    let payable =
                        |cost| parts_payable(s, t, self.player, self.source.slot, cost, words);
                    if let Some(chosen) = chosen {
                        payable(&costs[usize::from(chosen)])
                    } else {
                        // The mana asked about is the least of any alternative that can be paid
                        // ([`super::cost_choice::least_ability_cost`]), so only one that asks no
                        // more than the least is paid with it.
                        let least = costs.iter().map(|cost| cost.mana.mana_value()).min();
                        (costs.iter())
                            .any(|cost| Some(cost.mana.mana_value()) == least && payable(cost))
                    }
                }
            })
            && (self.cards_first || self.cards_available(s, t))
            // Random discard is paid last after mana even when chosen cards are paid first
            // (see CR 601.2h), so a mana ability may never spend its last required card.
            && self.random_discard_available(s)
    }

    /// Whether the player still has enough cards in hand for a random-discard part of the cost.
    fn random_discard_available(&self, s: &State<L>) -> bool {
        self.random_discard.is_none_or(|discard| {
            let n = match discard {
                RandomDiscard::Fixed(n) => u64::from(n),
                RandomDiscard::X => self.x,
            };
            parts::random_discard_covers(s, self.player, self.source.slot, n)
        })
    }

    /// Whether the cards the cost takes from the graveyard and the hand are there to take.
    fn cards_available(&self, s: &State<L>, t: &GameTable) -> bool {
        self.graveyard.is_none_or(|(chosen, words)| {
            let (player, source) = (self.player, self.source.slot);
            parts::payable_through(s, t, player, source, CostAction::Exile, &chosen, words)
        }) && self.hand.is_none_or(|(action, chosen, words)| {
            let (player, source) = (self.player, self.source.slot);
            // X was announced, so a mana ability may not take one of the last X cards.
            if chosen.measure == Measure::ExactlyX {
                let able = parts::candidates_through(s, t, player, source, action, chosen, words);
                return s.each_token(able).count() >= self.x;
            }
            parts::payable_through(s, t, player, source, action, chosen, words)
        })
    }
}

#[inline]
pub(super) fn has_rule(t: &GameTable) -> bool {
    has_spending_rule(t) || t.can(Capability::LentAnyColor)
}

#[inline]
fn has_spending_rule(t: &GameTable) -> bool {
    !t.rules_of(RuleKind::SpendAsAnyColor).is_empty()
        || !t.rules_of(RuleKind::SpendAsAnyColorForAnything).is_empty()
}

/// Whether `cost` has a symbol that a rule change may let mana of another kind pay: a colored or
/// hybrid one, or a `{C}` ([`SpendsToActivate::AnyType`]). Not `{S}`, which no such rule changes.
pub(super) fn has_symbols(
    cost: ManaCost<impl vellum_kernel::UnsignedNumber, impl SymbolCount>,
) -> bool {
    cost.hybrid.has_pairs()
        || cost.hybrid.has_monocolored()
        || cost
            .symbols
            .iter()
            .any(|&n| n != <_ as SymbolCount>::NO_SYMBOLS)
}

#[inline]
pub(super) fn needs_planner(t: &GameTable) -> bool {
    has_rule(t)
        || t.can_either(Capability::ActivationSacrifice, Capability::CardOutlet)
        || t.can(Capability::HandMana)
}

/// Whether paying `cost` takes objects that a mana ability of the same payment could take
/// first, so that both must be payable together and the mana is paid first: permanents
/// ([`Cost::moves_chosen`]), or cards of a graveyard or hand in a game with a mana ability that takes them.
#[inline]
pub(super) fn takes_objects(t: &GameTable, cost: &Cost) -> bool {
    cost.moves_chosen()
        || (t.can(Capability::CardOutlet) && cost.takes_from_graveyard())
        || (t.can_either(Capability::HandMana, Capability::CardOutlet) && cost.takes_from_hand())
}

/// An ability may need funding first when the objects it sacrifices can produce that mana.
/// Chosen objects that pay a tap cost must still be untapped.
pub(super) fn mana_before_parts(cost: &Cost) -> bool {
    has_symbols(cost.mana)
        && (!cost.chooses()
            || matches!(
                cost.measure(),
                Some(Measure::ForGeneric(_) | Measure::ForMana)
            ))
}

/// Removing or changing counters still needs the permanent after the mana is spent.
fn needs_source(cost: &Cost) -> bool {
    mana_before_parts(cost)
        && (cost.is_loyalty() || cost.removes().is_some() || cost.removes_counted().is_some())
}
