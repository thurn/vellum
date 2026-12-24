//! Replacement clauses that name the battlefield or count players: "if a creature an opponent
//! controls would die, exile it instead", and "... for each opponent who lost life this turn".

use super::Ctx;
use super::filters::{Kind, zone_name};
use super::replacements::replacement_destination;
use super::words::with_article;
use crate::Types;
use crate::counter::CounterKind;
use crate::effect::{Condition, Players};
use crate::filter::Filter;
use crate::ids::Zone;

impl Ctx {
    /// "If [objects] would be put into [zone], [instead]", for a filter that names the
    /// battlefield among others, so the move is from there and Oracle text does not say "from
    /// anywhere". A creature put into a graveyard from there dies ([CR 700.4]): "The term dies
    /// means 'is put into a graveyard from the battlefield.'" `None` for any other filter.
    ///
    /// [CR 700.4]: https://yawgatog.com/resources/magic-rules/#R7004
    pub(super) fn battlefield_put_into(
        &mut self,
        objects: Filter,
        zone: Zone,
        instead: Zone,
    ) -> Option<String> {
        let Filter::All(parts) = objects else {
            return None;
        };
        if !parts.contains(&Filter::InZone(Zone::Battlefield)) {
            return None;
        }
        let kind = Kind::Permanent;
        let what = with_article(&self.noun(objects, kind).singular(kind));
        let creature = parts.contains(&Filter::Types(Types::CREATURE));
        if creature && zone == Zone::Graveyard && instead == Zone::Exile {
            return Some(format!("if {what} would die, exile it instead"));
        }
        let place = if zone == Zone::Exile {
            "exile".to_owned()
        } else {
            with_article(zone_name(zone))
        };
        let instead = replacement_destination(instead);
        Some(format!("if {what} would be put into {place}, {instead}"))
    }

    /// "Each other [what] enters with an additional +1/+1 counter on it for each opponent who
    /// lost life this turn".
    pub(super) fn others_enter_for_players_who(
        &mut self,
        what: &str,
        kind: CounterKind,
        players: Players,
        condition: Condition,
    ) -> String {
        let name = kind.name();
        let (one, _) = self.players_who(players, condition);
        format!("each other {what} enters with an additional {name} counter on it for each {one}")
    }
}
