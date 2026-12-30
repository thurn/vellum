//! What an ability is and says, for whoever reads a definition: its kind, zones, timing,
//! targets, cost and body.

use super::{
    AIMED_REDUCTION, ANY_PLAYER, Ability, AbilityKind, Behavior, CANT_BE_COPIED,
    CONDITION_AT_TRIGGER_ONLY, Condition, Cost, Effect, Interface, ManaSet, Modal, ONLY_GRANTER,
    OPPONENTS_ONLY, OWNER_ONLY, Players, RECIPIENT_FIRST, RESOLVES_WITHOUT_TARGETS, RuleChange,
    SHARES_PARAGRAPH, TargetSpec,
    Term, Timing, WHERE_X, X_FROM_COST, X_NOT_ZERO,
};

/// What an ability is and says, for whoever reads a definition.
impl Ability {
    #[inline]
    pub const fn kind(&self) -> AbilityKind {
        self.kind
    }

    /// What activating it costs. [`Cost::NONE`] for an ability that is not activated.
    #[inline]
    pub const fn cost(&self) -> &Cost {
        &self.cost
    }

    /// Copies the ability with the mana a particular activation costs, for rendering.
    #[must_use]
    pub const fn with_mana_cost(mut self, mana: crate::ManaCost) -> Self {
        self.cost.mana = mana;
        self
    }

    /// Copies the ability with `mana` as its whole cost, but for a {T} it has: what is left to ask
    /// about once a card is exiled for its mana cost ([`crate::CostPart::PaidCardManaCost`]).
    #[must_use]
    pub fn with_paid_card_mana(mut self, mana: crate::ManaCost) -> Self {
        let taps: &[crate::CostPart] = if self.cost.does(crate::CostAction::Tap) {
            &[crate::CostPart::TAP]
        } else {
            &[]
        };
        self.cost = Cost::of(mana, taps);
        self
    }

    #[inline]
    pub const fn timing(&self) -> Timing {
        self.timing
    }

    /// Whether this ability and `other` are one definition: the same kind, cost, timing, limit,
    /// targets and effect data, which a card that names one `const` for two places has. An
    /// answer of `false` for two abilities that read alike is allowed (a Rust body is never
    /// the same as another), so a caller may only act on `true`.
    #[must_use]
    pub fn repeats(&self, other: &Ability) -> bool {
        let same_effect = match (self.body, other.body) {
            (Behavior::Data(a), Behavior::Data(b)) => std::ptr::eq(a, b),
            _ => false,
        };
        let same_interface = match (self.interface, other.interface) {
            (Interface::Targets(a), Interface::Targets(b)) => {
                a.len() == b.len() && std::ptr::eq(a.as_ptr(), b.as_ptr())
            }
            (Interface::Modal(a), Interface::Modal(b))
            | (Interface::OpponentChooses(a), Interface::OpponentChooses(b)) => std::ptr::eq(a, b),
            (Interface::Escalating(a, part), Interface::Escalating(b, other)) => {
                std::ptr::eq(a, b) && part == other
            }
            _ => false,
        };
        self.kind == other.kind
            && self.cost == other.cost
            && self.timing == other.timing
            && self.limit == other.limit
            && same_effect
            && same_interface
    }

    #[inline]
    pub const fn targets(&self) -> &'static [TargetSpec] {
        match self.interface {
            Interface::Targets(targets) => targets,
            Interface::Product { .. }
            | Interface::Modal(_)
            | Interface::Escalating(..)
            | Interface::OpponentChooses(_) => &[],
        }
    }

    /// The ordinary target list or the modes that supply the targets as a spell is cast.
    #[inline]
    pub const fn targets_or_modes(&self) -> Result<&'static [TargetSpec], &'static Modal> {
        match self.interface {
            Interface::Targets(targets) => Ok(targets),
            Interface::Product { .. } => Ok(&[]),
            Interface::Modal(modal)
            | Interface::Escalating(modal, _)
            | Interface::OpponentChooses(modal) => Err(modal),
        }
    }

    /// A mana ability made by [`Ability::mana`]: what it produces, the one term of its
    /// product as a [`ManaSet`]. [`ManaSet::NONE`] for one whose product a set cannot say
    /// ([`Ability::mana_of`]), and for any other kind of ability.
    #[inline]
    pub const fn produces(&self) -> ManaSet {
        match self.interface {
            Interface::Product { set, .. } => set,
            Interface::Targets(_)
            | Interface::Modal(_)
            | Interface::Escalating(..)
            | Interface::OpponentChooses(_) => ManaSet::NONE,
        }
    }

    /// A mana ability: what it produces, as its terms ([`Term`]). One term for an ability
    /// [`Ability::mana`] makes, the one [`Ability::produces`] says. Empty for any other kind
    /// of ability.
    #[inline]
    pub const fn product(&self) -> &'static [Term] {
        match self.interface {
            Interface::Product { terms, .. } => terms,
            Interface::Targets(_)
            | Interface::Modal(_)
            | Interface::Escalating(..)
            | Interface::OpponentChooses(_) => &[],
        }
    }

    #[inline]
    pub const fn body(&self) -> Behavior {
        self.body
    }

    /// For a triggered ability whose whole effect is "you may [do something with its
    /// target]", the effect without the "may": the player says no when the ability's target
    /// is chosen, by choosing none, instead of being asked a yes or no about the target they
    /// just chose (UI Conventions, "No question before a choice"). `None` for any other
    /// ability, which asks its "may" as it resolves
    /// ([CR 608.2d](https://yawgatog.com/resources/magic-rules/#R6082d): "If an effect of a
    /// spell or ability offers any choices ..., the player announces these while applying the
    /// effect.").
    #[must_use]
    pub const fn declined_at_targets(&self) -> Option<&'static Effect> {
        let Behavior::Data(Effect::May {
            player: Players::You,
            effect,
        }) = self.body
        else {
            return None;
        };
        let one_required = match self.targets() {
            [spec] => spec.count == 1 && !spec.optional,
            _ => false,
        };
        if matches!(self.kind, AbilityKind::Triggered) && one_required {
            Some(effect)
        } else {
            None
        }
    }

    /// The condition read when the ability is applied or triggers.
    #[inline]
    pub const fn condition(&self) -> Option<&'static Condition> {
        self.condition
    }

    /// Whether the condition is part of the trigger event.
    #[inline]
    pub const fn condition_at_trigger_only(&self) -> bool {
        self.flags & CONDITION_AT_TRIGGER_ONLY != 0
    }

    /// Whether the condition, once true as the ability triggered, needs no second check as it
    /// resolves: it is part of the trigger event ([`Ability::condition_at_trigger_only`]), asks
    /// only about that event ([`Condition::settled_by_event`]), or asks what was attached to a
    /// permanent as it left the battlefield ([`Condition::asks_what_was_attached`]).
    pub fn condition_settled_at_trigger(&self) -> bool {
        self.condition_at_trigger_only()
            || self.condition.is_some_and(|condition| {
                condition.settled_by_event()
                    || (self.trigger()).is_some_and(|trigger| {
                        let own = (trigger.events())
                            .all(|event| matches!(event.subject, crate::Subject::This));
                        condition.asks_what_was_attached(own)
                            && trigger.events().all(crate::Trigger::is_departure)
                    })
            })
    }

    /// The rule it changes ([`Ability::rule_change`], [`Ability::starting`]).
    #[inline]
    pub const fn rule(&self) -> Option<&'static RuleChange> {
        self.rule
    }

    /// The least X its controller may announce: 1 where it says "X can't be 0"
    /// ([`Ability::x_not_zero`]), and otherwise 0.
    #[inline]
    pub const fn least_x(&self) -> u8 {
        (self.flags & X_NOT_ZERO != 0) as u8
    }

    /// Whether what its cost sacrifices settles its X ([`Ability::x_from_cost`]).
    #[inline]
    pub const fn takes_x_from_cost(&self) -> bool {
        self.flags & X_FROM_COST != 0
    }

    /// The generic mana its cost is reduced by where that reads the ability's target, as "This
    /// ability costs {1} less to activate for each color of the creature it targets." does
    /// ([`Ability::costs_less_by`]).
    #[inline]
    pub const fn aimed_cost_reduction(&self) -> Option<&'static crate::Amount> {
        if self.flags & AIMED_REDUCTION == 0 {
            return None;
        }
        self.cost_reduction()
    }

    /// "Any player may activate this ability" ([CR 602.2]): "Only an object's controller (or its
    /// owner, if it doesn't have a controller) can activate its activated ability unless the object
    /// specifically says otherwise." The player who does pays its cost and controls the ability.
    /// Nullhide Ferox.
    ///
    /// A mana ability says it too, and its mana goes to the player who activates it. A payment by
    /// another player than the permanent's controller plans one whose whole cost is removing
    /// counters from its source: the card table refuses any other. Mana Cache.
    ///
    /// [CR 602.2]: https://yawgatog.com/resources/magic-rules/#R6022
    #[must_use]
    pub const fn any_player(self) -> Ability {
        assert!(
            matches!(self.kind, AbilityKind::Activated | AbilityKind::Mana),
            "only an activated ability says who may activate it"
        );
        self.flagged(ANY_PLAYER, true)
    }

    /// "Only you may activate this ability" ([CR 602.2]), said of an ability that an effect grants:
    /// "Only an object's controller (or its owner, if it doesn't have a controller) can activate its
    /// activated ability unless the object specifically says otherwise." "You" is the player who
    /// controls the effect, whoever controls the permanent with the ability later. That player pays
    /// its cost and controls the ability. Martyrdom.
    ///
    /// [CR 602.2]: https://yawgatog.com/resources/magic-rules/#R6022
    #[must_use]
    pub const fn only_granter(self) -> Ability {
        assert!(
            matches!(self.kind, AbilityKind::Activated),
            "only an activated ability says who may activate it"
        );
        self.flagged(ONLY_GRANTER, true)
    }

    /// Whether only the player whose effect granted it may activate it
    /// ([`Ability::only_granter`]).
    #[inline]
    pub const fn is_for_granter(&self) -> bool {
        self.flags & ONLY_GRANTER != 0
    }

    /// Whether it says that it can't be copied ([`Ability::cant_be_copied`]).
    #[inline]
    pub const fn refuses_copies(&self) -> bool {
        self.flags & CANT_BE_COPIED != 0
    }

    /// "This ability still resolves if its target becomes illegal." An ability whose targets are
    /// all illegal is removed from the stack without this
    /// ([CR 608.2b](https://yawgatog.com/resources/magic-rules/#R6082b)); with it, it resolves,
    /// and its instructions still do nothing to an illegal target. Gilded Drake.
    #[must_use]
    pub const fn resolves_without_targets(self) -> Ability {
        assert!(
            matches!(self.kind, AbilityKind::Triggered),
            "only a triggered ability says that it still resolves"
        );
        self.flagged(RESOLVES_WITHOUT_TARGETS, true)
    }

    /// Whether it has [`Ability::resolves_without_targets`].
    #[must_use]
    pub const fn says_it_resolves_without_targets(&self) -> bool {
        matches!(self.kind, AbilityKind::Triggered) && self.flags & RESOLVES_WITHOUT_TARGETS != 0
    }

    /// Whether only the opponents of its object's controller may activate it
    /// ([`Ability::opponents_only`]).
    #[inline]
    pub const fn is_for_opponents(&self) -> bool {
        self.flags & OPPONENTS_ONLY != 0
    }

    /// Whether only the owner of its object may activate it ([`Ability::owner_only`]).
    #[inline]
    pub const fn is_for_owner(&self) -> bool {
        matches!(self.kind, AbilityKind::Activated) && self.flags & OWNER_ONLY != 0
    }

    /// Whether any player may activate it ([`Ability::any_player`]).
    #[inline]
    pub const fn is_for_any_player(&self) -> bool {
        self.flags & ANY_PLAYER != 0
    }

    /// Whether a player other than the controller of its object may activate it.
    #[inline]
    pub const fn is_for_others(&self) -> bool {
        self.flags & (OPPONENTS_ONLY | ANY_PLAYER | ONLY_GRANTER) != 0 || self.is_for_owner()
    }

    /// Whether its effect links the cards it exiles to the tokens it creates for them
    /// ([`crate::KeywordEffect::LinkExiled`]).
    pub fn links_exiled(&self) -> bool {
        matches!(self.body(), Behavior::Data(effect) if effect.any(&|effect| {
            matches!(effect, Effect::Keyword(crate::KeywordEffect::LinkExiled { .. }))
        }))
    }

    /// Whether its intervening "if" is that another player spent mana to cast the spell it triggered on
    /// ([`Condition::AnotherPlayerSpentManaToCast`]), or the opposite, beside a condition on whose turn
    /// it is in an [`Ability::triggers_while`]. Its trigger records that player.
    pub const fn asks_who_assisted(&self) -> bool {
        let asked = match self.condition {
            Some(Condition::All([Condition::TurnOf(_), rest]))
                if self.condition_at_trigger_only() =>
            {
                Some(rest)
            }
            other => other,
        };
        matches!(
            asked,
            Some(
                Condition::AnotherPlayerSpentManaToCast
                    | Condition::Not(Condition::AnotherPlayerSpentManaToCast)
            )
        )
    }

    /// Whether its card's rules text says it in the paragraph of the ability before it
    /// ([`Ability::in_paragraph_before`]). The rules make a paragraph one ability
    /// ([CR 113.2c](https://yawgatog.com/resources/magic-rules/#R1132c)): "each paragraph
    /// break in a card's text marks a separate ability"; a face lists one ability for each
    /// event it triggers on.
    #[inline]
    pub const fn shares_paragraph(&self) -> bool {
        self.flags & SHARES_PARAGRAPH != 0
    }

    /// Whether its text calls its amount X ([`Ability::where_x`]).
    #[must_use]
    pub const fn says_where_x(&self) -> bool {
        self.flags & WHERE_X != 0
    }

    /// Whether its text names a damage recipient before the amount
    /// ([`Ability::recipient_first`]).
    #[must_use]
    pub const fn says_recipient_first(&self) -> bool {
        self.flags & RECIPIENT_FIRST != 0
    }

    /// Whether this is a loyalty ability
    /// ([CR 606.1](https://yawgatog.com/resources/magic-rules/#R6061)).
    pub fn is_loyalty(&self) -> bool {
        self.cost.is_loyalty()
    }
}
