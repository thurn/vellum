//! A change to the rules of the game: whom it applies to, what it governs and when.

use super::{Governed, When};
use crate::effect::Players;
use crate::filter::Filter;

/// A change to a rule of the game rather than to an object's characteristics
/// ([CR 613.11](https://yawgatog.com/resources/magic-rules/#R61311)): "Some continuous
/// effects affect game rules rather than objects." A static ability makes one all the time
/// ([CR 604.1](https://yawgatog.com/resources/magic-rules/#R6041): "Static abilities do
/// something all the time rather than being activated or triggered."), a resolved spell or
/// ability for as long as it says.
///
/// It says who may or may not do what, and when: "Each opponent can cast spells only any
/// time they could cast a sorcery." is each opponent, casting spells, only as a sorcery. A
/// static ability's "as long as" is its [`condition`](crate::Ability::condition), and how
/// long a resolved one lasts is its effect's duration.
#[derive(Clone, Copy, Debug)]
pub struct RuleChange {
    /// Who it applies to, read for the controller of the ability that makes it: of a static
    /// ability, whoever that is now, and of a resolving one, as it resolves.
    pub players: Players,
    /// What they do that it governs.
    pub what: Governed,
    /// When they may do it, or may only.
    pub when: When,
}

impl RuleChange {
    /// "X can't be greater than [max]." ([`Governed::SpellXAtMost`]), attached to the spell
    /// with `Ability::rule_change(&RULE).on_the_stack()`.
    pub const fn spell_x_at_most(max: &'static crate::effect::Amount) -> RuleChange {
        RuleChange {
            players: Players::You,
            what: Governed::SpellXAtMost(max),
            when: When::AsUsual,
        }
    }

    /// "X is [amount] as you cast this spell." ([`Governed::SpellXIs`]), attached to the spell
    /// with `Ability::rule_change(&RULE).on_the_stack()`. "An opponent" in the amount is
    /// [`Players::ChosenForCost`].
    pub const fn spell_x_is(amount: &'static crate::effect::Amount) -> RuleChange {
        RuleChange {
            players: Players::You,
            what: Governed::SpellXIs(amount),
            when: When::AsUsual,
        }
    }

    /// "You can't choose [a permanent `refused` accepts] as this spell's target as you cast it."
    /// ([`Governed::CantTargetWhenCasting`]), attached to the spell with
    /// `Ability::rule_change(&RULE).on_the_stack()`. Enthralling Hold refuses an untapped creature.
    pub const fn cant_target_when_casting(refused: Filter) -> RuleChange {
        RuleChange {
            players: Players::You,
            what: Governed::CantTargetWhenCasting(refused),
            when: When::Never,
        }
    }

    /// "Effects from spells named [name] count it as a card named [name]."
    /// ([`Governed::CountedAsNamedBySpell`]), attached to the card with
    /// `Ability::rule_change(&RULE).in_graveyard()`.
    pub const fn counted_as_named(name: &'static str) -> RuleChange {
        RuleChange {
            players: Players::You,
            what: Governed::CountedAsNamedBySpell {
                counted_as: name,
                by_spell: name,
            },
            when: When::AsUsual,
        }
    }
}

impl Governed {
    /// The life that a rule about mana says is paid for it: more for each mana ability of this
    /// permanent ([`Governed::ManaAbilitiesCostLife`]), 0 for those of any other, which no rule may
    /// say, or for each mana itself ([`Governed::PayLifeForMana`]). None for any other rule.
    pub(crate) const fn life_for_mana(self) -> Option<u8> {
        if let Governed::PayLifeForMana { life, .. } = self {
            Some(life)
        } else if let Governed::ManaAbilitiesCostLife { of, life } = self {
            if matches!(of, crate::Objects::This) {
                Some(life)
            } else {
                Some(0)
            }
        } else {
            None
        }
    }
}
