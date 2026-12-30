//! Terms of a cast that say what it costs: more, whatever the spell targets or unless it targets
//! something, or something else than its mana cost.

use super::CastTerms;
use crate::CounterKind;
use crate::ability::Ability;
use crate::continuous::{Governed, RuleChange, SpellCost};

/// The change to what spells cost that takes off a permission's increase
/// ([`CastTerms::costs_more_unless`]), or the affinity that a permission gives the spell
/// ([`CastTerms::affinity`]), or the mana that an offer adds to the cost
/// ([`CastTerms::surcharge`]). It is the one written at its address, as every rule change
/// is, so two are the same only if they are one.
#[derive(Clone, Copy, Debug)]
pub struct Lowers(&'static RuleChange);

impl PartialEq for Lowers {
    fn eq(&self, other: &Lowers) -> bool {
        std::ptr::eq(self.0, other.0)
    }
}

impl Eq for Lowers {}

impl std::hash::Hash for Lowers {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        std::ptr::hash(self.0, h);
    }
}

impl CastTerms {
    /// The rule change that takes off [`CastTerms::costs_more`] for some spells, if one does.
    #[must_use]
    pub const fn lowered_by(&self) -> Option<&'static RuleChange> {
        if let Some(Lowers(rule)) = self.costs_more_unless {
            Some(rule)
        } else {
            None
        }
    }

    /// These terms, with "by waterbending {X} rather than paying its mana cost, where X is its
    /// mana value" (CR 701.67a).
    #[must_use]
    pub const fn waterbending_mana_value(self) -> CastTerms {
        CastTerms {
            waterbends_mana_value: true,
            ..self
        }
    }

    /// These terms, with "by paying an amount of [`kind` counters] equal to its mana value rather
    /// than paying its mana cost".
    #[must_use]
    pub const fn paying_counters_for_mana_value(self, kind: CounterKind) -> CastTerms {
        CastTerms {
            counters_for_mana_value: Some(kind),
            ..self
        }
    }

    /// These terms, with "a spell cast this way costs {`generic`} more to cast".
    #[must_use]
    pub const fn costing_more(self, generic: u8) -> CastTerms {
        CastTerms {
            costs_more: generic,
            ..self
        }
    }

    /// These terms, with "it costs {`generic`} less to cast this way" ([CR 601.2f]): "The total
    /// cost is the mana cost or alternative cost (as determined in rule 601.2b), plus all
    /// additional costs and cost increases, and minus all cost reductions." It takes off generic
    /// mana alone. Said only of a cast offered as an effect resolves ([`crate::Effect::MayCast`]).
    /// The rules carry it out as the reduction of the caster's next spell that
    /// [`crate::NEXT_SPELL_COSTS_LESS`] holds for `generic`, which runs from 1 to 5, and end it with
    /// the offer. Uvilda, Dean of Perfection.
    ///
    /// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
    #[must_use]
    pub const fn costing_less(self, generic: u8) -> CastTerms {
        assert!(
            crate::continuous::next_spell_costs_less_rule(generic).is_some(),
            "a cast costs 1 to 5 less"
        );
        CastTerms {
            costs_less: generic,
            ..self
        }
    }

    /// The rule change that lowers the cost of a spell cast on these terms, if they lower it
    /// ([`CastTerms::costs_less`]).
    #[must_use]
    pub const fn reduction(&self) -> Option<&'static RuleChange> {
        crate::continuous::next_spell_costs_less_rule(self.costs_less)
    }

    /// These terms, with "by paying [mana] in addition to its other costs", where `rule` is the
    /// [`SpellCost::MoreColoredMana`] of that mana for every spell "you" cast. The mana is added to
    /// the mana cost, or to an alternative cost paid in its place, before any reduction
    /// ([CR 601.2f]): "The total cost is the mana cost or alternative cost (as determined in rule
    /// 601.2b), plus all additional costs and cost increases, and minus all cost reductions." A
    /// player who can't pay the total is not offered the cast. Said only of a cast offered as an
    /// effect resolves ([`crate::Effect::MayCast`]), and never with [`CastTerms::costing_less`].
    /// The rules hold `rule` for the length of the offer alone. Ogre Battlecaster.
    ///
    /// # Panics
    ///
    /// As the definition compiles, if `rule` is not such a change.
    ///
    /// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
    #[must_use]
    pub const fn with_surcharge(self, rule: &'static RuleChange) -> CastTerms {
        assert!(
            matches!(
                (rule.players, rule.what),
                (
                    crate::Players::You,
                    Governed::SpellCosts {
                        spells: crate::Filter::Any,
                        change: SpellCost::MoreColoredMana(_),
                        nth: None,
                        ..
                    },
                )
            ),
            "a surcharge adds colored mana to whatever spell its player casts"
        );
        CastTerms {
            surcharge: Some(Lowers(rule)),
            ..self
        }
    }

    /// The mana that [`CastTerms::with_surcharge`] adds, if these terms add some.
    #[must_use]
    pub const fn surcharge_mana(&self) -> Option<&'static crate::ManaCost> {
        if let Some(Lowers(rule)) = self.surcharge
            && let Governed::SpellCosts {
                change: SpellCost::MoreColoredMana(mana),
                ..
            } = rule.what
        {
            Some(mana)
        } else {
            None
        }
    }

    /// These terms, with "While doing so, the player can activate mana abilities only if they're from
    /// lands that player controls and only if mana they produce is spent to activate other mana
    /// abilities of lands the player controls and/or to play that card" ([CR 605.3a]): "A player may
    /// activate an activated mana ability whenever they have priority, whenever they are casting a
    /// spell or activating an ability that requires a mana payment, or whenever a rule or effect asks
    /// for a mana payment". Mana they had already pays as usual. Said only of a play offered as an
    /// effect resolves. Word of Command.
    ///
    /// [CR 605.3a]: https://yawgatog.com/resources/magic-rules/#R6053a
    #[must_use]
    pub const fn mana_only_from_lands(self) -> CastTerms {
        CastTerms {
            mana_only_from_lands: true,
            ..self
        }
    }

    /// The rule change that the caster is under while a cast is offered on these terms: a reduction
    /// ([`CastTerms::reduction`]), a surcharge ([`CastTerms::with_surcharge`]) or the ban on mana
    /// abilities of anything but lands ([`CastTerms::mana_only_from_lands`]). The definition check
    /// allows one.
    #[must_use]
    pub const fn held_for_offer(&self) -> Option<&'static RuleChange> {
        if let Some(Lowers(rule)) = self.surcharge {
            Some(rule)
        } else if self.mana_only_from_lands {
            Some(&crate::MANA_ONLY_FROM_LANDS)
        } else {
            self.reduction()
        }
    }

    /// These terms, with "if that spell doesn't target [something], it costs {`generic`} more to
    /// cast this way". `lowers` takes as much off for a spell that does
    /// ([`CastTerms::costs_more_unless`]).
    #[must_use]
    pub const fn costing_more_unless(self, generic: u8, lowers: &'static RuleChange) -> CastTerms {
        assert!(
            matches!(lowers.what, Governed::SpellCosts { change: SpellCost::Less(n), nth: None, .. }
                if n == generic),
            "what takes the increase off takes off as much"
        );
        CastTerms {
            costs_more: generic,
            costs_more_unless: Some(Lowers(lowers)),
            ..self
        }
    }

    /// These terms, with "if you do, it has affinity for [quality]", as Chiss-Goria, Forge Tyrant
    /// says of the spell cast under them ([CR 702.41a]): "“Affinity for [text]” means “This spell
    /// costs {1} less to cast for each [text] you control.”" `rule` says it, as it does for
    /// [`Ability::affinity`]. The spell has it beside any affinity of its own, and each counts
    /// ([CR 702.41b]): "If a spell has multiple instances of affinity, each of them applies." Said
    /// only of a permission that lasts, and never of one with a condition or a status of its own.
    ///
    /// # Panics
    ///
    /// As the definition compiles, if `rule` is not a reduction for each permanent the caster
    /// controls that a filter accepts.
    ///
    /// [CR 702.41a]: https://yawgatog.com/resources/magic-rules/#R70241a
    /// [CR 702.41b]: https://yawgatog.com/resources/magic-rules/#R70241b
    #[must_use]
    pub const fn with_affinity(self, rule: &'static RuleChange) -> CastTerms {
        assert!(
            Ability::affinity_quality(rule).is_some(),
            "affinity reduces a spell's cost for each permanent its caster controls"
        );
        CastTerms {
            affinity: Some(Lowers(rule)),
            ..self
        }
    }

    /// These terms, with "that spell has undaunted" ([CR 702.125a]): "Undaunted means “This spell
    /// costs {1} less to cast for each opponent you have.”" The spell has it beside any undaunted
    /// or affinity of its own. It is counted once, as the total cost is determined (see CR 601.2f),
    /// so a player who leaves the game later changes nothing. It is kept where an affinity that a
    /// permission gives is, so terms never say both. Durnan of the Yawning Portal.
    ///
    /// [CR 702.125a]: https://yawgatog.com/resources/magic-rules/#R702125a
    #[must_use]
    pub const fn with_undaunted(self) -> CastTerms {
        CastTerms {
            affinity: Some(Lowers(&crate::continuous::UNDAUNTED)),
            ..self
        }
    }

    /// Whether the spell cast under these terms has undaunted ([`CastTerms::with_undaunted`]).
    #[must_use]
    pub const fn gives_undaunted(&self) -> bool {
        match self.given_affinity() {
            Some(rule) => matches!(
                rule.what,
                crate::Governed::SpellCosts {
                    change: crate::SpellCost::LessBy(crate::Amount::PlayerCount(
                        crate::Players::EachOpponent
                    )),
                    ..
                }
            ),
            None => false,
        }
    }

    /// The affinity that the spell cast under these terms has, if they give it one
    /// ([`CastTerms::with_affinity`]), or its undaunted ([`CastTerms::with_undaunted`]).
    #[must_use]
    pub const fn given_affinity(&self) -> Option<&'static RuleChange> {
        if let Some(Lowers(rule)) = self.affinity {
            Some(rule)
        } else {
            None
        }
    }

    /// The change to what spells cost that these terms say and only the spell cast under them
    /// reads: what takes off an increase, or its affinity. The definition check allows one.
    #[must_use]
    pub const fn of_its_spell(&self) -> Option<&'static RuleChange> {
        match self.lowered_by() {
            Some(rule) => Some(rule),
            None => self.given_affinity(),
        }
    }
}
