//! Walking what the mana that an ability makes may be spent on, and what it adds to the spell.

use crate::mana::{ManaRestriction, Rider};

use super::{Node, Visit};

impl ManaRestriction {
    /// The filters and players the restriction names.
    pub fn walk(&self, visit: Visit) {
        self.cast.walk(visit);
        if let Some(abilities) = self.also.ability_sources() {
            abilities.walk(visit);
        }
        match self.rider {
            Some(Rider::Rule(rule)) => rule.players.walk(visit),
            Some(Rider::RuleFor { spells, rule }) => {
                spells.walk(visit);
                rule.players.walk(visit);
            }
            Some(Rider::Gains {
                spells,
                modifications,
                ..
            }) => {
                spells.walk(visit);
                for modification in modifications {
                    modification.walk(visit);
                }
            }
            // The ability is one of the face's own, which is walked with them.
            Some(
                Rider::Triggers { spells, .. }
                | Rider::TriggersThisTurn { spells, .. }
                | Rider::WheneverCast { spells, .. }
                | Rider::OfferExileOnResolution { spells, .. },
            ) => {
                spells.walk(visit);
            }
            Some(Rider::EntersWithCounters {
                spells, counter, ..
            }) => {
                spells.walk(visit);
                visit(Node::PlacedCounter(counter));
            }
            Some(Rider::EntersWithCountersBy {
                spells,
                counter,
                amount,
            }) => {
                spells.walk(visit);
                visit(Node::PlacedCounter(counter));
                amount.walk(visit);
            }
            Some(Rider::CopyPaidAction { .. }) | None => {}
        }
    }
}
