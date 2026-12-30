//! A change to what activating some activated abilities costs ([`AbilityCost`]).

use super::rule_change::{AbilitySources, Governed, RuleChange, When};
use crate::characteristics::Types;
use crate::cost::CostPart;
use crate::effect::{Amount, Players};
use crate::filter::Filter;
use crate::mana::ManaColor;

/// Which activated abilities of its sources an [`AbilityCost`] is about.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CostedAbilities {
    /// Every activated ability.
    #[default]
    Any,
    /// Equip abilities ([CR 702.6a]): "Equip is an activated ability of Equipment cards."
    ///
    /// [CR 702.6a]: https://yawgatog.com/resources/magic-rules/#R7026a
    Equip,
    /// Exhaust abilities ([CR 702.177a]): "'Exhaust — [Cost]: [Effect]' means '[Cost]:
    /// [Effect]. Activate only once.'"
    ///
    /// [CR 702.177a]: https://yawgatog.com/resources/magic-rules/#R702177a
    Exhaust,
    /// Plotting cards from their owner's hand ([CR 702.170a]): "Any time you have priority during
    /// your main phase while the stack is empty, you may exile this card from your hand and pay
    /// [cost]. It becomes a plotted card." Plot is a special action and no activated ability, so
    /// none of the others is about it. A card plotted from a library is not plotted from a hand.
    ///
    /// [CR 702.170a]: https://yawgatog.com/resources/magic-rules/#R702170a
    Plot,
    /// Foretelling cards from their owner's hand ([CR 116.2h]): "A player who has a card with
    /// foretell in their hand may pay {2} and exile that card face down. This is a special
    /// action." As plotting, it is no activated ability. The foretell cost, which casting the card
    /// from exile pays, does not change.
    ///
    /// [CR 116.2h]: https://yawgatog.com/resources/magic-rules/#R1162h
    Foretell,
    /// Ninjutsu abilities ([CR 702.49a]): "Ninjutsu is an activated ability that functions only
    /// while the card with ninjutsu is in a player's hand." Their sources are cards in a hand, so
    /// the sources are [`AbilitySources::Any`].
    ///
    /// [CR 702.49a]: https://yawgatog.com/resources/magic-rules/#R70249a
    Ninjutsu,
    /// Boast abilities ([CR 702.142a]): "'Boast — [Cost]: [Effect]' means '[Cost]: [Effect].
    /// Activate only if this creature attacked this turn and only once each turn.'" None of them is
    /// a mana ability.
    ///
    /// [CR 702.142a]: https://yawgatog.com/resources/magic-rules/#R702142a
    Boast,
    /// Power-up abilities (see CR 702.193a).
    PowerUp,
    /// Loyalty abilities ([CR 606.2]): "An activated ability with a loyalty symbol in its cost is
    /// a loyalty ability." None of them is a mana ability, and the mana this adds is beside the
    /// loyalty they cost.
    ///
    /// [CR 606.2]: https://yawgatog.com/resources/magic-rules/#R6062
    Loyalty,
    /// The first activated ability of an artifact that the player begins to activate each turn,
    /// whatever it is: the player's later ones cost what they say, even if the first cost no mana,
    /// was activated before the permanent that says this arrived, or was a mana ability. The
    /// sources are the artifacts on the battlefield, the one kind the game counts activations of
    /// ([`AbilityCost::OF_ARTIFACTS`]).
    FirstEachTurn,
    /// "The first card you foretell each turn": the first foretell special action that the player
    /// takes in the turn (see [CR 702.143c]): "If an effect refers to foretelling a card, it means
    /// performing the special action associated with a foretell ability." One taken before the
    /// permanent that says this arrived counts as the first, and a card that an effect has become
    /// foretold does not. Foretelling costs {2}, so "costs {0} to foretell" is `less` 2
    /// ([`AbilityCost::FIRST_FORETELL_FREE`]). Ranar the Ever-Watchful.
    ///
    /// [CR 702.143c]: https://yawgatog.com/resources/magic-rules/#R702143c
    FirstForetellEachTurn,
    /// "The first activated ability you activate during your turn that targets a creature you
    /// control": of whatever source, for the player who controls the permanent that says this. The
    /// targets are chosen before the total cost is found (see [CR 601.2f]), and only an activation
    /// that chose such a target counts as one before, also one made before that permanent arrived
    /// ([`AbilityCost::first_targeting_own_creature`]). Professor Hojo.
    ///
    /// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
    FirstTargetingOwnCreature,
    /// Cycling abilities, typecycling included ([CR 702.29f]): "Typecycling abilities are cycling
    /// abilities, and typecycling costs are cycling costs." Their sources are cards in a hand, so
    /// the sources are [`AbilitySources::Any`]. Fluctuator.
    ///
    /// [CR 702.29f]: https://yawgatog.com/resources/magic-rules/#R70229f
    Cycling,
    /// Cycling abilities, typecycling included ([CR 702.29f]), for which {0} may be paid rather
    /// than the cycling cost: "you may pay {0} rather than pay cycling costs". The card is
    /// discarded all the same, since that is no part of the cycling cost. The engine pays {0}
    /// without asking. A cycling cost with {X} in it is left as printed. The change has no
    /// number of its own, its sources are [`AbilitySources::Any`], and it targets nothing. New
    /// Perspectives.
    ///
    /// [CR 702.29f]: https://yawgatog.com/resources/magic-rules/#R70229f
    FreeCycling,
    /// "The first power-up ability you activate during each of your turns", for which {0} may be
    /// paid rather than its whole cost ([CR 118.9]): "An alternative cost is a cost listed in a
    /// spell's text, or applied to it from another effect, that its controller may pay rather than
    /// paying the spell's mana cost." What raises or lowers the total is then applied to {0}
    /// ([CR 118.9d]). The first is the first one activated, whatever was paid for it, also
    /// before the permanent that says this arrived, and two such permanents still give one. {0}
    /// is paid without asking for a cost of mana alone, which no player prefers to pay, and for a
    /// cost with {X} the choice of X decides it, since {0} makes X 0. Advancing the Spirit
    /// ([`AbilityCost::FIRST_POWER_UP_FREE`]).
    ///
    /// [CR 118.9]: https://yawgatog.com/resources/magic-rules/#R1189
    /// [CR 118.9d]: https://yawgatog.com/resources/magic-rules/#R1189d
    FirstPowerUpFree,
    /// The abilities with mana symbols of this color in their activation costs, where the change is a
    /// part added once for each such symbol ([`AbilityCost::for_each_symbol`]). No other change says
    /// it. Drought.
    WithSymbols(ManaColor),
}

impl CostedAbilities {
    /// The costs that the player may pay {0} rather than, for a change that offers that, as
    /// Oracle text says it to "you". None for one that takes off or adds mana.
    pub const fn free_costs(self) -> Option<&'static str> {
        match self {
            CostedAbilities::FreeCycling => Some("cycling costs"),
            CostedAbilities::FirstPowerUpFree => Some(
                "the power-up cost of the first power-up ability you activate during each of your turns",
            ),
            CostedAbilities::Any
            | CostedAbilities::Equip
            | CostedAbilities::Exhaust
            | CostedAbilities::Plot
            | CostedAbilities::Foretell
            | CostedAbilities::Ninjutsu
            | CostedAbilities::Cycling
            | CostedAbilities::Boast
            | CostedAbilities::PowerUp
            | CostedAbilities::Loyalty
            | CostedAbilities::FirstEachTurn
            | CostedAbilities::FirstForetellEachTurn
            | CostedAbilities::FirstTargetingOwnCreature
            | CostedAbilities::WithSymbols(_) => None,
        }
    }
}

/// "[Sources'] activated abilities cost {N} less to activate", or more: a cost reduction of
/// `less` generic mana, or an increase of `more`, to each activated ability of the sources it names, which a static ability of
/// another permanent makes. Activating an ability determines its total cost as casting a
/// spell does ([CR 602.2b]): "The remainder of the process for activating an ability is
/// identical to the process for casting a spell listed in rules 601.2b-i". So the reduction
/// is part of the total cost ([CR 601.2f]): "The total cost is the mana cost or alternative
/// cost (as determined in rule 601.2b), plus all additional costs and cost increases, and
/// minus all cost reductions." It reduces only generic mana ([CR 118.7a]): "Effects that
/// reduce a cost by an amount of generic mana affect only the generic mana component of that
/// cost."
///
/// `min_mana` is a floor on the mana the reduction leaves, as "This effect can't reduce the
/// mana in that cost to less than one mana." says; 0 means none. The floor limits this
/// reduction only. A cost that already has less mana than the floor keeps what it has,
/// and an ability with no mana in its cost costs no more.
///
/// The players of the [`RuleChange`] are those who activate the abilities, read for the
/// controller of the permanent with the static ability.
/// - Power Artifact's "Enchanted artifact's activated abilities cost {2} less to activate."
///   is [`AbilitySources::AttachedTo`], for each player.
/// - Training Grounds' "Activated abilities of creatures you control cost {2} less to
///   activate." is [`AbilitySources::Matching`] of creatures you control, for each player.
/// - Zirda, the Dawnwaker's "Abilities you activate that aren't mana abilities cost {2} less
///   to activate." is [`AbilitySources::Any`] for you, without `mana_abilities`.
/// - Boom Scholar's "Exhaust abilities of other permanents you control cost {2} less to
///   activate." is [`AbilitySources::Others`] of permanents you control, for each player, with
///   `only` [`CostedAbilities::Exhaust`].
/// - Skyseer's Chariot's "Activated abilities of sources with the chosen name cost {2} more to
///   activate." is [`AbilitySources::Named`], for each player, with `more`. It reaches a source
///   in any zone, and an ability with no mana in its cost then costs mana.
///
/// - Doc Aurlock, Grizzled Genius' "Plotting cards from your hand costs {2} less." is
///   [`AbilitySources::Any`] for you, with `only` [`CostedAbilities::Plot`].
///
/// - Cosmos Charger's "Foretelling cards from your hand costs {1} less" is
///   [`AbilitySources::Any`] for you, with `only` [`CostedAbilities::Foretell`].
/// - Silver-Fur Master's "Ninjutsu abilities you activate cost {1} less to activate." is
///   [`AbilitySources::Any`] for you, with `only` [`CostedAbilities::Ninjutsu`].
/// - Fluctuator's "Cycling abilities you activate cost {2} less to activate." is
///   [`AbilitySources::Any`] for you, with `only` [`CostedAbilities::Cycling`].
/// - Dragonkin Berserker's "Boast abilities you activate cost {1} less to activate for each Dragon
///   you control." is [`AbilitySources::Any`] for you, with `only` [`CostedAbilities::Boast`] and
///   the number of Dragons as the amount ([`RuleChange::ability_costs_less_by`]).
/// - Eidolon of Obstruction's "Loyalty abilities of planeswalkers your opponents control cost {1}
///   more to activate." is [`AbilitySources::Matching`] of those planeswalkers, for each player,
///   with `only` [`CostedAbilities::Loyalty`].
/// - Embalmer's Tools' "Activated abilities of creature cards in your graveyard cost {1} less to
///   activate." is [`AbilitySources::GraveyardMatching`] of creatures, for each player.
/// - Tezzeret, Betrayer of Flesh's "The first activated ability of an artifact you activate each
///   turn costs {2} less to activate." is [`AbilityCost::first_each_turn`] for you.
///
/// - Hulk, Gamma Goliath's "Power-up abilities of other creatures you control cost {3} less to
///   activate." is [`AbilitySources::Others`] of creatures you control, for each player, with
///   `only` [`CostedAbilities::PowerUp`].
///
/// A reduction by an amount rather than a number, as Agatha of the Vile Cauldron's by her power,
/// is [`RuleChange::ability_costs_less_by`] with `less` 0 here.
///
/// With `mana_abilities` false, mana abilities are not reduced.
///
/// With `only` [`CostedAbilities::Equip`], only equip abilities are reduced. `targeting`
/// narrows a reduction to the activations that target an object the filter accepts, as "Equip
/// abilities you activate that target Cloud cost {2} less to activate." does with that `only`,
/// and Bladegraft Aspirant's "Activated abilities of Equipment you control that target this
/// creature cost {1} less to activate." with every activated ability. Targets are chosen before the total cost is found
/// ([CR 601.2c], [CR 601.2f]), so such a change is read from the chosen targets. An increase so
/// read is added once by each permanent that makes it, however many of the targets the filter
/// accepts, and only a permanent is accepted, as Kopala, Warden of Waves' "Abilities your
/// opponents activate that target a Merfolk you control cost {2} more to activate." says. A source
/// that says `Filter::OneOf(&Objects::This)`, here or in `sources`, names the permanent
/// with the static ability. So "This Equipment's equip ability costs {2} less to activate if it
/// targets a colorless creature.", as Ghostfire Blade says, has that filter as its `sources`,
/// [`CostedAbilities::Equip`] as its `only` and colorless creatures as its `targeting`. A
/// `targeting` reduction has no `min_mana`.
///
/// [CR 602.2b]: https://yawgatog.com/resources/magic-rules/#R6022b
/// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
/// [CR 118.7a]: https://yawgatog.com/resources/magic-rules/#R1187a
/// [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AbilityCost {
    /// The sources whose activated abilities cost less.
    pub sources: AbilitySources,
    /// Whether mana abilities cost less too.
    pub mana_abilities: bool,
    /// The generic mana each activation costs less.
    pub less: u8,
    /// The least mana the reduction leaves in a cost; 0 for no floor.
    pub min_mana: u8,
    /// The generic mana each activation costs more, added before any reduction.
    pub more: u8,
    /// Which of the sources' activated abilities cost less or more.
    pub only: CostedAbilities,
    /// The objects an activation must target to cost less or more; `None` for any activation.
    pub targeting: Option<&'static Filter>,
}

impl AbilityCost {
    /// "An artifact", as the sources of [`CostedAbilities::FirstEachTurn`].
    pub const OF_ARTIFACTS: AbilitySources =
        AbilitySources::Matching(Filter::Types(Types::ARTIFACT));

    /// "A creature you control", as the targets of [`CostedAbilities::FirstTargetingOwnCreature`].
    pub const OWN_CREATURE: Filter =
        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]);

    /// "You may pay {0} rather than pay the power-up cost of the first power-up ability you activate
    /// during each of your turns." ([`CostedAbilities::FirstPowerUpFree`]), for
    /// [`Players::You`]. Advancing the Spirit.
    pub const FIRST_POWER_UP_FREE: Self = AbilityCost {
        sources: AbilitySources::Any,
        mana_abilities: false,
        less: 0,
        min_mana: 0,
        more: 0,
        only: CostedAbilities::FirstPowerUpFree,
        targeting: None,
    };

    /// "The first activated ability you activate during your turn that targets a creature you control
    /// costs {`less`} less to activate" ([`CostedAbilities::FirstTargetingOwnCreature`]). No mana
    /// ability has a target ([CR 605.1a]), so the text says nothing of those.
    ///
    /// [CR 605.1a]: https://yawgatog.com/resources/magic-rules/#R6051a
    pub const fn first_targeting_own_creature(less: u8) -> Self {
        AbilityCost {
            sources: AbilitySources::Any,
            mana_abilities: true,
            less,
            min_mana: 0,
            more: 0,
            only: CostedAbilities::FirstTargetingOwnCreature,
            targeting: Some(&Self::OWN_CREATURE),
        }
    }

    /// "Activated abilities of `sources`", mana abilities among them, for a change that says something
    /// else than an amount of mana ([`RuleChange::ability_costs_also`]).
    pub const fn of(sources: AbilitySources) -> Self {
        AbilityCost {
            sources,
            mana_abilities: true,
            less: 0,
            min_mana: 0,
            more: 0,
            only: CostedAbilities::Any,
            targeting: None,
        }
    }

    /// The color of [`CostedAbilities::WithSymbols`], whose symbols a part is added for.
    pub const fn per_symbol(&self) -> Option<ManaColor> {
        if let CostedAbilities::WithSymbols(color) = self.only {
            Some(color)
        } else {
            None
        }
    }

    /// "Activated abilities cost an additional [part] to activate for each [color] mana symbol in
    /// their activation costs", of a change that adds a part ([`RuleChange::ability_costs_also`]).
    /// A symbol counts as [`crate::SpellCost::PartPerSymbol`] counts it. The abilities may be of
    /// sources in any zone ([`AbilitySources::Any`]). A triggered ability has no activation cost, and
    /// a special action is no activated ability ([CR 116.1]). Drought.
    ///
    /// [CR 116.1]: https://yawgatog.com/resources/magic-rules/#R1161
    #[must_use]
    pub const fn for_each_symbol(self, color: ManaColor) -> Self {
        AbilityCost {
            only: CostedAbilities::WithSymbols(color),
            ..self
        }
    }

    /// Whether it says no change of its own, and is about sources that are permanents, or about any
    /// source where the part is added for each mana symbol
    /// ([`Governed::AbilityCostPart`]).
    pub(crate) const fn adds_only_a_part(&self) -> bool {
        self.less == 0
            && self.min_mana == 0
            && self.more == 0
            && matches!(
                self.only,
                CostedAbilities::Any | CostedAbilities::WithSymbols(_)
            )
            && self.targeting.is_none()
            && (matches!(self.sources, AbilitySources::Matching(_))
                || matches!(self.only, CostedAbilities::WithSymbols(_))
                    && matches!(self.sources, AbilitySources::Any))
    }

    /// "The first card you foretell each turn costs {0} to foretell"
    /// ([`CostedAbilities::FirstForetellEachTurn`]): {2} less than the {2} that foretelling costs.
    pub const FIRST_FORETELL_FREE: Self = AbilityCost {
        sources: AbilitySources::Any,
        mana_abilities: false,
        less: 2,
        min_mana: 0,
        more: 0,
        only: CostedAbilities::FirstForetellEachTurn,
        targeting: None,
    };

    /// This change, made only to the first activated ability of an artifact that a player
    /// activates each turn ([`CostedAbilities::FirstEachTurn`]).
    #[must_use]
    pub const fn first_each_turn(self) -> Self {
        AbilityCost {
            sources: Self::OF_ARTIFACTS,
            only: CostedAbilities::FirstEachTurn,
            ..self
        }
    }

    /// Whether its fields say one change, a reduction or an increase, that the engine can find.
    /// `by` is the amount of a reduction by one ([`RuleChange::ability_costs_less_by`]), which has no
    /// other number. An amount of the target ([`of_the_target`]) is for a change that says what is
    /// targeted, and any other for one that doesn't.
    /// A change read from the targets has no floor, and only a reduction has one at all.
    /// A change to plotting, foretelling, ninjutsu or cycling is of the cards in a hand, whatever they are, and
    /// none of them targets anything. One to the first ability of a turn is of artifacts.
    pub(crate) const fn is_one_change(&self, by: Option<&Amount>) -> bool {
        if matches!(self.only, CostedAbilities::WithSymbols(_)) {
            return false;
        }
        // Foretelling costs {2}, so more off its cost would say nothing.
        if matches!(self.only, CostedAbilities::FirstForetellEachTurn) && self.less > 2 {
            return false;
        }
        let targets = self.targeting.is_some();
        if self.only.free_costs().is_some() {
            return by.is_none()
                && !targets
                && matches!(self.sources, AbilitySources::Any)
                && self.less == 0
                && self.more == 0
                && self.min_mana == 0
                && !self.mana_abilities;
        }
        if matches!(
            self.only,
            CostedAbilities::Plot
                | CostedAbilities::Foretell
                | CostedAbilities::FirstForetellEachTurn
                | CostedAbilities::Ninjutsu
                | CostedAbilities::Cycling
        ) && (targets || !matches!(self.sources, AbilitySources::Any))
        {
            return false;
        }
        // The game counts the activations that target a creature of their player's alone.
        if matches!(self.only, CostedAbilities::FirstTargetingOwnCreature) {
            return by.is_none()
                && matches!(self.sources, AbilitySources::Any)
                && self.more == 0
                && self.min_mana == 0
                && matches!(
                    self.targeting,
                    Some(Filter::All([Filter::Types(types), Filter::Whose(Players::You)]))
                        if types.0 == Types::CREATURE.0
                );
        }
        // The game counts the activations of artifacts' abilities alone, and the mana solver plans
        // the first for less than the others, never for more.
        if matches!(self.only, CostedAbilities::FirstEachTurn)
            && (targets
                || self.more > 0
                || !matches!(self.sources, AbilitySources::Matching(Filter::Types(types))
                    if types.0 == Types::ARTIFACT.0))
        {
            return false;
        }
        if let Some(amount) = by {
            return self.less == 0
                && self.more == 0
                && of_the_target(amount) == targets
                && !(targets && self.min_mana > 0);
        }
        if self.more > 0 {
            return self.less == 0 && self.min_mana == 0;
        }
        !(targets && self.min_mana > 0)
    }
}

/// "~" as a filter: the permanent with the static ability, in [`AbilityCost::targeting`] and
/// [`AbilitySources::Matching`].
pub const fn names_maker(filter: &Filter) -> bool {
    matches!(filter, Filter::OneOf(crate::effect::Objects::This))
}

/// Whether `amount` is one of what an activation targets, "for each +1/+1 counter on that creature":
/// a number of [`Objects::Target`](crate::effect::Objects::Target) 0, the target that
/// [`AbilityCost::targeting`] accepted.
const fn of_the_target(amount: &Amount) -> bool {
    matches!(
        amount,
        Amount::Counters(crate::effect::Objects::Target(n), _)
            | Amount::ColorsOf(crate::effect::Objects::Target(n))
            | Amount::Power(crate::effect::Objects::Target(n))
            if n.index() == 0
    )
}

impl RuleChange {
    /// "Activated abilities of [`cost`'s sources] cost an additional [`part`] to activate" for every
    /// player ([`Governed::AbilityCostPart`]).
    pub const fn ability_costs_also(cost: AbilityCost, part: &'static CostPart) -> RuleChange {
        RuleChange {
            players: Players::EachPlayer,
            what: Governed::AbilityCostPart { cost, part },
            when: When::AsUsual,
        }
    }

    /// "[Sources'] activated abilities cost {`less`} less to activate. This effect can't
    /// reduce the mana in that cost to less than `min_mana` mana." for `players`
    /// ([`Governed::AbilityCosts`]).
    pub const fn ability_costs(players: Players, cost: AbilityCost) -> RuleChange {
        RuleChange {
            players,
            what: Governed::AbilityCosts(cost),
            when: When::AsUsual,
        }
    }

    /// "[Sources'] activated abilities cost {X} less to activate, where X is [`less`]." for
    /// `players` ([`Governed::AbilityCostsBy`]). `cost` says the rest, with its `less` and `more`
    /// 0. With `targeting`, the amount is a number of the target the filter accepted, as in "cost {1}
    /// less to activate for each +1/+1 counter on that creature": [`Amount::Counters`],
    /// [`Amount::ColorsOf`] or [`Amount::Power`] of [`Objects::Target`](crate::effect::Objects::Target)
    /// 0. The amount is read as an activation starts, or once its target is chosen, and the reduction is part of the total cost,
    /// which is then fixed ([CR 601.2f]): "Once the total cost is determined, any effects that
    /// directly affect the total cost are applied. Then the resulting total cost becomes “locked
    /// in.”"
    ///
    /// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
    pub const fn ability_costs_less_by(
        players: Players,
        cost: AbilityCost,
        less: &'static Amount,
    ) -> RuleChange {
        RuleChange {
            players,
            what: Governed::AbilityCostsBy { cost, less },
            when: When::AsUsual,
        }
    }
}

impl Governed {
    /// The change this makes to what activating abilities costs, and the amount it takes off
    /// beside the change's own numbers ([`Governed::AbilityCostsBy`]). None for any other rule.
    #[inline]
    pub const fn ability_cost(&self) -> Option<(AbilityCost, Option<&'static Amount>)> {
        if let Governed::AbilityCosts(cost) = *self {
            Some((cost, None))
        } else if let Governed::AbilityCostsBy { cost, less } = *self {
            Some((cost, Some(less)))
        } else {
            None
        }
    }
}
