//! The template of a keyword counter for each ability that cards in your graveyard have:
//! "put a flying counter on any creature you control if a creature card in your graveyard has
//! flying. Repeat this process for first strike, ..."

use super::Ctx;
use super::words::{list, with_article};
use crate::characteristics::{Keywords, Types};
use crate::counter::CounterKind;
use crate::effect::{Amount, Comparison, Condition, Effect, Objects, Players};
use crate::filter::Filter;
use crate::ids::Zone;

impl Ctx {
    /// One step for each keyword counter, and then the instruction that reads how many
    /// counters those steps put. The "hexproof from" steps are hexproof ones, so the printed
    /// list names them by "hexproof" alone.
    pub(super) fn keyword_counter_process(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let (last, steps) = effects.split_last()?;
        if !matches!(
            last,
            Effect::AddCounters {
                count: Amount::CountersPutThisWay,
                ..
            }
        ) {
            return None;
        }
        let kinds = steps.iter().map(step_kind).collect::<Option<Vec<_>>>()?;
        let mut names: Vec<String> = kinds
            .iter()
            .filter(|kind| !kind.keywords().hexproof_from_quality())
            .map(|kind| kind.name().to_owned())
            .collect();
        if names.is_empty() {
            return None;
        }
        let first = names.remove(0);
        let after = self.effect(last).join(", then ");
        let counter = with_article(&format!("{first} counter"));
        let mut text = format!(
            "put {counter} on any creature you control if a creature card in your graveyard has \
             {first}"
        );
        if !names.is_empty() {
            text = format!("{text}. Repeat this process for {}", list(&names, "and"));
        }
        Some(vec![format!("{text}. Then {after}")])
    }
}

/// The kind of counter a step puts: "if a creature card in your graveyard has [the ability],
/// put a [kind] counter on a creature you control of your choice".
fn step_kind(step: &Effect) -> Option<CounterKind> {
    let Effect::If {
        condition: Condition::Compare(Amount::Count(cards), Comparison::AtLeast, Amount::Fixed(1)),
        then:
            &Effect::Sequence(
                [
                    Effect::Choose {
                        optional: false, ..
                    },
                    put,
                ],
            ),
        otherwise: None,
    } = *step
    else {
        return None;
    };
    let Objects::InZoneOf {
        zone: Zone::Graveyard,
        players: Players::You,
        filter: Filter::All(parts),
    } = *cards
    else {
        return None;
    };
    let Effect::AddCounters {
        kind,
        count: Amount::Fixed(1),
        ..
    } = *put
    else {
        return None;
    };
    // Plain hexproof excludes the cards that have only a "hexproof from".
    let ability = kind.keywords();
    let narrowed = match parts {
        [Filter::Types(Types::CREATURE), Filter::Keywords(had)] => {
            *had == ability && ability != Keywords::HEXPROOF
        }
        [
            Filter::Types(Types::CREATURE),
            Filter::Keywords(had),
            Filter::Not(_),
        ] => *had == ability && ability == Keywords::HEXPROOF,
        _ => false,
    };
    narrowed.then_some(kind)
}
