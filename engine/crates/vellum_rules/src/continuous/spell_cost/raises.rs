//! How much choosing targets changes the total cost of the spell being cast, and whether it can
//! only raise it.
//!
//! Implements: none. Adds up the spell-cost rule changes that read what a spell targets.

use vellum_card::{
    Castings, Condition, Face, Filter, Governed, Players, Recipients, SpellCost, Words,
};
use vellum_kernel::layout::Layout;
use vellum_kernel::rule_changes::RuleKind;

use super::casters::is_for_caster;
use super::changes::CostChanges;
use super::{Spelled, accepts_through as accepts, cost_rule_holds, count_of, own};
use crate::filter;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret;
use crate::state::{State, Target};
use crate::table::{Capability, GameTable};

/// What choosing some targets adds to the total cost of a spell ([`TargetPrices`]) or an activation
/// ([`crate::continuous::ability_cost::ActivationPrices`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Raise {
    /// Generic mana, negative where the cost is less.
    pub(crate) mana: i64,
    /// Life. Each [`SpellCost::Life`] rule that accepts the spell adds its own, once however
    /// many of the spell's targets it names; [`SpellCost::LifePerTarget`] adds its own for each
    /// target. [`u8::MAX`] stands for that much or more, which no choice of targets may cost.
    pub(crate) life: u8,
    /// The part of `mana` that increases add to an activation. A reduction that has to leave one
    /// mana is found after them, so they are told apart from what is taken off. 0 for a spell.
    pub(crate) added: u32,
}

impl Raise {
    /// No change.
    pub(crate) const NONE: Raise = Raise {
        mana: 0,
        life: 0,
        added: 0,
    };

    /// What is taken off, as a negative number, once [`Raise::added`] is counted.
    pub(crate) fn lowered(self) -> i64 {
        self.mana - i64::from(self.added)
    }

    fn times(self, n: u32) -> Raise {
        Raise {
            mana: self.mana.saturating_mul(i64::from(n)),
            life: u8::try_from(u32::from(self.life).saturating_mul(n)).unwrap_or(u8::MAX),
            added: self.added.saturating_mul(n),
        }
    }

    fn plus(self, other: Raise) -> Raise {
        Raise {
            mana: self.mana.saturating_add(other.mana),
            life: self.life.saturating_add(other.life),
            added: self.added.saturating_add(other.added),
        }
    }
}

/// Whether a [`PricedRule`] multiplies its change by the number of targets.
#[derive(Clone, Copy, PartialEq, Eq)]
enum PerTarget {
    /// Applied once regardless of target count.
    None,
    /// Applied once per distinct target.
    Any,
    /// Applied once per distinct targeted creature permanent.
    Creature,
}

/// The object that makes a rule, its controller and the text changes on it, which the rule's filter is
/// read through.
pub(super) type Maker<'w, L> = (<L as Layout>::Slot, Seat, &'w Words);

/// One rule that changes what the spell being cast costs if its targets are the right ones.
struct PricedRule<L: Layout> {
    spells: Filter,
    /// What the controller of a target must satisfy too
    /// ([`SpellCost::LessIfTargetController`]).
    controller: Option<&'static Condition>,
    /// The rule's maker, "this" of its filter, and the player its filter is read for.
    source: L::Slot,
    you: Seat,
    /// The text changes on the maker.
    words: Words,
    /// What it adds, or takes away where its mana is negative.
    by: Raise,
    /// Whether `by` is added once for each different target (or creature target).
    per_target: PerTarget,
}

/// The rules that may change what casting one spell costs by what it targets, found once for
/// the many choices of targets a question tries. Only the targets decide which of them apply:
/// whose spells a rule is for, its condition and the amount it counts are read here.
pub(crate) struct TargetPrices<'a, L: Layout> {
    s: &'a State<L>,
    t: &'a GameTable,
    face: &'a Face,
    spelled: Option<Spelled<'a>>,
    x: u64,
    rules: Vec<PricedRule<L>>,
}

impl<L: Layout> PricedRule<L> {
    fn maker(&self) -> Maker<'_, L> {
        (self.source, self.you, &self.words)
    }
}

impl<'a, L: Layout> TargetPrices<'a, L> {
    /// The rules that may change what `player` pays for `face` of `spell` cast with
    /// the options `costs`, the spell's own abilities among them. `increased` says whether the
    /// permission a card not cast yet would be cast under has it cost more.
    #[cold]
    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn of(
        s: &'a State<L>,
        t: &'a GameTable,
        player: Seat,
        (spell, increased): (Option<L::Slot>, bool),
        face: &'a Face,
        costs: Castings,
        x: u64,
    ) -> Result<Self, Full> {
        let mut rules = Vec::new();
        let spelled = spell.and_then(|spell| Spelled::of(s, t, player, spell, face, costs));
        let mut add =
            |spells, (source, you, words): Maker<L>, change: SpellCost| -> Result<(), Full> {
                let mut changes = CostChanges::default();
                // A change for each target is priced for one, and multiplied as targets are tried.
                let by = if change.counts_targets() {
                    1
                } else {
                    count_of(
                        s,
                        t,
                        source,
                        you,
                        player,
                        spell,
                        face,
                        spelled.as_ref(),
                        change,
                    )?
                };
                changes.add(change, by);
                changes.settle_buyback(t, face, costs);
                let wide = |n: u64| i64::try_from(n).unwrap_or(i64::MAX);
                let by = Raise {
                    mana: wide(changes.more).saturating_sub(wide(changes.less_in_all())),
                    life: if let SpellCost::Life(n) | SpellCost::LifePerTarget(n) = change {
                        n
                    } else {
                        0
                    },
                    added: 0,
                };
                if by != Raise::NONE {
                    rules.push(PricedRule {
                        spells,
                        controller: change.target_controller_condition(),
                        source,
                        you,
                        words: *words,
                        by,
                        per_target: if matches!(change, SpellCost::LessPerCreatureTarget(_)) {
                            PerTarget::Creature
                        } else if change.counts_targets() {
                            PerTarget::Any
                        } else {
                            PerTarget::None
                        },
                    });
                }
                Ok(())
            };
        let may_apply = |spells: Filter,
                         (source, you, words): Maker<L>,
                         change: SpellCost,
                         players: &Players| {
            (spells.reads_spell_targets() || change.counts_targets())
                && is_for_caster(s, source, players, player, you)
                && verdict(spells, face, spelled.as_ref(), x, words, &mut |_, _| None)
                    != Some(false)
        };
        if t.can(Capability::SelfCostReduction)
            && let Some(spell) = spell
        {
            let words = s.words_as_spell(spell);
            let this = (spell, player, &words);
            for ability in face.abilities {
                if let Some(rule) = ability.rule()
                    && let Governed::SpellCosts { spells, change, .. } = rule.what
                    && ability.is_static_on_the_stack()
                    && may_apply(spells, this, change, &rule.players)
                    && own::condition_holds(s, t, spell, player, face, costs, ability)
                {
                    add(spells, this, change)?;
                }
            }
            if let Some((spells, change)) = own::by_permission(s, t, spell, player, face, increased)
                && may_apply(spells, this, change, &Players::You)
            {
                add(spells, this, change)?;
            }
        }
        if t.can(Capability::GrantsRule) {
            for (id, slot) in super::granted_taxes(s, t, player) {
                if let Governed::SpellCosts { spells, change, .. } = t.rule(id).what {
                    add(
                        spells,
                        (slot, s.derived(slot).controller, &s.words_of(slot)),
                        change,
                    )?;
                }
            }
        }
        let cost_rules = t.rules_of(RuleKind::SpellCost);
        let lost = s.any_abilities_lost();
        let merges = t.can(Capability::Merges);
        for (slot, d) in s.permanents_with_derived() {
            let mut own = s.definition(slot).rules(t);
            if merges {
                own = own.union(super::merged_rules(s, t, slot));
            }
            for id in own.common(cost_rules).iter() {
                let rule = t.rule(id);
                let Governed::SpellCosts { spells, change, .. } = rule.what else {
                    unreachable!("a rule change about what a spell costs");
                };
                let words = s.words_of(slot);
                let maker = (slot, d.controller, &words);
                if may_apply(spells, maker, change, &rule.players)
                    && cost_rule_holds(s, t, slot, id, lost)
                {
                    add(spells, maker, change)?;
                }
            }
        }
        for (slot, _, rule) in super::stack::rules(s, t, spell) {
            let (spells, change) = super::stack::costs(rule);
            let words = s.words_of(slot);
            let maker = (slot, s.controller(slot), &words);
            if may_apply(spells, maker, change, &rule.players) {
                add(spells, maker, change)?;
            }
        }
        Ok(Self {
            s,
            t,
            face,
            spelled,
            x,
            rules,
        })
    }

    /// Whether every choice of targets leaves the spell's cost as it is.
    pub(crate) fn is_empty(&self) -> bool {
        self.rules.is_empty()
    }

    /// Whether any rule's change depends on how many targets there are.
    pub(crate) fn counts_targets(&self) -> bool {
        self.rules
            .iter()
            .any(|rule| rule.per_target != PerTarget::None)
    }

    /// How much the rules add to the generic mana of the spell, and in life, were its targets `targets`, less
    /// what they take away: what choosing them would change of the total cost being determined
    /// (see [CR 601.2f]), which the caster must be able to pay (see [CR 601.2h]): "The player
    /// pays the total cost."
    ///
    /// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
    /// [CR 601.2h]: https://yawgatog.com/resources/magic-rules/#R6012h
    pub(crate) fn raise(&self, targets: &[Target<L>]) -> Raise {
        self.sum(|rule| {
            let applies = self.verdict(rule, |what, only| {
                Some(self.matches(rule, targets, what, only))
            });
            if applies == Some(true) {
                match rule.per_target {
                    PerTarget::None => rule.by,
                    PerTarget::Any => rule.by.times(super::changes::different_targets(targets)),
                    PerTarget::Creature => rule
                        .by
                        .times(super::changes::different_creature_targets(self.s, targets)),
                }
            } else {
                Raise::NONE
            }
        })
    }

    /// The least [`TargetPrices::raise`] can be once up to `more` further targets are chosen after
    /// `targets`: what is still open counts only where it lowers the cost.
    pub(crate) fn least(&self, targets: &[Target<L>], more: u32) -> Raise {
        self.sum(|rule| {
            let applies = self.verdict(rule, |what, only| {
                if only {
                    // Two different targets stay two, whatever else is chosen.
                    let settled = targets.windows(2).any(|two| !two[0].same_choice(two[1]));
                    settled.then_some(false)
                } else {
                    self.matches(rule, targets, what, false).then_some(true)
                }
            });
            let by = match rule.per_target {
                PerTarget::None => rule.by,
                PerTarget::Any | PerTarget::Creature => {
                    let now = if rule.per_target == PerTarget::Creature {
                        super::changes::different_creature_targets(self.s, targets)
                    } else {
                        super::changes::different_targets(targets)
                    };
                    // More targets only lower a reduction further.
                    rule.by.times(if rule.by.mana < 0 {
                        now.saturating_add(more)
                    } else {
                        now
                    })
                }
            };
            match applies {
                Some(true) => by,
                Some(false) => Raise::NONE,
                None => Raise {
                    mana: by.mana.min(0),
                    life: 0,
                    ..Raise::NONE
                },
            }
        })
    }

    /// What `target` is to each question the rules ask about a target, in a fixed order. Two
    /// targets with the same answers change the cost alike.
    pub(crate) fn answers(&self, target: Target<L>) -> Vec<bool> {
        let mut answers = Vec::new();
        for rule in &self.rules {
            if rule.per_target == PerTarget::Creature {
                answers.push(super::changes::is_creature_target(self.s, target));
            }
            // Leaves every question open, so that none is skipped for one target and not another.
            verdict(
                rule.spells,
                self.face,
                self.spelled.as_ref(),
                self.x,
                &rule.words,
                &mut |what, _| {
                    answers.push(self.matches(rule, &[target], what, false));
                    None
                },
            );
        }
        answers
    }

    fn sum(&self, by: impl Fn(&PricedRule<L>) -> Raise) -> Raise {
        self.rules
            .iter()
            .fold(Raise::NONE, |sum, rule| sum.plus(by(rule)))
    }

    fn verdict(
        &self,
        rule: &PricedRule<L>,
        mut asks: impl FnMut(&Recipients, bool) -> Option<bool>,
    ) -> Option<bool> {
        verdict(
            rule.spells,
            self.face,
            self.spelled.as_ref(),
            self.x,
            &rule.words,
            &mut asks,
        )
    }

    fn matches(
        &self,
        rule: &PricedRule<L>,
        targets: &[Target<L>],
        what: &Recipients,
        only: bool,
    ) -> bool {
        targets_match(self.s, self.t, rule.maker(), targets, what, only)
            && rule.controller.is_none_or(|condition| {
                let (s, t) = (self.s, self.t);
                controller_satisfies(s, t, rule.maker(), targets, rule.spells, condition)
            })
    }
}

/// Whether every rule in the game that changes what a spell costs by what it targets can only
/// raise the cost ([`TargetPrices`]), so an unpayable partial target choice cannot become
/// payable by choosing more targets.
#[cold]
#[inline(never)]
pub(crate) fn targets_only_raise(t: &GameTable) -> bool {
    t.rules_of(RuleKind::SpellCost).iter().all(|id| {
        let Governed::SpellCosts { spells, change, .. } = t.rule(id).what else {
            return true;
        };
        !(spells.reads_spell_targets() || change.counts_targets())
            || matches!(
                change,
                SpellCost::More(_)
                    | SpellCost::MoreOffTurn(_)
                    | SpellCost::MoreBy(_)
                    | SpellCost::Life(_)
                    | SpellCost::LifePerTarget(_)
                    | SpellCost::MorePerTarget(_)
            )
    })
}

/// Whether some rule in the game takes an amount off a spell's cost for each of its targets, so
/// that a larger number of them may cost less.
#[cold]
#[inline(never)]
pub(crate) fn lowers_per_target(t: &GameTable) -> bool {
    t.rules_of(RuleKind::SpellCost).iter().any(|id| {
        matches!(
            t.rule(id).what,
            Governed::SpellCosts {
                change: SpellCost::LessPerTarget(_) | SpellCost::LessPerCreatureTarget(_),
                ..
            }
        )
    })
}

/// Whether a rule's `spells`, which asks what a spell targets ([`Filter::Targets`]), accepts
/// the spell with `face` whose targets are `targets`, for the rule's `maker`. The rest of the filter asks only for the spell's characteristics
/// ([`accepts`]). The total cost is determined after the targets are announced (see
/// [CR 601.2f]): "The player determines the total cost of the spell."
///
/// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(super) fn targeted<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    spells: Filter,
    face: &Face,
    spelled: Option<&Spelled>,
    x: u64,
    maker: Maker<L>,
    targets: &[Target<L>],
) -> bool {
    verdict(spells, face, spelled, x, maker.2, &mut |what, only| {
        Some(targets_match(s, t, maker, targets, what, only))
    }) == Some(true)
}

/// Whether one of `targets` that `spells` asks for ([`Filter::Targets`]) has a controller who
/// satisfies `condition`, read with that player as "you": "if it targets a creature whose
/// controller has eight or more cards in their graveyard"
/// ([`SpellCost::LessIfTargetController`]). The target is known by then (see [CR 601.2c]): "The
/// player announces their choice of an appropriate object or player for each target the spell
/// requires."
///
/// [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c
#[cold]
#[inline(never)]
pub(super) fn controller_satisfies<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    maker: Maker<L>,
    targets: &[Target<L>],
    spells: Filter,
    condition: &Condition,
) -> bool {
    let Filter::Targets { what, .. } = spells else {
        unreachable!("the card table asks for what is targeted");
    };
    targets.iter().any(|&target| {
        target.as_object().is_some_and(|object| {
            targets_match(s, t, maker, &[target], what, false)
                && interpret::holds_for(s, t, maker.0, s.controller(object.slot), condition)
        })
    })
}

/// Whether a spell with `targets` targets `what`, asked by a rule of the maker given.
fn targets_match<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    (source, you, words): Maker<L>,
    targets: &[Target<L>],
    what: &Recipients,
    only: bool,
) -> bool {
    let source = filter::source_as_x(source);
    filter::targets_match(s, t, targets, what, only, you, words, source)
}

/// Whether `spells` accepts the spell with `face`, where `targets` answers each question about
/// its targets ([`Filter::Targets`]), or answers none while that is still open. None if the
/// open questions decide it.
fn verdict(
    spells: Filter,
    face: &Face,
    spelled: Option<&Spelled>,
    x: u64,
    words: &Words,
    targets: &mut dyn FnMut(&Recipients, bool) -> Option<bool>,
) -> Option<bool> {
    /// The answer of filters of which one that says `settles` settles all of them.
    fn joined(
        filters: &[Filter],
        settles: bool,
        mut read: impl FnMut(Filter) -> Option<bool>,
    ) -> Option<bool> {
        let mut all = Some(!settles);
        for &f in filters {
            match read(f) {
                Some(answer) if answer == settles => return Some(settles),
                Some(_) => {}
                None => all = None,
            }
        }
        all
    }
    match spells {
        Filter::Targets { what, only } => targets(what, only),
        Filter::Not(inner) => {
            verdict(*inner, face, spelled, x, words, targets).map(|answer| !answer)
        }
        Filter::All(filters) => joined(filters, false, |f| {
            verdict(f, face, spelled, x, words, targets)
        }),
        Filter::AnyOf(filters) => joined(filters, true, |f| {
            verdict(f, face, spelled, x, words, targets)
        }),
        Filter::Any
        | Filter::Types(_)
        | Filter::Supertypes(_)
        | Filter::Historic
        | Filter::Keywords(_)
        | Filter::SubtypeWord(_)
        | Filter::ColorWords(_)
        | Filter::Colorless
        | Filter::SharesColorWithThis
        | Filter::Colored
        | Filter::ColorNotedInDraft(_)
        | Filter::CreatureTypeNotedInDraft(_)
        | Filter::CreatureTypeCountAtLeast(_)
        | Filter::Whose(_)
        | Filter::Owned(_)
        | Filter::OwnedByController
        | Filter::Tapped
        | Filter::EnteredThisTurn
        | Filter::CameUnderControlThisTurn
        | Filter::PutIntoGraveyardThisCombat
        | Filter::PutIntoGraveyardThisTurn { .. }
        | Filter::DiscardedByYouThisTurn
        | Filter::ExiledWithCardsNamed(_)
        | Filter::GraveArrival(_)
        | Filter::DealtDamageThisTurn
        | Filter::DealtNoncombatDamageThisTurn
        | Filter::WasCast
        | Filter::CastThisTurnByYou
        | Filter::RepresentedByCard
        | Filter::PaidWithManaFrom(_)
        | Filter::SpellCastOrdinalThisTurn(_)
        | Filter::HasDealtDamage
        | Filter::HasDealtCombatDamage
        | Filter::DealtDamageAsSourceThisTurn
        | Filter::DealtDamageByMatchingThisTurn(_)
        | Filter::ControlledByDealtCombatDamageBy { .. }
        | Filter::BlockedOrBlockedByMatchingThisTurn(_)
        | Filter::DealtCombatDamageToYouThisTurn
        | Filter::AttackedYouThisTurn
        | Filter::DealtDamageToYouThisTurn
        | Filter::EnteredSinceYourLastTurnEnded
        | Filter::EnteredUnderYouThisTurn
        | Filter::PutPlusOneCounterOnThisTurn
        | Filter::PutCounterOnThisTurn
        | Filter::AttackedThisCombat
        | Filter::EnlistedThisCombat
        | Filter::TurnedUpThisTurn
        | Filter::Past(_)
        | Filter::ActivatedThisTurn
        | Filter::CouldHaveAttackedThisTurn
        | Filter::BlockedThisTurn
        | Filter::AttackedThisTurn
        | Filter::AttackedOrBlockedSinceYourLastUpkeep
        | Filter::WithCounter(_)
        | Filter::CountersAtLeast(..)
        | Filter::Token
        | Filter::Commander
        | Filter::NameFirstPrintedIn(_)
        | Filter::Named(_)
        | Filter::NameNotedInDraft(_)
        | Filter::SameNameAs(_)
        | Filter::SameNameAsSplicedOnto(_)
        | Filter::SharesCardTypeWith(_)
        | Filter::SharesCreatureTypeWithObjects(_)
        | Filter::SharesColorWithObjects(_)
        | Filter::SharesOneOf(..)
        | Filter::CouldBeTargetedBy(_)
        | Filter::LastCardDrawnThisTurn
        | Filter::TargetedByAbilityOf(_)
        | Filter::EnchantableByAll(_)
        | Filter::CouldEnchant(_)
        | Filter::AttachedTo(_)
        | Filter::AttachedToPlayer(_)
        | Filter::InCombatWith(..)
        | Filter::AttackingSameAs(_)
        | Filter::OneOf(_)
        | Filter::CreatedWithThis
        | Filter::Chosen(_)
        | Filter::ChosenNumberIs(_)
        | Filter::Stat { .. }
        | Filter::HasWarp
        | Filter::HasForetell
        | Filter::WasKicked
        | Filter::Warped
        | Filter::Foretold
        | Filter::Suspended
        | Filter::Goaded
        | Filter::Renowned
        | Filter::Stickered(_)
        | Filter::Suspected
        | Filter::Prepared
        | Filter::Greatest(..)
        | Filter::SameNameAsSpellCastThisTurn
        | Filter::GreatestOfController(..)
        | Filter::GreatestAmong(..)
        | Filter::ControllerControls(_)
        | Filter::ControllerHasAtMost(..)
        | Filter::LeastOfController(..)
        | Filter::Least(..)
        | Filter::SharesNameWithAnother(_)
        | Filter::SharesCreatureTypeWith(_)
        | Filter::SharesColorWith(_)
        | Filter::SharesColorWithLibraryTop
        | Filter::SharesMostCommonColor
        | Filter::SharesColorWithLastSpellCast
        | Filter::SharesColorWithActivationMana
        | Filter::SharesLandTypeWith(_)
        | Filter::Unpaired
        | Filter::RingBearer(_)
        | Filter::FaceDown
        | Filter::Transformed
        | Filter::Nameless
        | Filter::Saddled
        | Filter::HasFlashback
        | Filter::HasFreerunning
        | Filter::HasDisguise
        | Filter::HasMadness
        | Filter::HasMorph
        | Filter::HasProtection
        | Filter::HasPartner
        | Filter::HasAwaken
        | Filter::HasMutate
        | Filter::HasCascade
        | Filter::HasDisturb
        | Filter::HasEmbalm
        | Filter::HasEternalize
        | Filter::HasKicker
        | Filter::HasCycling
        | Filter::HasUnearth
        | Filter::HasLevelUp
        | Filter::HasModular
        | Filter::HasFading
        | Filter::HasCumulativeUpkeep
        | Filter::HasSuspend
        | Filter::CommanderKeyword(_)
        | Filter::HasAdventure
        | Filter::EnchantsCreature
        | Filter::DoubleFaced
        | Filter::Modal
        | Filter::CastFrom(_)
        | Filter::CrewedByThisThisTurn
        | Filter::BandedWithThis
        | Filter::CrewedOrSaddledThisThisTurn
        | Filter::CrewedThisThisTurn
        | Filter::DealtDamageByThisThisTurn
        | Filter::Modified
        | Filter::Equipped
        | Filter::EquippedWith(_)
        | Filter::Enchanted { .. }
        | Filter::EnchantedByYou
        | Filter::Multicolored
        | Filter::ColorCount(_)
        | Filter::EnchantedByAnother
        | Filter::SharesCreatureTypeWithThis
        | Filter::HasActivatedAbility
        | Filter::HasNonManaActivatedAbility
        | Filter::HasTapAbility
        | Filter::HasRampage
        | Filter::HasManaAbility
        | Filter::CouldProduceColorless
        | Filter::WithToxic
        | Filter::NoAbilities
        | Filter::ManaCostIs(_)
        | Filter::ManaCostHasX
        | Filter::ManaCostHasColor(_)
        | Filter::HasPhyrexianMana
        | Filter::InZone(_)
        | Filter::Attacking
        | Filter::AttackingYouOrYourPlaneswalkers
        | Filter::AttackingPlayerOrPlaneswalkers(_)
        | Filter::AttackingAlone
        | Filter::AttackingAnotherPlayerThan(_)
        | Filter::AttackingPlayer(_)
        | Filter::ProtectedBy(_)
        | Filter::Unblocked
        | Filter::Blocking
        | Filter::Blocked => Some(accepts(spells, face, spelled, x, words)),
    }
}
