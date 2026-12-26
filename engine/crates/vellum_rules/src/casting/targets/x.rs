//! Required targets of a spell or activated ability that X counts or that compare a
//! characteristic with X. The same value must leave every required target available and the
//! spell or ability payable (see [CR 601.2c], which [CR 602.2b] applies to an ability):
//! "The player announces their choice of an appropriate object or player for each
//! target the spell requires".
//!
//! Implements: none. Searches the choices allowed by the casting rules.
//!
//! [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c
//! [CR 602.2b]: https://yawgatog.com/resources/magic-rules/#R6022b

use crate::card::{Ability, Castings, Face, TargetSpec, Words};
use crate::continuous::rule_change::{self, CastProbe, SpellCosts};
use crate::continuous::spell_cost::{Raise, lowers_per_target};
use crate::decision::Refusal;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{ObjectRef, State};
use crate::table::{Capability, GameTable};
use vellum_kernel::Number as _;

use super::{Itself, costs, domain, targetable, targetable_through};
use crate::casting::costs::within_x_max;
use crate::casting::divide::shares_allow_x;

pub(in crate::casting) struct XTargets<'a, L: Layout> {
    s: &'a State<L>,
    t: &'a GameTable,
    of: Of<'a>,
    ability: &'a Ability,
    player: Seat,
    itself: Itself<L>,
    /// The object an activated ability is of; none for a spell.
    source: Option<ObjectRef<L>>,
    priced: bool,
}

/// Whose targets they are.
#[derive(Clone, Copy)]
enum Of<'a> {
    /// A spell, cast as this face.
    Spell(&'a Face),
    /// An activated ability, whose text is read with these words.
    Ability(Words),
}

impl<'a, L: Layout> XTargets<'a, L> {
    #[cold]
    #[inline(never)]
    pub(in crate::casting) fn of(
        s: &'a State<L>,
        t: &'a GameTable,
        face: &'a Face,
        costs: Castings,
        player: Seat,
        itself: Itself<L>,
    ) -> Option<Self> {
        let ability = face.spell_ability_with(costs)?;
        ability
            .targets()
            .iter()
            .any(TargetSpec::filled_by_x)
            .then(|| Self {
                s,
                t,
                of: Of::Spell(face),
                ability,
                player,
                itself,
                source: None,
                priced: costs::priced(t),
            })
    }

    /// [`XTargets::of`] for the activated ability `ability` of `source`, whose cost no rule
    /// prices by the whole set of its targets.
    #[cold]
    #[inline(never)]
    pub(in crate::casting) fn of_ability(
        s: &'a State<L>,
        t: &'a GameTable,
        ability: &'a Ability,
        player: Seat,
        itself: Itself<L>,
        source: Option<ObjectRef<L>>,
        words: Words,
    ) -> Option<Self> {
        ability
            .targets()
            .iter()
            .any(TargetSpec::filled_by_x)
            .then_some(Self {
                s,
                t,
                of: Of::Ability(words),
                ability,
                player,
                itself,
                source,
                priced: false,
            })
    }

    /// Split the X range wherever the target set can change, the cost can fall or one value of
    /// X is stopped.
    /// A comparison can change only at a candidate's stat or the next integer, even
    /// when negated. Within each interval only affordability and upper limits can
    /// rule out a larger X, and an X that counts the targets has such a limit. This keeps a
    /// sparse choice in Large without scanning every number up to the mana in the pool.
    pub(in crate::casting) fn boundaries(&self, least: u64) -> Vec<u64> {
        let mut starts = vec![least];
        for spec in self.ability.targets() {
            let Some((stat, more)) = spec.required_x_stat() else {
                continue;
            };
            let (player, itself) = (self.player, self.itself);
            let objects = domain(self.s, self.t, spec, player, itself, self.source).objects;
            for n in objects.sorted(|slot| self.s.filter_stat(self.t, slot, stat)) {
                if let Ok(n) = u64::try_from(n - i64::from(more))
                    && n >= least
                {
                    starts.push(n);
                    if n < i64::MAX as u64 {
                        starts.push(n + 1);
                    }
                }
            }
        }
        // Each X target may take more off the cost than a greater X adds to it.
        if self.priced && lowers_per_target(self.t) {
            for spec in self.ability.targets().iter().filter(|spec| spec.exactly_x) {
                let set = domain(self.s, self.t, spec, self.player, self.itself, self.source);
                starts.extend(least + 1..=set.count(self.s).min(u8::MAX.into()));
            }
        }
        if self.t.rules_can_change_x_options()
            && let Of::Spell(face) = self.of
            && let Some(last) =
                SpellCosts::of(self.s, self.t, self.player).last_x_cost_drop(self.t, face)
        {
            starts.extend(least + 1..=last);
        }
        if self.t.can(Capability::DynamicCastLimit)
            && let Of::Spell(face) = self.of
        {
            for x in rule_change::prohibited_x_values(self.s, self.t, self.player, face) {
                starts.extend([x, x + 1].into_iter().filter(|&x| x >= least));
            }
        }
        vellum_kernel::sorting::sort(&mut starts);
        starts.dedup();
        starts
    }

    /// If the first X in an interval fails, no larger X in it can work.
    #[cold]
    #[inline(never)]
    pub(in crate::casting) fn refusal(
        &self,
        least: u8,
        probe: &CastProbe,
        refused: &mut dyn FnMut(u64, Raise) -> Option<Refusal<L>>,
    ) -> Option<Refusal<L>> {
        let mut reason = Refusal::Target;
        for x in self.boundaries(u64::from(least)) {
            match self.allows(x, probe, &mut |raise| {
                if let Some(failure) = refused(x, raise) {
                    reason = failure;
                    return Ok(false);
                }
                Ok(true)
            }) {
                Ok(false) => {}
                Ok(true) if L::Count::try_from_u64(x).is_some() => return None,
                Ok(true) | Err(_) => {
                    probe.mark_incomplete();
                    return None;
                }
            }
        }
        Some(reason)
    }

    /// Test one announcement, including restrictions and any cost increase from
    /// the proposed target. Both priority and the X decision use this test.
    pub(in crate::casting) fn allows(
        &self,
        x: u64,
        probe: &CastProbe,
        pays: &mut dyn FnMut(Raise) -> Result<bool, Full>,
    ) -> Result<bool, Full> {
        let Self {
            s,
            t,
            player,
            of,
            ability,
            itself,
            source,
            ..
        } = *self;
        if t.can(Capability::DividesDamage) && !shares_allow_x(ability, x) {
            return Ok(false);
        }
        let face = match of {
            Of::Spell(face) => face,
            Of::Ability(words) => {
                let words = || words;
                let ability = Some(ability);
                let aimed = targetable_through(s, t, ability, player, itself, x, source, words);
                return Ok(aimed && pays(Raise::NONE)?);
            }
        };
        if (t.can(Capability::DynamicCastLimit)
            && rule_change::prohibits_cast_at_x(s, t, player, face, x, probe))
            || !within_x_max(s, t, player, itself.spell, face, x)?
            || !targetable(s, t, Some(ability), player, itself, x, None)
        {
            return Ok(false);
        }
        if self.priced {
            costs::some_payable(s, t, Some(ability), face, player, itself, x, pays)
        } else {
            pays(Raise::NONE)
        }
    }
}
