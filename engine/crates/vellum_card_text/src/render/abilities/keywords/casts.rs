//! The keyword lines of abilities a cast triggers: cascade, prowess, extort, demonstrate,
//! storm and gravestorm.

use super::super::{Ability, Amount, Behavior, Effect, Objects, TriggerEvent};

/// Cascade's, prowess's or extort's whole ability (CR 702.85a, CR 702.108a, CR 702.101a),
/// each triggered by a cast.
pub(super) fn cast_keyword(ability: &Ability) -> Option<String> {
    let Behavior::Data(effect) = ability.body() else {
        return None;
    };
    let trigger = ability.trigger()?;
    if std::ptr::eq(effect, &raw const crate::ability::CASCADE)
        && trigger.is_this(TriggerEvent::Casts)
    {
        return Some("Cascade".to_owned());
    }
    if std::ptr::eq(effect, &raw const crate::ability::PROWESS_BONUS)
        && trigger.event == TriggerEvent::Casts
    {
        return Some("Prowess".to_owned());
    }
    if ability.is_extort() && trigger.event == TriggerEvent::Casts {
        return Some("Extort".to_owned());
    }
    if ability.is_demonstrate() {
        return Some("Demonstrate".to_owned());
    }
    None
}

/// Storm's whole ability (CR 702.40a), or gravestorm's (CR 702.69a).
pub(super) fn storm_line(ability: &Ability) -> Option<String> {
    if ability.is_gravestorm() {
        return Some("Gravestorm".to_owned());
    }
    if let Behavior::Data(Effect::CopySpell {
        spells: Objects::This,
        count: Amount::SpellsCastBefore,
        except: None,
        new_targets: true,
        controller: crate::Players::You,
    }) = ability.body()
        && ability
            .trigger()
            .is_some_and(|trigger| trigger.is_this(TriggerEvent::Casts))
    {
        return Some("Storm".to_owned());
    }
    None
}
