//! "Each other creature you control gets +1/+1 if it has flying, +1/+1 if it has first strike,
//! and so on for double strike, ..., and partner": one bonus for each listed ability a creature
//! has, written as one instruction for each ability (Akroma, Vision of Ixidor).

use super::words::{keywords, list};
use crate::Zone;
use crate::characteristics::Types;
use crate::continuous::{Duration, Modification};
use crate::effect::{Effect, Objects, Players};
use crate::filter::Filter;

/// The bonus, and the ability a creature has to have for it, of one instruction: "other
/// creatures you control with [ability] get +N/+N until end of turn".
fn bonus(effect: &Effect) -> Option<((i8, i8), String)> {
    let &Effect::Modify {
        objects:
            Objects::Other(&Objects::All {
                zone: Zone::Battlefield,
                filter:
                    Filter::All(
                        &[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                            has,
                        ],
                    ),
            }),
        modifications: &[Modification::ModifyPt(power, toughness)],
        duration: Duration::EndOfTurn,
    } = effect
    else {
        return None;
    };
    let ability = match has {
        Filter::Keywords(set) => list(&keywords(set), "and"),
        Filter::HasProtection => "protection".to_owned(),
        Filter::HasPartner => "partner".to_owned(),
        _ => return None,
    };
    Some(((power, toughness), ability))
}

/// The one sentence that three or more such instructions with the same bonus say.
pub(super) fn listed_bonuses(effects: &[Effect]) -> Option<Vec<String>> {
    let bonuses: Vec<_> = effects.iter().map(bonus).collect::<Option<_>>()?;
    let [(pt, first), (second_pt, second), rest @ ..] = bonuses.as_slice() else {
        return None;
    };
    if rest.is_empty() || second_pt != pt || rest.iter().any(|(other, _)| other != pt) {
        return None;
    }
    let pt = format!("{:+}/{:+}", pt.0, pt.1);
    let others: Vec<String> = rest.iter().map(|(_, ability)| ability.clone()).collect();
    Some(vec![format!(
        "each other creature you control gets {pt} if it has {first}, {pt} if it has \
             {second}, and so on for {} until end of turn",
        list(&others, "and")
    )])
}
