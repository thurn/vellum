//! City's-blessing replacement clauses: "each player draws a card. If you have the city's
//! blessing, instead only you draw a card." and "all creatures get -2/-2 until end of turn. If
//! you have the city's blessing, instead only creatures your opponents control get -2/-2 until
//! end of turn."

use super::Ctx;
use crate::Types;
use crate::effect::{Effect, Objects, Players};
use crate::filter::Filter;
use crate::ids::Zone;

impl Ctx {
    /// A default draw or creature modification followed by the alternative the city's blessing
    /// enables: "each player draws a card. If you have the city's blessing, instead only you
    /// draw a card" and "all creatures get -2/-2 until end of turn. If you have the city's
    /// blessing, instead only creatures your opponents control get -2/-2 until end of turn".
    pub(in crate::render) fn draw_instead_if_blessed(
        &mut self,
        condition: crate::Condition,
        then: &Effect,
        otherwise: Option<&Effect>,
    ) -> Option<Vec<String>> {
        let otherwise = otherwise?;
        if !matches!(
            condition,
            crate::Condition::Holds(_, crate::PlayerDesignation::CitysBlessing)
        ) {
            return None;
        }
        if let (
            Effect::Draw {
                player: blessed, ..
            },
            Effect::Draw {
                player: default, ..
            },
        ) = (then, otherwise)
        {
            let condition = self.condition(condition);
            let mut clauses = self.effect(otherwise);
            let saved = self.state_you;
            if *default == Players::EachPlayer && *blessed == Players::You {
                self.state_you = true;
                let draw = self.effect(then).join(". ");
                self.state_you = saved;
                clauses.push(format!("if {condition}, instead only {draw}"));
            } else {
                let draw = self.effect(then).join(". ");
                clauses.push(format!("if {condition}, {draw} instead"));
            }
            return Some(clauses);
        }
        if let (
            Effect::Modify {
                objects:
                    Objects::All {
                        zone: Zone::Battlefield,
                        filter: Filter::All(parts),
                    },
                modifications: mods_then,
                duration: dur_then,
            },
            Effect::Modify {
                objects:
                    Objects::All {
                        zone: Zone::Battlefield,
                        filter: Filter::Types(Types::CREATURE),
                    },
                modifications: mods_else,
                duration: dur_else,
            },
        ) = (then, otherwise)
            && mods_then == mods_else
            && dur_then == dur_else
            && parts.len() == 2
            && parts.contains(&Filter::Types(Types::CREATURE))
            && parts.contains(&Filter::Whose(&Players::EachOpponent))
        {
            let condition = self.condition(condition);
            let mut clauses = self.effect(otherwise);
            let blessed = self.effect(then).join(". ");
            clauses.push(format!("if {condition}, instead only {blessed}"));
            return Some(clauses);
        }
        None
    }
}
