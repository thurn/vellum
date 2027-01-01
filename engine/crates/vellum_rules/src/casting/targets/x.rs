//! Required targets of a spell, of the modes chosen for one, or of an activated ability, that X
//! counts or that compare a characteristic with X. The same value must leave every required target available and the
//! spell or ability payable (see [CR 601.2c], which [CR 602.2b] applies to an ability):
//! "The player announces their choice of an appropriate object or player for each
//! target the spell requires".
//!
//! Implements: none. Searches the choices allowed by the casting rules.
//!
//! [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c
//! [CR 602.2b]: https://yawgatog.com/resources/magic-rules/#R6022b

use crate::card::{Ability, Behavior, Castings, Face, FaceIx, Modal, ModePicks, TargetSpec, Words};
use crate::continuous::rule_change::{self, CastProbe, SpellCosts};
use crate::continuous::spell_cost::{Raise, lowers_per_target};
use crate::decision::Refusal;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{ObjectRef, State};
use crate::table::{Capability, GameTable};
use vellum_kernel::Number as _;

use super::{
    Itself, TargetSet, chosen_type, costs, domain, specs_fillable, targetable, targetable_through,
};
use crate::casting::costs::within_x_max;
use crate::casting::divide::shares_allow_x;
use crate::casting::modal;

mod protection;

pub(in crate::casting) use protection::reads_x;

pub(in crate::casting) struct XTargets<'a, L: Layout> {
    s: &'a State<L>,
    t: &'a GameTable,
    of: Of<'a>,
    ability: &'a Ability,
    /// The modes chosen for a modal spell, whose targets they are.
    modes: Option<(&'static Modal, ModePicks)>,
    player: Seat,
    itself: Itself<L>,
    /// The object an activated ability is of; none for a spell.
    source: Option<ObjectRef<L>>,
    priced: bool,
}

/// Whose targets they are.
#[derive(Clone, Copy)]
enum Of<'a> {
    /// A spell, cast as this face with these casting options.
    Spell(&'a Face, Castings),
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
            .then(|| Self::with(s, t, face, costs, ability, player, itself))
    }

    /// The targets of `ability`, the one of the spell `face`.
    fn with(
        s: &'a State<L>,
        t: &'a GameTable,
        face: &'a Face,
        costs: Castings,
        ability: &'a Ability,
        player: Seat,
        itself: Itself<L>,
    ) -> Self {
        Self {
            s,
            t,
            of: Of::Spell(face, costs),
            ability,
            modes: None,
            player,
            itself,
            source: None,
            priced: costs::priced(t),
        }
    }

    /// [`XTargets::of`] for the modal spell `face` with the modes `picks`, which are chosen before
    /// X (see CR 601.2b). None unless X decides whether the targets of some mode of it can be
    /// chosen ([`Modal::filled_by_x`]), be that mode among `picks` or not.
    #[cold]
    #[inline(never)]
    pub(in crate::casting) fn of_modes(
        s: &'a State<L>,
        t: &'a GameTable,
        face: &'a Face,
        costs: Castings,
        picks: ModePicks,
        player: Seat,
        itself: Itself<L>,
    ) -> Option<Self> {
        let ability = face.spell_ability_with(costs)?;
        let modal = ability.modes().filter(|modal| modal.filled_by_x())?;
        Some(Self {
            modes: Some((modal, picks)),
            ..Self::with(s, t, face, costs, ability, player, itself)
        })
    }

    /// The target specs that X may count or be compared with: the ability's own, or those of the
    /// modes chosen.
    fn specs(&self) -> Vec<&'a TargetSpec> {
        match self.modes {
            Some((modal, picks)) => modal.chosen(picks).flat_map(|mode| mode.targets).collect(),
            None => self.ability.targets().iter().collect(),
        }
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
                modes: None,
                player,
                itself,
                source,
                priced: false,
            })
    }

    /// What `spec` may choose without asking what X it is compared with, at every X of `protected`,
    /// those at which the protection of some permanent from the spell may change.
    fn domains(&self, spec: &TargetSpec, protected: &[u64]) -> TargetSet<L> {
        let of = |itself| domain(self.s, self.t, spec, self.player, itself, self.source);
        protected
            .iter()
            .fold(of(self.itself), |found, &x| TargetSet {
                objects: found.objects | of(self.itself.announcing(x)).objects,
                ..found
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
        let protected = match self.of {
            Of::Spell(..) => protection::starts(self.s, self.t, self.player, &self.itself, least),
            Of::Ability(_) => Vec::new(),
        };
        starts.extend(&protected);
        let specs = self.specs();
        for spec in &specs {
            let Some((stat, more)) = spec.required_x_stat() else {
                continue;
            };
            let objects = self.domains(spec, &protected).objects;
            for n in objects
                .one_per_stack()
                .sorted(|slot| self.s.filter_stat(self.t, slot, stat))
            {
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
            for spec in specs.iter().filter(|spec| spec.exactly_x) {
                let set = self.domains(spec, &protected);
                starts.extend(least + 1..=set.count(self.s).min(u8::MAX.into()));
            }
        }
        if self.t.rules_can_change_x_options()
            && let Of::Spell(face, _) = self.of
            && let Some(last) = SpellCosts::of(self.s, self.t, self.player).last_x_cost_drop(
                self.s,
                self.t,
                self.player,
                face,
            )
        {
            starts.extend(least + 1..=last);
        }
        if self.t.can(Capability::DynamicCastLimit)
            && let Of::Spell(face, _) = self.of
        {
            let barred = rule_change::prohibited_x_values(self.s, self.t, self.player, face);
            for &x in barred.single() {
                starts.extend([x, x + 1].into_iter().filter(|&x| x >= least));
            }
            // Where every second X is stopped, an interval begins at the first that is not.
            if barred.stride() == 2 {
                for start in &mut starts {
                    *start += u64::from(barred.stops_parity_of(*start));
                }
            }
        }
        vellum_kernel::sorting::sort(&mut starts);
        starts.dedup();
        starts
    }

    /// How far apart the values of X to try in one interval are ([`Self::boundaries`]): 2 where a
    /// rule stops every second one.
    pub(in crate::casting) fn stride(&self) -> u8 {
        match self.of {
            Of::Spell(face, _) if self.t.can(Capability::DynamicCastLimit) => {
                rule_change::prohibited_x_values(self.s, self.t, self.player, face).stride()
            }
            Of::Spell(..) | Of::Ability(_) => 1,
        }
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
            modes,
            itself,
            source,
            ..
        } = *self;
        if t.can(Capability::DividesDamage) && !self.divides(x) {
            return Ok(false);
        }
        // "Of the creature type of your choice": one type must have targets the caster can pay for.
        if self.priced
            && t.can(Capability::ReadsChosen)
            && let Some(types) = chosen_type::to_try(s, t, ability.targets().iter(), itself)
        {
            for chosen in types {
                let itself = itself.choosing(chosen);
                if (Self { itself, ..*self }).allows(x, probe, pays)? {
                    return Ok(true);
                }
            }
            return Ok(false);
        }
        let (face, cast_costs) = match of {
            Of::Spell(face, cast_costs) => (face, cast_costs),
            Of::Ability(words) => {
                let words = || words;
                let ability = Some(ability);
                let aimed = targetable_through(s, t, ability, player, itself, x, source, words);
                return Ok(aimed && pays(Raise::NONE)?);
            }
        };
        let itself = itself.announcing(x);
        if (t.can(Capability::DynamicCastLimit)
            && itself.spell.is_some_and(|slot| {
                rule_change::prohibits_cast_at_x(s, t, player, (slot, face), x, probe)
            }))
            || !within_x_max(s, t, player, itself.spell, face, cast_costs, x)?
            || !match modes {
                Some((modal, picks)) => (modal.chosen(picks))
                    .all(|mode| specs_fillable(s, t, mode.targets, player, itself, x, None)),
                None => targetable(s, t, Some(ability), player, itself, x, None),
            }
        {
            return Ok(false);
        }
        if let Some((modal, picks)) = modes
            && self.priced
        {
            costs::modes_payable(s, t, modal, picks, face, player, itself, x, pays)
        } else if self.priced {
            costs::some_payable(s, t, Some(ability), face, player, itself, x, pays)
        } else {
            pays(Raise::NONE)
        }
    }

    /// Whether every amount divided among X targets leaves at least one for each with this X.
    fn divides(&self, x: u64) -> bool {
        if let Some((modal, picks)) = self.modes {
            return (modal.chosen(picks)).all(|mode| shares_allow_x(mode.effect, mode.targets, x));
        }
        let Behavior::Data(effect) = self.ability.body() else {
            return true;
        };
        shares_allow_x(effect, self.ability.targets(), x)
    }
}

/// Whether the least X of a spell is always its cheapest and always allowed if any X is: no rule in
/// the game prices a spell by its targets or by its mana value, or forbids casting it for its mana
/// value.
#[inline]
pub(in crate::casting) fn least_is_cheapest(t: &GameTable) -> bool {
    !costs::priced(t) && !t.rules_can_change_x_options()
}

/// Why the spell `face` can't be cast with any X of at least `least`, where X decides whether its
/// targets can be chosen. The outer None is for every other spell. `refused` says why the cost with
/// an X, and what the targets add to it, can't be paid.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments, reason = "the parts of one cast")]
#[allow(clippy::option_option, reason = "whether it was asked, and the answer")]
pub(in crate::casting) fn refusal<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    (slot, face_index, face, costs, increase): (L::Slot, FaceIx, &Face, Castings, u8),
    least: u8,
    probe: &CastProbe,
    refused: &mut dyn FnMut(u64, Raise) -> Option<Refusal<L>>,
) -> Option<Option<Refusal<L>>> {
    let itself = Itself::casting(slot, face_index, costs).costing_more(increase);
    if let Some(targets) = XTargets::of(s, t, face, costs, player, itself) {
        return Some(targets.refusal(least, probe, refused));
    }
    // Some modes, one X and targets for them must go together (see CR 700.2a).
    let modal = (face.spell_ability_with(costs)?.modes()).filter(|modal| modal.filled_by_x())?;
    // Where neither the targets nor a rule changes the cost, no X costs less than the least, and
    // modes whose targets don't depend on X can be cast with that one.
    let least_is_cheapest = least_is_cheapest(t);
    let protected = reads_x(s, t, &itself);
    if least_is_cheapest && let Some(refusal) = refused(u64::from(least), Raise::NONE) {
        return Some(Some(refusal));
    }
    let mut reason = Refusal::Target;
    let found = modal::some_complete(s, t, modal, face, costs, player, itself, &mut |picks| {
        if least_is_cheapest && !protected && !modal.picks_filled_by_x(picks) {
            return Ok(true);
        }
        let targets = XTargets::of_modes(s, t, face, costs, picks, player, itself);
        let refusal = targets.and_then(|targets| targets.refusal(least, probe, refused));
        Ok(match refusal {
            Some(refusal) => {
                reason = refusal;
                false
            }
            None => true,
        })
    });
    Some(match found {
        Ok(true) => None,
        Ok(false) => Some(reason),
        Err(_) => {
            probe.mark_incomplete();
            None
        }
    })
}
