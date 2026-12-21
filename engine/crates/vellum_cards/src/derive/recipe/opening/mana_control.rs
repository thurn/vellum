//! Opening positions for mana abilities gated by `only_if_you_control` disjunctions
//! (such as Verge lands' "Activate only if you control a Plains or an Island").

use vellum_card::words::Words;
use vellum_card::{AbilityKind, CardDef, Filter, ManaColor, Subtype};
use vellum_engine::CardTable;
use vellum_scenario::Permanent;

use super::Opening;
use super::mana::spend;
use crate::derive::position::Place;
use crate::names;

fn basic_land_for(filter: Filter) -> Option<&'static str> {
    let Filter::SubtypeWord(word) = filter else {
        return None;
    };
    match word.read(&Words::NONE) {
        Subtype::Plains => Some(names::PLAINS),
        Subtype::Island => Some(names::ISLAND),
        Subtype::Swamp => Some(names::SWAMP),
        Subtype::Mountain => Some(names::MOUNTAIN),
        Subtype::Forest => Some(names::FOREST),
        _ => None,
    }
}

/// For each mana ability with `only_if_you_control(Filter::AnyOf(parts))`, add an opening
/// per branch after the first with only a tapped basic land matching that branch, so
/// dropping or changing any branch of the disjunction is distinguished.
pub(super) fn append_if_you_control_openings(
    cards: &CardTable,
    def: &'static CardDef,
    openings: &mut Vec<Opening>,
) {
    for place in Place::of(def) {
        let Place::Battlefield(f) = place else {
            continue;
        };
        let face = def.face(f);
        for (index, ability) in face.abilities.iter().enumerate() {
            if ability.kind() != AbilityKind::Mana {
                continue;
            }
            let Some(Filter::AnyOf(parts)) = ability.only_if_you_control() else {
                continue;
            };
            let Some(color) = ManaColor::ALL
                .into_iter()
                .find(|&c| ability.produces().includes(c))
            else {
                continue;
            };
            for (branch, &part) in parts.iter().enumerate().skip(1) {
                let Some(land) = basic_land_for(part) else {
                    continue;
                };
                let mut out = Opening::new(
                    def,
                    place,
                    format!("spend gated mana from ability {index} via branch {branch}"),
                );
                out.fund(def, &[Permanent::new(land).tapped()]);
                spend(cards, def, out, color, 0, openings);
            }
        }
    }
}
