//! The kind of a change that gives spells a way to pay for them.
//!
//! Implements: none. Classifies rule changes described by card definitions.

use vellum_card::{Comparison, Filter, Governed, Stat, StatValue};

use super::{RuleKind, Unchecked, of_a_spells_characteristics, of_cast_zone_and_characteristics};

/// The kind of `what`, a static ability's grant of convoke, assist or another way of paying, of a
/// triggered ability a spell has as it is cast, or of casualty to the first spell of a turn.
pub(super) fn of_payment(what: Governed) -> Result<RuleKind, Unchecked> {
    let (spells, kind) = if let Some((spells, _)) = what.given_payment() {
        (spells, RuleKind::GrantPayment)
    } else if let Some(spells) = what.given_assist() {
        // Another player's mana is one more way to pay for a spell.
        (spells, RuleKind::GrantPayment)
    } else if let Some((spells, _)) = what.given_casualty() {
        // How many instances a spell has is asked of the spell alone, without its zone.
        return if of_a_spells_characteristics(spells) {
            Ok(RuleKind::GrantCasualty)
        } else {
            Err(Unchecked::Filter)
        };
    } else if let Governed::GrantCastAbility { spells, .. } = what
        && of_a_spell_up_to_an_amount(spells)
    {
        return Ok(RuleKind::GrantCastAbility);
    } else if let Governed::GrantCastAbility { spells, .. }
    | Governed::GrantFirstCastAbility { spells, .. } = what
    {
        (spells, RuleKind::GrantCastAbility)
    } else {
        return Err(Unchecked::Rule);
    };
    // "Noncreature spells you cast from exile have convoke": the zone is read of the spell as
    // its cost is paid, as a cost change's is.
    if !of_a_spells_characteristics(spells) && !of_cast_zone_and_characteristics(spells) {
        return Err(Unchecked::Filter);
    }
    Ok(kind)
}

/// Whether `spells` asks, beside a spell's characteristics and the zone it is cast from, for a
/// mana value no greater than an amount, as "with mana value X or less, where X is the total
/// amount of life your opponents have lost this turn" does. The amount is counted as the spell
/// becomes cast, which only the reader of a granted cast ability does.
fn of_a_spell_up_to_an_amount(spells: Filter) -> bool {
    if let Filter::All(filters) = spells {
        filters
            .iter()
            .all(|&filter| of_a_spell_up_to_an_amount(filter))
    } else if let Filter::Stat {
        stat: Stat::ManaValue,
        cmp: Comparison::AtMost,
        value: StatValue::Amount(_),
    } = spells
    {
        true
    } else {
        of_a_spells_characteristics(spells) || of_cast_zone_and_characteristics(spells)
    }
}

/// The kind of a change that gives the spells `spells` accepts blitz for their mana cost. It may ask
/// for a least mana value, as "with mana value 4 or greater", because the caster then announces an X
/// that reaches it ([`vellum_card::KeyedGrant::least_x`]). It may name no other mana value, since
/// nothing keeps X from passing one.
pub(super) fn of_blitz(spells: Filter) -> Result<RuleKind, Unchecked> {
    if let Filter::All(filters) = spells {
        for &filter in filters {
            of_blitz(filter)?;
        }
        return Ok(RuleKind::KeyedCost);
    }
    let is_read = match spells.stat_number(Stat::ManaValue) {
        Some((comparison, _)) => comparison == Comparison::AtLeast,
        None => of_a_spells_characteristics(spells),
    };
    is_read
        .then_some(RuleKind::KeyedCost)
        .ok_or(Unchecked::Filter)
}
