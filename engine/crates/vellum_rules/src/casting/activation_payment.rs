//! Mana payment for an activation when the game can grant a spending permission.
//!
//! Implements: CR 609.4b

use vellum_card::mana::{HybridCounts as _, SymbolCount};
use vellum_kernel::Number as _;
use vellum_kernel::UnsignedNumber as _;
use vellum_kernel::layout::PaymentCost;

use crate::bitboard::Bitboard;
use crate::card::{
    Ability, Chosen, Cost, CostAction, CostPart, ManaColor, ManaCost, Measure, Words,
};
use crate::continuous::rule_change::{self, SpendsToActivate};
use crate::decision::{OPTIONS, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::mana::toll::Toll;
use crate::mana::{self, Funds, Paying, Plans};
use crate::replacement::event::Sink;
use crate::state::{Casting, ObjectRef, RuleKind, StackEntry, StackItem, State, Zone};
use crate::table::{Capability, GameTable};

use super::cost_choice::parts_payable;
use super::costs::spent_by_entry;
use super::outlets::{self, simulate};
use super::owed;
use super::parts;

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
    /// Whether the ability was lent with [`vellum_card::Lends::ActivatedAnyColor`], letting mana
    /// be spent as though it were mana of any color to activate it (see CR 609.4b).
    lent_any_color: bool,
    /// The X announced for the ability, or the one asked about, which a part paid with objects
    /// of total mana value X ([`Measure::TotalManaValueX`]) must come to.
    x: u64,
    /// What the ability reads of the mana spent to activate it ([`Paying::reads`]).
    reads: mana::MarksRead,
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
            c.lent_any_color(),
        )
    }

    #[cold]
    #[inline(never)]
    fn for_entry(
        s: &State<L>,
        t: &GameTable,
        entry: &StackEntry<L>,
        source: ObjectRef<L>,
        cost: PaymentCost<L>,
        choice: Option<u8>,
        lent_any_color: bool,
    ) -> Option<Self> {
        let ability = entry.ability_in(t)?;
        let has_removal = takes_objects(t, ability.cost());
        let any_color_applies = lent_any_color || has_spending_rule(t);
        if !has_removal && (!any_color_applies || !has_symbols(cost)) {
            return None;
        }
        let mut payment = Self::new(
            source,
            entry.controller(),
            spent_by_entry(s, t, entry),
            ability,
            s.entry_words(entry),
        )
        .with_lent_any_color(lent_any_color)
        .choosing(choice);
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
            cards_first: false,
            owes: Toll::NONE,
            exhausts: false,
            begins_artifact: false,
            moved: None,
            contains_x: cost.mana.x > 0,
            contains_colorless: mana::has_colorless_symbol(&cost.mana),
            contains_snow: cost.mana.snow() > 0,
            keyworded: mana::Keyworded::of(ability),
            lent_any_color: false,
            x: 0,
            reads: mana::MarksRead::default(),
        }
    }

    /// This payment for an ability lent with [`vellum_card::Lends::ActivatedAnyColor`].
    pub(super) const fn with_lent_any_color(mut self, lent_any_color: bool) -> Self {
        self.lent_any_color = lent_any_color;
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
        let spends = rule_change::spends_to_activate(s, t, self.player, self.source.slot);
        if self.lent_any_color {
            spends.max(SpendsToActivate::AnyColor)
        } else {
            spends
        }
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
            SpendsToActivate::FromColor(color) => return Ok(cost.with_color_as_any(color)),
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
        }
        // A source that ends the permission might have been assigned an off-color by the
        // relaxed matcher. Give it a chance to produce the printed color.
        let (paying, exclude) = (self.paying(s, t), self.exclude);
        mana::plans_matching(s, t, self.player, cost, exclude, paying, |cost| {
            self.plans_matching(s, t, sink, cost, cost, greedy)
        })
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
        let keeps_others = self.removal.is_none() && self.hand.is_none();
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
    }

    fn other_costs_available(&self, s: &State<L>, t: &GameTable) -> bool {
        (!self.needs_source || s.permanent(self.source).is_some())
            && self.removal.is_none_or(|(part, words)| match part {
                // X was announced, so a mana ability may not sacrifice one of the last X.
                ChosenRemoval::Sacrifice(chosen) if chosen.measure == Measure::ExactlyX => {
                    let (player, source) = (self.player, self.source.slot);
                    let sacrifice = CostAction::Sacrifice;
                    let able =
                        parts::candidates_through(s, t, player, source, sacrifice, chosen, words);
                    s.count_objects(able) >= self.x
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
                return s.count_objects(able) >= self.x;
            }
            parts::payable_through(s, t, player, source, action, chosen, words)
        })
    }

    #[cold]
    #[inline(never)]
    pub(super) fn payable(
        &self,
        s: &State<L>,
        t: &GameTable,
        cost: PaymentCost<L>,
    ) -> Result<bool, Full> {
        self.payable_within(s, t, cost, outlets::most_activations::<L>(cost))
    }

    /// [`Self::payable`] with at most `activations` outlet activations before the payment.
    fn payable_within(
        &self,
        s: &State<L>,
        t: &GameTable,
        cost: PaymentCost<L>,
        activations: u64,
    ) -> Result<bool, Full> {
        // The mana abilities may tap the permanents the cost untaps, so they are asked for only
        // after the mana.
        if !self.untaps() && !self.other_costs_available(s, t) {
            return Ok(false);
        }
        let mut matched = cost;
        if !self
            .plans(s, t, &mut Sink::off(), &mut matched, true)?
            .is_empty()
        {
            return Ok(true);
        }
        if activations == 0 || !t.can(Capability::PricedMana) {
            return Ok(false);
        }
        let keeps = |after: &State<L>, cost| self.payable_within(after, t, cost, activations - 1);
        outlets::payable_through(
            s,
            t,
            self.player,
            cost,
            self.exclude,
            self.paying(s, t),
            &keeps,
        )
    }

    /// Reuses the decision's funds for a payment in the printed colors. Reserve the
    /// activation's source if a later part needs it. That payment still works if making
    /// its mana ends the permission to use other colors.
    ///
    /// With no rich sources or source with an alternative sacrifice ability, the funds
    /// also rule out a cost they cannot cover, even with the spending permission applied.
    ///
    /// Where the payment does not fit the layout, the answer is assumed
    /// ([`mana::assumed_payable`]), so that the game widens before it offers the ability.
    #[cold]
    #[inline(never)]
    pub(super) fn payable_with_funds(
        &self,
        s: &State<L>,
        t: &GameTable,
        funds: &Funds<L>,
        cost: PaymentCost<L>,
    ) -> bool {
        if self.removal.is_some() || self.graveyard.is_some() || self.hand.is_some() {
            return self
                .payable(s, t, cost)
                .unwrap_or_else(|_| mana::assumed_payable());
        }
        let mut reserve = self.exclude;
        if self.needs_source {
            reserve.insert(self.source.slot);
        }
        // Mana whose restriction pays for everything but other spells pays for this ability
        // too; in a game whose cards make no such mana, `NOTHING` reads no restriction.
        let paying = self.paying(s, t);
        // The funds don't say which of their mana a snow source makes.
        let counted = !paying.is_limited();
        if counted
            && (funds.pays(s, t, cost, reserve)
                || (paying.reads_restrictions(t)
                    && funds.pays_restricted(s, t, cost, reserve, paying)))
        {
            return true;
        }
        if counted
            && !t.can_either(Capability::PricedMana, Capability::ManaChanges)
            && !t.can(Capability::SacrificeAlternative)
            && let Ok((spends, matched)) = self.matching_cost(s, t, cost)
            && ((!self.needs_source && spends.ways(matched).all(|way| way == cost))
                || !(spends.ways(matched)).any(|way| funds.pays(s, t, way, self.exclude)))
        {
            return false;
        }
        self.payable(s, t, cost)
            .unwrap_or_else(|_| mana::assumed_payable())
    }

    /// Ask for mana abilities until a whole payment is possible from the pool. Choosing
    /// a pool unit commits to spending that mana before taking any further actions.
    #[cold]
    #[inline(never)]
    pub(super) fn manual_options(
        &self,
        s: &State<L>,
        t: &GameTable,
        printed: PaymentCost<L>,
        remaining: PaymentCost<L>,
    ) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
        let funding = remaining == printed;
        let mut out: L::Queue<Opt<L>, OPTIONS> = Default::default();
        // Spending from the pool ends the mana abilities, one of which may still have to tap a
        // permanent that the cost untaps.
        let spends = !self.untaps() || self.other_costs_available(s, t);
        for color in ManaColor::ALL.into_iter().filter(|_| spends) {
            if self.pool_unit(s, t, remaining, color)?.is_some() {
                out.push(Opt::Pool(color))?;
            }
        }
        if funding {
            self.funding_options(s, t, printed, &mut out)?;
        }
        Ok(out)
    }

    fn funding_options(
        &self,
        s: &State<L>,
        t: &GameTable,
        cost: PaymentCost<L>,
        out: &mut L::Queue<Opt<L>, OPTIONS>,
    ) -> Result<(), Full> {
        let fodder = if t.can(Capability::PricedMana) {
            let paying = self.paying(s, t);
            outlets::sacrificed(&mana::outlets_for(s, t, self.player, self.exclude, paying))
        } else {
            Bitboard::EMPTY
        };
        let candidates =
            mana::manual_candidates(s, t, self.player, ManaCost::NONE, self.paying(s, t), fodder)?;
        for &option in candidates.iter() {
            if matches!(option, mana::ManualOption::Pool(_))
                || (option.slot()).is_some_and(|slot| self.exclude.contains(slot))
            {
                continue;
            }
            let after = simulate(s, t, |after, sink| {
                mana::manual_float(after, t, sink, self.player, option)
            })?;
            if self.payable(&after, t, cost)? {
                out.push(option.into())?;
            }
        }
        if t.can(Capability::PricedMana) {
            let keeps = |after: &State<L>, cost| self.payable(after, t, cost);
            let paying = self.paying(s, t);
            let all = mana::outlets_for(s, t, self.player, self.exclude, paying);
            for ways in outlets::by_ability(&all) {
                if outlets::takes_any(s, t, ways, cost, &keeps)? {
                    out.push(outlets::activation(ways))?;
                }
            }
        }
        Ok(())
    }

    /// What one floating mana of `color` pays of `remaining`, as a cost of that one mana, and what
    /// is then left: the first part it may pay that leaves a rest which the other floating mana
    /// pays. `None` where there is none.
    ///
    /// Both keep their printed symbols, and what mana pays them is read again for each mana spent,
    /// so that the rest can be paid in every way that is still allowed. Only mana already in the pool
    /// is spent from then on ([`Self::manual_options`]), so nothing the payer does in between can end
    /// the permission.
    pub(super) fn pool_unit(
        &self,
        s: &State<L>,
        t: &GameTable,
        remaining: PaymentCost<L>,
        color: ManaColor,
    ) -> Result<Option<UnitPaid<L>>, Full> {
        let kind = color.index();
        let floating = mana::Floating::of(s, self.player, &self.paying(s, t));
        let spends = self.spends(s, t);
        for (unit, rest) in spends.paying_one(remaining, kind) {
            let Some(after) = floating.spending(kind, unit.snow() > 0) else {
                continue;
            };
            let matched = Self::matched(spends, rest)?;
            if spends.ways(matched).any(|way| after.pays(way)) {
                return Ok(Some((unit, rest)));
            }
        }
        Ok(None)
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
