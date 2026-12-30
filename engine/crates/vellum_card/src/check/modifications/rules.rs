//! What the card table refuses of a rule change: one that the engine reads nowhere, or not for these
//! players, spells or times.

use super::{changes_spell, given_costs, unlock_cost_of_a_spell};
use crate::HandSize;
use crate::check::{Checked, Malformed, Scope, both, scope, valid_rule};
use crate::continuous::{Governed, RuleChange, SpellCost, When};
use crate::effect::{Amount, Comparison, Objects};
use crate::filter::{Filter, Stat, StatValue};
use crate::ids::Zone;

/// Whether the engine can count the spells a [`Governed::SpellCap`] caps: every spell, which
/// `Count::SpellsCast` counts, noncreature spells at one, which `TurnFlag::NoncreatureSpellCast`
/// notes, or spells without a card type, or with or without a subtype, which
/// `Tallies::counted_casts` counts.
const fn spell_cap_counted(spells: &Filter) -> bool {
    matches!(
        spells,
        Filter::Any
            | Filter::Not(Filter::Types(_) | Filter::SubtypeWord(_))
            | Filter::SubtypeWord(_)
    )
}

impl Scope<'_> {
    /// A maximum hand size is changed as usual, never forbidden. "Seven minus [amount]"
    /// ([`HandSize::SevenMinus`]) and "equal to [amount]" ([`HandSize::SetTo`]) are read each
    /// time the size is asked for, so they need the
    /// permanent of a static ability to count for, and an amount that no resolution holds.
    const fn hand_size(self, size: HandSize, when: When) -> Checked {
        if !matches!(when, When::AsUsual) {
            return Err(Malformed::Rules);
        }
        let (HandSize::SevenMinus(amount) | HandSize::SetTo(amount)) = size else {
            return Ok(());
        };
        if !matches!(self.ability.kind(), crate::AbilityKind::Static) || amount.needs_a_resolution()
        {
            return Err(Malformed::NotYet(
                "a hand size counted outside a static ability",
            ));
        }
        self.amount(amount)
    }

    #[allow(clippy::too_many_lines)] // One check per kind of rule a card may change.
    pub(in crate::check) const fn rule(self, rule: &RuleChange) -> Checked {
        if !valid_rule(Some(rule)) || !given_costs::pays_supported_parts(rule) {
            return Err(Malformed::Rules);
        }
        // The rule is read with no resolution once it has begun.
        if let Some(Objects::All { filter, .. }) = rule.what.about()
            && filter.attacks_a_player_an_ability_finds()
        {
            return Err(scope::FOUND_BY_A_RESOLUTION);
        }
        // The effect keeps the ability's target, which the rules read themselves.
        if rule.what.is_about_what_the_target_damages() {
            return if matches!(self.ability.kind(), crate::AbilityKind::Static) {
                Err(Malformed::Rules)
            } else {
                self.objects(&Objects::Target(crate::SpecIx::new(0)))
            };
        }
        // "You may choose not to untap this artifact during your untap step" is the one
        // choice a player may make not to follow a rule: of the permanent itself.
        if matches!(rule.when, When::Optionally)
            && !matches!(rule.what, Governed::UntapInUntapStep(Objects::This))
        {
            return Err(Malformed::Rules);
        }
        // A kind of spell that is permitted as usual changes nothing: only the mark for a next
        // spell names one so ([`crate::NextSpellFlash`], [`crate::effect::storm_spells`]), and it is checked apart.
        if matches!(rule.what, Governed::CastSpells(_)) && matches!(rule.when, When::AsUsual) {
            return Err(Malformed::Rules);
        }
        if let Err(malformed) = changes_spell(rule.what) {
            return Err(malformed);
        }
        if let Governed::MaximumHandSize(size) = rule.what {
            return self.hand_size(size, rule.when);
        }
        // "An additional creature each combat for each Equipment attached to this creature" is
        // counted anew at each declaration, so it needs a permanent that says it then.
        if let Governed::BlockAdditionalAmount(_, amount) = rule.what {
            return if matches!(self.ability.kind(), crate::AbilityKind::Static)
                && !amount.needs_a_resolution()
            {
                self.amount(amount)
            } else {
                Err(Malformed::NotYet(
                    "a number of additional blocks counted outside a static ability",
                ))
            };
        }
        if let Governed::PlayerProtection(protection) = rule.what {
            return self.player_protection(&protection, rule.when);
        }
        if self.limits_nothing(rule.what) || unlock_cost_of_a_spell(rule.what) {
            return Err(Malformed::Rules);
        }
        // "with mana value X or less, where X is the number of time counters on this": the
        // reader counts them on each permanent that offers the cost.
        if let Governed::AlternativeCost {
            spells:
                Filter::Stat {
                    stat: Stat::ManaValue,
                    cmp: Comparison::AtMost,
                    value: StatValue::Amount(Amount::Counters(Objects::This, _)),
                },
            cost: Some(_),
            nth: None,
            ..
        } = rule.what
            && matches!(self.ability.kind(), crate::AbilityKind::Static)
        {
            return Ok(());
        }
        // Only a resolving effect can count from when it begins, and it keeps one player's total.
        if matches!(rule.what, Governed::MoreSpellsThisTurn(_)) {
            let started = !matches!(self.ability.kind(), crate::AbilityKind::Static);
            return if started && matches!(rule.players, crate::Players::You) {
                Ok(())
            } else {
                Err(Malformed::Rules)
            };
        }
        if let Governed::CantAttackMatchingPlaneswalkers { attackers, .. } = rule.what {
            return self.players(&attackers);
        }
        if let Governed::AttackPlayer(attacked) = rule.what {
            return self.players(&attacked);
        }
        if let Governed::AttackPlayersOrPlaneswalkers(objects, attacked) = rule.what {
            return both(self.objects(&objects), self.players(&attacked));
        }
        if let Governed::SpellCap { spells, .. } = rule.what {
            return if spell_cap_counted(&spells) {
                self.filter(&spells)
            } else {
                Err(Malformed::SpellCap)
            };
        }
        // "Attacking doesn't cause creatures you control to tap this combat if [this] is
        // untapped": an effect's alone, for its controller, on the ability's own source.
        if let Governed::AttackingDoesntTap {
            creatures,
            while_untapped,
        } = rule.what
        {
            if let Objects::All {
                zone: Zone::Battlefield,
                filter,
            } = creatures
                && !matches!(self.ability.kind(), crate::AbilityKind::Static)
                && matches!(while_untapped, Objects::This)
                && matches!(rule.when, When::AsUsual)
                && matches!(rule.players, crate::Players::You)
            {
                return self.filter(&filter);
            }
            return Err(Malformed::Rules);
        }
        if let Some(objects) = rule.what.objects_it_must_have() {
            return self.objects(objects);
        }
        if let Governed::BlockedBy { by, .. } = rule.what {
            return self.blocked_by(by);
        }
        if let Governed::ReachAgainst(_, attackers) = rule.what {
            return self.filter(attackers);
        }
        if let Governed::AttackCostPart { cost, .. } | Governed::AttackOrBlockCostPart(cost) =
            rule.what
        {
            return self.cost_to_attack(cost);
        }
        if let Governed::BlockCostAgainst {
            attackers, cost, ..
        } = rule.what
        {
            return super::both(self.filter(attackers), Self::cost_to_block(cost));
        }
        if let Governed::Counter(Objects::All {
            zone: Zone::Stack,
            filter,
        })
        | Governed::UntapAtMost {
            permanents: filter, ..
        }
        | Governed::EnteringCausesNoTriggers(filter)
        | Governed::DyingCausesNoTriggers(filter) = rule.what
        {
            return self.filter(&filter);
        }
        if let Governed::EnteringCausesNoTriggersOf { entering, sources } = rule.what {
            return super::both(self.filter(&entering), self.filter(&sources));
        }
        // The spells of a turn are counted from the first, by the filter alone: before one is
        // cast, nothing it targets is known.
        if let Governed::SpellCosts {
            spells,
            nth: Some(nth),
            ..
        }
        | Governed::AlternativeCost {
            spells,
            nth: Some(nth),
            ..
        } = rule.what
            && (nth == 0 || spells.reads_spell_targets())
        {
            return Err(Malformed::Rules);
        }
        if let Governed::TriggersAgain { .. } = rule.what {
            return self.triggers_again(rule.what);
        }
        if let Some((cost, by)) = rule.what.ability_cost()
            && !cost.is_one_change(by)
        {
            return Err(Malformed::Rules);
        }
        if let Governed::AbilityCostPart { cost, part } = rule.what {
            return if cost.adds_only_a_part() && part.adds_to_abilities().is_some() {
                self.cost_to_attack(part)
            } else {
                Err(Malformed::Rules)
            };
        }
        // So is a part added to each spell for its mana symbols, which a static ability says.
        if let Governed::SpellCosts {
            spells,
            change: SpellCost::PartPerSymbol(part, _),
            nth,
        } = rule.what
        {
            return if nth.is_none()
                && matches!(spells, Filter::Any)
                && matches!(self.ability.kind(), crate::AbilityKind::Static)
                && !self.ability.zones().contains(Zone::Stack)
                && part.adds_to_abilities().is_some()
            {
                self.cost_to_attack(part)
            } else {
                Err(Malformed::Rules)
            };
        }
        // Strive's increase is a spell's own: its static ability works only on the stack.
        if let Governed::SpellCosts {
            spells,
            change: SpellCost::PerExtraTarget(_),
            ..
        } = rule.what
        {
            let zones = self.ability.zones();
            return if matches!(self.ability.kind(), crate::AbilityKind::Static)
                && zones.contains(Zone::Stack)
                && crate::ZoneSet::STACK.includes(zones)
                && matches!(spells, Filter::Any)
                && matches!(rule.players, crate::Players::You)
            {
                Ok(())
            } else {
                Err(Malformed::Strive)
            };
        }
        if !self.per_target_checked(rule.what) || !self.target_controller_checked(rule.what) {
            return Err(Malformed::Rules);
        }
        if !self.target_life_checked(rule.what) {
            return Err(Malformed::TargetLife);
        }
        // What a target changes is found before the spell's own symbols are looked at, so it can't
        // tell how much a change of colored mana alone is worth.
        if let Governed::SpellCosts { spells, change, .. } = rule.what
            && (!change.takes_its_symbols()
                || (change.is_of_colored_mana() && spells.reads_spell_targets()))
        {
            return Err(Malformed::ReductionSymbols);
        }
        if let Some(checked) = self.counted_spell_cost(rule.what) {
            return checked;
        }
        if let Governed::SpellCosts { spells, change, .. } = rule.what
            && let Some(condition) = change.target_controller_condition()
        {
            return both(self.spell_filter(&spells), self.condition(condition));
        }
        if let Some(compared) = self.compared_group(rule) {
            return compared;
        }
        if let Governed::CastSpells(filter) = rule.what
            && matches!(rule.when, When::Never)
        {
            // Read as the effect begins, so only a triggered ability has the spell to read.
            if filter.is_mana_value_of_that_spell() {
                return self.amount(&Amount::ManaValue(Objects::TriggeredOn));
            }
            return self.check_cast_limits(&filter);
        }
        Ok(())
    }

    /// Whether `what` is a limit with nothing to limit. "Can't untap more than no lands" is that
    /// they don't untap ([`Governed::UntapInUntapStep`]), and the untap step asks for at least
    /// one. A permission for one cast each turn is a static ability's: a cast uses up that of the
    /// permanent with the ability, and a resolved effect has no permanent. So is a permission for
    /// the cards its controller exiled, which is read only of permanents.
    const fn limits_nothing(self, what: Governed) -> bool {
        matches!(what, Governed::UntapAtMost { limit: 0, .. })
            || (matches!(
                what,
                Governed::CastFromLibraryTopOnceEachTurn { .. }
                    | Governed::PlayFromLibraryTopOnceEachTurn { .. }
                    | Governed::PlayFromExileOnceEachTurn { .. }
                    | Governed::PlayFromYourExile { .. }
            ) && !matches!(self.ability.kind(), crate::AbilityKind::Static))
    }

    const fn check_cast_limits(self, filter: &Filter) -> Checked {
        if let Filter::Stat {
            stat: Stat::ManaValue,
            cmp: Comparison::MoreThan,
            value: StatValue::Amount(amount),
        } = filter
        {
            return Scope {
                for_a_player: true,
                ..self
            }
            .amount(amount);
        }
        // Nothing reads any other amount of a spell yet to be cast.
        if let Filter::Stat {
            value: value @ (StatValue::Amount(_) | StatValue::TriggeringPower),
            ..
        } = filter
        {
            return Err(Malformed::StatValue(*value));
        }
        if let Filter::All(filters) | Filter::AnyOf(filters) = filter {
            if filter.stat_values() > 1 {
                return Err(Malformed::TwoStatValues);
            }
            let mut i = 0;
            while i < filters.len() {
                if let Err(malformed) = self.check_cast_limits(&filters[i]) {
                    return Err(malformed);
                }
                i += 1;
            }
        }
        Ok(())
    }
}
