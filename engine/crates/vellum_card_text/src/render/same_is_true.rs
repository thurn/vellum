//! "The same is true for ...": one instruction repeated for one keyword after another.

use super::Ctx;
use super::filters::Kind;
use super::words::{keywords, list};
use crate::effect::{Amount, Comparison, Condition, Effect, Objects, Players};
use crate::filter::Filter;
use crate::{Duration, Keywords, Modification, Zone};

/// "[Objects] gain [keyword] [duration] if a [kind] in your graveyard has [keyword]", or "if
/// you control a [kind] with [keyword]".
#[derive(Clone, Copy, PartialEq)]
struct Gained {
    /// Where the permanent or card that has the keyword is looked for.
    zone: Zone,
    kind: Filter,
    gainers: Objects,
    duration: Duration,
}

/// The parts of such an instruction, and its keyword. The condition and the gain must name
/// the same keyword.
fn gained(effect: &Effect) -> Option<(Gained, Keywords, &Effect)> {
    let Effect::If {
        condition:
            Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: zone @ (Zone::Graveyard | Zone::Battlefield),
                    filter:
                        Filter::All(&[kind, Filter::Whose(&Players::You), Filter::Keywords(had)]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
        then,
        otherwise: None,
    } = *effect
    else {
        return None;
    };
    let Effect::Modify {
        objects,
        modifications: &[Modification::AddKeywords(gained)],
        duration,
    } = *then
    else {
        return None;
    };
    let shared = Gained {
        zone,
        kind,
        gainers: objects,
        duration,
    };
    (had == gained).then_some((shared, gained, then))
}

impl Ctx {
    /// "Creatures you control gain flying until end of turn if a creature card in your
    /// graveyard has flying. The same is true for first strike, ..., and vigilance." The keyword
    /// may instead be asked of the permanents you control.
    pub(super) fn same_is_true(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [first, rest @ ..] = effects else {
            return None;
        };
        if rest.is_empty() {
            return None;
        }
        let (shared, keyword, gain) = gained(first)?;
        let mut others = Vec::new();
        for effect in rest {
            let (next, keyword, _) = gained(effect)?;
            let [name] = <[String; 1]>::try_from(keywords(keyword)).ok()?;
            if next != shared {
                return None;
            }
            others.push(name);
        }
        let [name] = <[String; 1]>::try_from(keywords(keyword)).ok()?;
        let gain = self.effect(gain).join(" ");
        let what = Kind::of_zone(shared.zone);
        let kind = self.noun(shared.kind, what).indefinite(what);
        let has = if shared.zone == Zone::Battlefield {
            format!("you control {kind} with {name}")
        } else {
            format!("{kind} in your graveyard has {name}")
        };
        Some(vec![
            format!("{gain} if {has}"),
            format!("the same is true for {}", list(&others, "and")),
        ])
    }
}
