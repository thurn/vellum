//! Classification of the permissions to cast spells from a graveyard.
//!
//! Implements: none. Validates the filters and the costs of such permissions.

use vellum_card::{AddedGrant, CostPart, Filter, Governed, Stat, StatValue};

use super::spell::{of_a_spell_whatever_x, of_a_spells_characteristics};
use super::{RuleKind, Unchecked};

/// [`RuleKind::of`] for a permission to cast any number of spells from a graveyard, for their own
/// costs and `parts` ([`Governed::CastFromGraveyard`]) or for a keyword's alone
/// ([`Governed::GraveyardKeyed`]).
pub(super) fn of_casts(what: Governed) -> Result<RuleKind, Unchecked> {
    if let Governed::GraveyardKeyed { cards, .. } = what {
        // No code asks for an X in the cost it gives.
        return if of_a_spell_whatever_x(cards) {
            Ok(RuleKind::GraveyardKeyed)
        } else {
            Err(Unchecked::Filter)
        };
    }
    if let Governed::CastFromGraveyardForLife(spells) = what {
        return if reads_card(spells) {
            Ok(RuleKind::CastFromGraveyard)
        } else {
            Err(Unchecked::Filter)
        };
    }
    let Governed::CastFromGraveyard { spells, parts, .. } = what else {
        return Err(Unchecked::Rule);
    };
    // Life is paid as the spell becomes cast, and forage with the spell's other parts.
    let forage = matches!(parts, [part] if part.is_forage()
        && part.alternatives().len() == usize::from(AddedGrant::MOST_WAYS));
    if !matches!(parts, [] | [CostPart::Life(_)]) && !forage {
        return Err(Unchecked::Rule);
    }
    // A cost paid with objects is read of the face alone, which can't say what a
    // characteristic-defining ability makes of its power.
    if of_a_spells_characteristics(spells) || !forage && reads_card(spells) {
        Ok(RuleKind::CastFromGraveyard)
    } else {
        Err(Unchecked::Filter)
    }
}

/// Whether each part of a filter asks for the power or the toughness of the card, compared with a
/// number, or for what [`of_a_spells_characteristics`] admits: "creature spells with power or
/// toughness 1 or less". The reader has the card to read them of.
pub(super) fn reads_card(filter: Filter) -> bool {
    if let Filter::All(parts) | Filter::AnyOf(parts) = filter {
        parts.iter().all(|&part| reads_card(part))
    } else {
        matches!(
            filter,
            Filter::Stat {
                stat: Stat::Power | Stat::Toughness,
                value: StatValue::Number(_),
                ..
            } | Filter::GraveArrival(_)
        ) || of_a_spells_characteristics(filter)
    }
}
