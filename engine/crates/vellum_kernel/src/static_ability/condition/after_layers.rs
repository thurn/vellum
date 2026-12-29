//! Which results of the layers a condition reads, and what it may read once every layer has
//! applied.
//!
//! Implements: none. Validates conditions for the callers of the parent module.

use vellum_card::{Amount, Comparison, Condition, Filter, Node, Objects, Stat, StatValue};

use super::counted::{Counted, counted, different_powers};
use super::library_top::asked_of_top;
use super::{reads_filter, reads_results, supported};
use crate::static_ability::{Settled, read_when};

/// Whether the only layer result `condition` reads is who controls each permanent: it
/// asks what the top card of a player's library is, or
/// compares a devotion ([`Amount::Devotion`]) with a number. Devotion counts the mana costs of
/// the permanents a player controls, which copy effects alone change before the layers apply
/// (see CR 700.5a), so of the layers' results it reads only their controllers.
pub fn reads_only_controller(condition: &Condition) -> bool {
    let read = |amount: &Amount| {
        matches!(
            counted(amount),
            Some(Counted::Devotion(_) | Counted::Number(_))
        )
    };
    if let Condition::Compare(left, _, right) = condition {
        read(left) && read(right) && reads_results(condition)
    } else if let Condition::Not(condition) = condition {
        reads_only_controller(condition)
    } else {
        asked_of_top(condition).is_some()
    }
}

/// Whether `condition` asks for a keyword or toxic, as "as long as it has defender" does.
pub fn reads_keywords(condition: &Condition) -> bool {
    reads_filter(condition, |filter| {
        let mut asks = false;
        filter.walk(&mut |node| {
            asks |= matches!(node, Node::Filter(Filter::Keywords(_) | Filter::WithToxic));
        });
        asks
    })
}

/// [`supported`] for the "as long as" of an effect that is found once `settled` is final: one
/// that begins in layer 6 or after it may ask for the keywords of the permanent with the ability
/// or of the one that is attached to.
pub(crate) fn supported_once(condition: &Condition, settled: Settled) -> bool {
    if let Condition::Is(Objects::This | Objects::AttachedTo, filter) = condition {
        read_when(*filter, settled)
    } else if let Condition::Not(condition) = condition {
        supported_once(condition, settled)
    } else if let Condition::All(conditions) | Condition::Any(conditions) = condition {
        (conditions.iter()).all(|condition| supported_once(condition, settled))
    } else {
        supported(condition)
    }
}

/// Whether [`super::holds`] reads `condition` once every layer has applied, as a static ability's
/// rule change for players is (see [CR 613.11]): "These effects are applied after all other
/// continuous effects have been applied." Besides what [`supported`] accepts, it may compare
/// the number of different powers among permanents, as coven does
/// ([`Amount::Distinct`] of powers).
///
/// [CR 613.11]: https://yawgatog.com/resources/magic-rules/#R61311
pub(crate) fn supported_after_layers(condition: &Condition) -> bool {
    let amount = |amount: &Amount| counted(amount).is_some() || different_powers(amount).is_some();
    if let Condition::Compare(left, _, right) = condition {
        amount(left) && amount(right)
    } else if let Condition::Is(
        Objects::This,
        Filter::Stat {
            stat: Stat::Power,
            cmp: Comparison::Equal,
            value: StatValue::Even | StatValue::Odd,
        },
    ) = condition
    {
        true
    } else if let Condition::Not(condition) = condition {
        supported_after_layers(condition)
    } else if let Condition::All(conditions) | Condition::Any(conditions) = condition {
        conditions.iter().all(supported_after_layers)
    } else {
        supported(condition)
    }
}

#[cfg(test)]
mod tests {
    use vellum_card::{Condition, Filter, Keywords, LayerSpec, Modification, Objects, Types};

    use crate::static_ability::{Unapplied, applied, reads_keywords_in_layer_6};

    const DEFENDS: Condition = Condition::Is(Objects::This, Filter::Keywords(Keywords::DEFENDER));

    const fn of(condition: Condition, modifications: &'static [Modification]) -> LayerSpec {
        LayerSpec {
            affected: Objects::This,
            condition: Some(condition),
            modifications,
        }
    }

    /// "This creature has indestructible as long as it has defender" reads the keyword in layer 6,
    /// where the layers order it after the effects that take defender away. With a part in an
    /// earlier layer it would be read before any keyword is known (see CR 613.6).
    #[test]
    fn an_effect_that_begins_in_layer_6_or_7_may_last_as_long_as_there_is_a_keyword() {
        const GAINS: Modification = Modification::AddKeywords(Keywords::INDESTRUCTIBLE);
        const BIGGER: Modification = Modification::ModifyPt(1, 1);
        const ARTIFACT: Modification = Modification::AddTypes(Types::ARTIFACT);
        const NOT: Condition = Condition::Not(&DEFENDS);
        for condition in [DEFENDS, NOT, Condition::All(&[DEFENDS, NOT])] {
            for (modifications, in_layer_6) in [(&[GAINS][..], true), (&[BIGGER], false)] {
                let spec = of(condition, modifications);
                assert_eq!(applied(&spec), Ok(()));
                assert_eq!(reads_keywords_in_layer_6(&spec), in_layer_6);
            }
            assert_eq!(
                applied(&of(condition, &[ARTIFACT, GAINS])),
                Err(Unapplied::Condition)
            );
        }
        let types = Condition::Is(Objects::This, Filter::Types(Types::CREATURE));
        assert!(!reads_keywords_in_layer_6(&of(types, &[GAINS])));
    }
}
