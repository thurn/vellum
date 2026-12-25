//! "The same is true for ...": one instruction repeated for one keyword after another.

use super::Ctx;
use super::filters::Kind;
use super::words::{keywords, list};
use crate::effect::{Amount, Comparison, Condition, Effect, Objects, Players};
use crate::filter::Filter;
use crate::{Duration, Keywords, Modification, Zone};

/// "[Objects] gain [keyword] [duration] if a [kind] in your graveyard has [keyword]".
#[derive(Clone, Copy, PartialEq)]
struct GainedFromGraveyard {
    kind: Filter,
    gainers: Objects,
    duration: Duration,
}

/// The parts of such an instruction, and its keyword. The condition and the gain must name
/// the same keyword.
fn gained_from_graveyard(effect: &Effect) -> Option<(GainedFromGraveyard, Keywords, &Effect)> {
    let Effect::If {
        condition:
            Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Graveyard,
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
    let shared = GainedFromGraveyard {
        kind,
        gainers: objects,
        duration,
    };
    (had == gained).then_some((shared, gained, then))
}

impl Ctx {
    /// "Creatures you control gain flying until end of turn if a creature card in your
    /// graveyard has flying. The same is true for first strike, ..., and vigilance."
    pub(super) fn same_is_true(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [first, rest @ ..] = effects else {
            return None;
        };
        if rest.is_empty() {
            return None;
        }
        let (shared, keyword, gain) = gained_from_graveyard(first)?;
        let mut others = Vec::new();
        for effect in rest {
            let (next, keyword, _) = gained_from_graveyard(effect)?;
            let [name] = <[String; 1]>::try_from(keywords(keyword)).ok()?;
            if next != shared {
                return None;
            }
            others.push(name);
        }
        let [name] = <[String; 1]>::try_from(keywords(keyword)).ok()?;
        let gain = self.effect(gain).join(" ");
        let card = Kind::Card(None);
        let kind = self.noun(shared.kind, card).indefinite(card);
        Some(vec![
            format!("{gain} if {kind} in your graveyard has {name}"),
            format!("the same is true for {}", list(&others, "and")),
        ])
    }
}
