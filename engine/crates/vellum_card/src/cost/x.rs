//! The X a cost has its player announce, and the parts of the cost that X is paid with.

use super::{Chosen, Cost, CostAction, CostPart, Measure, Removed, kinds};
use crate::counter::CounterKind;
use crate::filter::Filter;
use crate::ids::Zone;

impl CostPart {
    /// "Spend only colored mana on X. No more than one mana of each color may be spent this way.", of the
    /// {X} of a kicker cost, whose parts list it ([`crate::CastingOption::Kicker`]). So X is at most 5. The
    /// symbol still represents generic mana ([CR 107.4b]), so a cost reduction may take from it, once the
    /// other generic mana of the spell is gone. No card asks for colored mana with no limit on
    /// each color, so it is [`CostPart::SpendOnlyOnXColors`] of every color. Emblazoned Golem.
    ///
    /// [CR 107.4b]: https://yawgatog.com/resources/magic-rules/#R1074b
    pub const SPEND_ONE_OF_EACH_COLOR_ON_X: CostPart =
        CostPart::SpendOnlyOnXColors(crate::Colors::ALL);

    /// "Reveal X [filter] cards from your hand", X announced as the ability is activated
    /// ([`Measure::ExactlyX`]) and at most the number of such cards there, none included. The cards
    /// stay in the hand, and an effect reads X whatever becomes of them. Martyr of Ashes.
    pub const fn reveal_x(filter: Filter) -> CostPart {
        CostPart::Chosen(
            CostAction::Reveal,
            Chosen {
                zone: Zone::Hand,
                filter,
                other: false,
                measure: Measure::ExactlyX,
            },
        )
    }

    /// "X is the mana value of that card", of one of these cards in exile: its player chooses the card
    /// as X is announced, and it stays where it is. The filter says "with mana value X", and the
    /// ability is [`crate::Ability::x_from_cost`]. Its effect names the card
    /// [`crate::Objects::Paid`] of [`CostAction::Choose`]. Caller of the Untamed.
    pub const fn choose_exiled_x(filter: Filter) -> CostPart {
        CostPart::Chosen(
            CostAction::Choose,
            Chosen {
                zone: Zone::Exile,
                filter,
                other: false,
                measure: Measure::Count(1),
            },
        )
    }

    /// The cards in exile that it has its player choose among, without what says that X is their mana
    /// value, if it is [`CostPart::choose_exiled_x`]: "a card you exiled with cards named Caller of
    /// the Untamed".
    pub fn exiled_cards_chosen(&self) -> Option<Filter> {
        let CostPart::Chosen(CostAction::Choose, chosen) = self else {
            return None;
        };
        let filter = if let Filter::All(parts) = chosen.filter {
            (parts.iter().copied())
                .find(|part| part.equal_to_x().is_none())
                .unwrap_or(Filter::Any)
        } else {
            chosen.filter
        };
        self.chooses_exiled_x().then_some(filter)
    }

    /// Whether it is [`CostPart::choose_exiled_x`].
    pub const fn chooses_exiled_x(&self) -> bool {
        matches!(
            self,
            CostPart::Chosen(
                CostAction::Choose,
                Chosen {
                    zone: Zone::Exile,
                    ..
                }
            )
        )
    }

    /// Whether it is [`CostPart::reveal_x`].
    pub const fn reveals_x(&self) -> bool {
        matches!(
            self,
            CostPart::Chosen(
                CostAction::Reveal,
                Chosen {
                    zone: Zone::Hand,
                    measure: Measure::ExactlyX,
                    ..
                }
            )
        )
    }

    /// "Return X of these you control to their owner's hand", X announced as the spell is cast
    /// ([`Measure::ExactlyX`]) and at most the number of such permanents, none included. They are
    /// returned together. Only a spell's additional cost takes it. Infernal Harvest.
    pub const fn return_x_to_hand(filter: Filter) -> CostPart {
        CostPart::Chosen(
            CostAction::ReturnToHand,
            Chosen {
                zone: Zone::Battlefield,
                filter,
                other: false,
                measure: Measure::ExactlyX,
            },
        )
    }

    /// "Blight X" ([CR 701.68a]): the X -1/-1 counters its caster announces, all on one creature they
    /// control, which need not survive them. It is only a spell's additional cost. What the card says
    /// X can't be greater than is a rule change beside it ([`crate::RuleChange::spell_x_at_most`]).
    /// Soul Immolation.
    ///
    /// [CR 701.68a]: https://yawgatog.com/resources/magic-rules/#R70168a
    pub const fn blight_x() -> CostPart {
        CostPart::Chosen(
            CostAction::PutXCounters(CounterKind::MinusOne),
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::Types(crate::Types::CREATURE),
                other: false,
                measure: Measure::Count(1),
            },
        )
    }

    /// Whether it puts the announced X counters on one permanent, as [`CostPart::blight_x`] does.
    #[inline]
    pub const fn puts_x_counters(&self) -> bool {
        matches!(self, CostPart::Chosen(CostAction::PutXCounters(_), _))
    }

    /// Whether what its payer controls or has in hand bounds the X announced for it: X objects
    /// ([`CostPart::moves_x_objects`]), X cards at random, or X counters on one permanent.
    #[inline]
    pub const fn bounds_x(&self) -> bool {
        self.moves_x_objects()
            || self.puts_x_counters()
            || matches!(self, CostPart::DiscardAtRandomX)
    }

    /// Whether it needs cards of the player's hand that a mana ability of the same payment could
    /// take first: it discards cards (chosen or at random), exiles them from their hand or reveals
    /// X of them.
    pub const fn needs_hand_cards(&self) -> bool {
        matches!(
            self,
            CostPart::Chosen(CostAction::Discard, _)
                | CostPart::Chosen(
                    CostAction::Exile,
                    Chosen {
                        zone: Zone::Hand,
                        ..
                    }
                )
                | CostPart::DiscardAtRandom(1..)
                | CostPart::DiscardAtRandomX
        ) || self.reveals_x()
    }

    /// Whether this is "sacrifice X [filter]s" ([`CostPart::sacrifice_x`]), "discard X cards"
    /// ([`CostPart::discard_x`]), "return X [filter]s you control to their owner's hand"
    /// ([`CostPart::return_x_to_hand`]) or "exile X cards from your graveyard"
    /// ([`CostPart::exile_x_from_graveyard`]): the parts of a spell's additional cost that take exactly the
    /// announced X of its caster's objects ([`Measure::ExactlyX`]) and move them.
    #[inline]
    pub const fn moves_x_objects(&self) -> bool {
        matches!(
            self,
            CostPart::Chosen(
                CostAction::Sacrifice
                    | CostAction::Discard
                    | CostAction::ReturnToHand
                    | CostAction::Exile,
                Chosen {
                    measure: Measure::ExactlyX,
                    ..
                }
            )
        )
    }
}

impl crate::Face {
    /// The only kind of mana that may pay for the {X} of its mana cost
    /// ([`CostPart::SpendOnlyOnX`]).
    pub fn x_mana(&self) -> Option<crate::ManaColor> {
        Cost::of(self.cost, self.additional_cost).spend_only_on_x()
    }

    /// The two colors whose mana alone may pay for the {X} of its mana cost
    /// ([`CostPart::SpendOnlyOnXColors`]).
    pub fn x_colors(&self) -> Option<crate::Colors> {
        Cost::of(self.cost, self.additional_cost).spend_only_on_x_colors()
    }

    /// Whether the kicker {X} of a spell cast with `costs` takes one mana of each of several colors
    /// ([`CostPart::SPEND_ONE_OF_EACH_COLOR_ON_X`]).
    pub fn spends_one_of_each_color_on_x(&self, costs: crate::Castings) -> bool {
        (costs.indices())
            .filter_map(|option| self.casting.get(option.index()))
            .any(crate::CastingOption::spends_one_of_each_color_on_x)
    }

    /// The color whose mana spent on X its spell ability counts
    /// ([`crate::PaidAmount::ColorSpentOnX`]).
    pub fn color_counted_on_x(&self) -> Option<crate::ManaColor> {
        let mut counted = None;
        for ability in self.abilities {
            ability.walk(&mut |node| {
                if let crate::Node::Amount(crate::Amount::Paid(crate::PaidAmount::ColorSpentOnX(
                    color,
                ))) = node
                {
                    counted = Some(*color);
                }
            });
        }
        counted
    }
}

impl crate::CastingOption {
    /// Whether its {X} is one of a kicker that takes one mana of each of several colors
    /// ([`CostPart::SPEND_ONE_OF_EACH_COLOR_ON_X`]).
    pub fn spends_one_of_each_color_on_x(&self) -> bool {
        matches!(self, crate::CastingOption::Kicker { cost, parts: [CostPart::SPEND_ONE_OF_EACH_COLOR_ON_X], .. }
            if cost.x > 0)
    }
}

impl Cost {
    /// The kind of mana that alone may pay for the {X} symbols in this cost.
    pub fn spend_only_on_x(&self) -> Option<crate::ManaColor> {
        if self.has_x_symbol() && self.kinds & kinds::OTHER != 0 {
            for part in self.parts {
                if let CostPart::SpendOnlyOnX(color) = part {
                    return Some(*color);
                }
            }
        }
        None
    }

    /// The two colors of mana that alone may pay for the {X} symbols in this cost.
    pub fn spend_only_on_x_colors(&self) -> Option<crate::Colors> {
        if self.has_x_symbol() && self.kinds & kinds::OTHER != 0 {
            for part in self.parts {
                if let CostPart::SpendOnlyOnXColors(colors) = part {
                    return Some(*colors);
                }
            }
        }
        None
    }

    /// Whether an ability with this cost has its controller announce X: an {X} in its mana,
    /// "Pay X life" ([`CostPart::LifeX`]), "Pay X {E}" ([`CostPart::PayCountersX`]), a number of
    /// counters of its permanent ([`Cost::removes_x`]), or a part paid with objects that X counts
    /// or adds up ([`Cost::exactly_x`]). An X that a chosen object settles is the ability's to say
    /// ([`crate::Ability::x_from_cost`]).
    #[inline]
    pub fn announces_x(&self) -> bool {
        self.mana.x > 0
            || self.pays_x_life()
            || self.pays_x_counters().is_some()
            || self.removes_x().is_some()
            || self.exactly_x().is_some()
    }

    /// Whether an ability with this cost may say that X can't be 0
    /// ([`crate::Ability::x_not_zero`]): its X is in its mana cost, is how many counters it
    /// removes from its permanent, or is how many objects or counters a part takes
    /// ([`Cost::exactly_x`]).
    #[inline]
    pub const fn may_refuse_zero(&self) -> bool {
        self.mana.x > 0 || self.removes_x().is_some() || self.exactly_x().is_some()
    }

    /// The kind of counter a part removes X of from among permanents its player chooses
    /// ([`CostPart::remove_counters_among_x`]).
    #[inline]
    pub const fn removes_x_among(&self) -> Option<CounterKind> {
        match self.exactly_x() {
            Some((CostAction::RemoveCounter(kind), _)) => kind,
            _ => None,
        }
    }

    /// Whether the cost contains the mana symbol {X}, whatever is announced for it: "{X}, {T}:"
    /// does, and "−X:" and "Pay X life:" do not.
    #[inline]
    pub const fn has_x_symbol(&self) -> bool {
        self.mana.x > 0
    }

    /// The sides of the die it has its player roll ([`CostPart::RollDie`]), whose result is the
    /// ability's X.
    #[inline]
    pub fn rolls_die(&self) -> Option<u8> {
        if self.kinds & kinds::OTHER == 0 {
            return None;
        }
        self.parts.iter().find_map(|part| {
            if let CostPart::RollDie(sides) = part {
                Some(*sides)
            } else {
                None
            }
        })
    }

    /// Whether it has its player discard X cards at random ([`CostPart::DiscardAtRandomX`]).
    pub const fn discards_x_at_random(&self) -> bool {
        let mut i = 0;
        while i < self.parts.len() {
            if matches!(self.parts[i], CostPart::DiscardAtRandomX) {
                return true;
            }
            i += 1;
        }
        false
    }

    /// Whether a part puts X counters on one permanent ([`CostPart::puts_x_counters`]).
    pub const fn puts_x_counters(&self) -> bool {
        let mut i = 0;
        while i < self.parts.len() {
            if self.parts[i].puts_x_counters() {
                return true;
            }
            i += 1;
        }
        false
    }

    /// Whether a part is "Pay X life" ([`CostPart::LifeX`]).
    #[inline]
    pub const fn pays_x_life(&self) -> bool {
        self.kinds & kinds::OTHER != 0 && self.has_life_x()
    }

    /// The amount of a cost that is "Pay life equal to [amount]" and nothing more
    /// ([`CostPart::LifeFor`]), mana and {T} aside.
    #[inline]
    pub const fn life_for(&self) -> Option<&'static crate::Amount> {
        if self.kinds & kinds::OTHER != 0
            && let [CostPart::LifeFor(amount)]
            | [CostPart::This(CostAction::Tap), CostPart::LifeFor(amount)] = self.parts
        {
            Some(amount)
        } else {
            None
        }
    }

    /// The kind of the player's own counters that a part takes X of, as "Pay X {E}" does
    /// ([`CostPart::PayCountersX`]).
    #[inline]
    pub const fn pays_x_counters(&self) -> Option<CounterKind> {
        if self.kinds & kinds::OTHER == 0 {
            return None;
        }
        self.x_counters()
    }

    const fn x_counters(&self) -> Option<CounterKind> {
        let mut i = 0;
        while i < self.parts.len() {
            if let CostPart::PayCountersX(kind) = self.parts[i] {
                return Some(kind);
            }
            i += 1;
        }
        None
    }

    /// The kind of the counters on the permanent the cost is on that a part removes as many of
    /// as the ability's controller announces: "Remove X storage counters from this land",
    /// "Remove any number of charge counters from this artifact" ([`Removed`]) and a loyalty
    /// ability's "−X" ([`CostPart::LoyaltyX`]).
    #[inline]
    pub const fn removes_x(&self) -> Option<CounterKind> {
        match self.removes_counted() {
            Some((kind, Removed::X | Removed::AnyNumber)) => Some(kind),
            Some((_, Removed::Exactly(_) | Removed::All | Removed::For(_))) | None => None,
        }
    }

    /// The kind of the counters on the permanent the cost is on that a part removes a number of
    /// that the card does not print, and what it says of the number: X, any number or all of
    /// them. The stack entry keeps the number as its X.
    #[inline]
    pub const fn removes_counted(&self) -> Option<(CounterKind, Removed)> {
        if self.kinds & (kinds::THIS | kinds::LOYALTY) == 0 {
            return None;
        }
        self.counted_removal()
    }

    #[allow(
        clippy::wildcard_enum_match_arm,
        reason = "no other part removes a number of counters that the card does not print"
    )]
    const fn counted_removal(&self) -> Option<(CounterKind, Removed)> {
        let mut i = 0;
        while i < self.parts.len() {
            match self.parts[i] {
                CostPart::This(CostAction::RemoveCounters(
                    Some(kind),
                    removed @ (Removed::X | Removed::AnyNumber | Removed::All),
                )) => return Some((kind, removed)),
                CostPart::LoyaltyX => return Some((CounterKind::Loyalty, Removed::X)),
                _ => {}
            }
            i += 1;
        }
        None
    }

    const fn has_life_x(&self) -> bool {
        let mut i = 0;
        while i < self.parts.len() {
            if matches!(self.parts[i], CostPart::LifeX) {
                return true;
            }
            i += 1;
        }
        false
    }

    /// The part paid with exactly X objects ([`Measure::ExactlyX`]), or with objects of total
    /// mana value X ([`Measure::TotalManaValueX`]), if it has one.
    #[inline]
    pub const fn exactly_x(&self) -> Option<(CostAction, &'static Chosen)> {
        if !self.chooses() {
            return None;
        }
        let parts: &'static [CostPart] = self.parts;
        let mut i = 0;
        while i < parts.len() {
            if let CostPart::Chosen(action, chosen) = &parts[i]
                && matches!(chosen.measure, Measure::ExactlyX | Measure::TotalManaValueX)
            {
                return Some((*action, chosen));
            }
            i += 1;
        }
        None
    }
}
