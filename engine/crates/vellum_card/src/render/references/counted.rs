//! The noun of one object a count counts: "creature you control" in "for each creature you
//! control".

use super::super::Ctx;
use super::super::filters::{Kind, zone_name};
use crate::effect::Objects;
use crate::filter::Filter;
use crate::ids::Zone;

impl Ctx {
    /// "For each charge counter on this artifact", as mana is counted by counters: "Add {C}
    /// for each charge counter on this artifact" (Everflowing Chalice).
    pub(in crate::render) fn for_each_counter(
        &mut self,
        on: Objects,
        counter: crate::CounterKind,
    ) -> String {
        format!(
            "for each {} counter on {}",
            counter.name(),
            self.each_of(on)
        )
    }

    /// One of the objects counted, without its article: "creature you control".
    pub(in crate::render) fn one_of_counted(&mut self, objects: Objects) -> String {
        match objects {
            Objects::All { zone, filter } => {
                let kind = Kind::of_zone(zone);
                self.noun(filter, kind).singular_counted(kind)
            }
            // "For each other creature you control": `objects` would say "each other
            // creature", and "for each each other creature" repeats the word.
            Objects::Other(&Objects::All { zone, filter }) => {
                let kind = Kind::of_zone(zone);
                format!("other {}", self.noun(filter, kind).singular_counted(kind))
            }
            Objects::InZoneOf {
                zone,
                players,
                filter,
            } => {
                let owner = self.possessive(*players);
                let noun = self.noun(filter, Kind::Card(None));
                format!(
                    "{} in {owner} {}",
                    noun.every(Kind::Card(None), false),
                    zone_name(zone)
                )
            }
            Objects::DrawnThisTurn(&players) => {
                format!("card in {} hand drawn this turn", self.possessive(players))
            }
            // "For each instant and sorcery card exiled with it": the count follows the
            // sentence that names this object, so it is "it".
            // "For each card of the chosen type revealed this way": the cards the instruction
            // before revealed.
            // "For each card put into a graveyard this way": those of the cards the instruction
            // before moved that reached one.
            Objects::Matching(&Objects::Those, Filter::InZone(Zone::Graveyard)) => {
                "card put into a graveyard this way".to_owned()
            }
            Objects::Matching(&Objects::Those, filter) => {
                let card = Kind::Card(None);
                format!(
                    "{} revealed this way",
                    self.noun(filter, card).singular(card)
                )
            }
            Objects::Matching(&Objects::ExiledWithThis, filter) => {
                let card = Kind::Card(None);
                format!("{} exiled with it", self.noun(filter, card).singular(card))
            }
            // "For each artifact sacrificed this way": what the ability's own cost took.
            Objects::Paid(crate::CostAction::Sacrifice)
                if let Some(chosen) = self.ability.and_then(|a| a.cost().chosen_sacrifice()) =>
            {
                let kind = Kind::Permanent;
                let noun = self.noun(chosen.filter, kind).singular(kind);
                format!("{noun} sacrificed this way")
            }
            other @ (Objects::This
            | Objects::Target(_)
            | Objects::AttachedTo
            | Objects::Those
            | Objects::Each
            | Objects::LastOfThose
            | Objects::Sacrificed
            | Objects::DestroyedBySpell
            | Objects::TriggeredOn
            | Objects::TriggeredOnIn(_)
            | Objects::ThisIn(_)
            | Objects::Granter
            | Objects::ExiledWithThis
            | Objects::Pair
            | Objects::And(..)
            | Objects::RevealedBy(_)
            | Objects::LibraryTop { .. }
            | Objects::Matching(..)
            | Objects::ExceptThose(_)
            | Objects::PutOntoBattlefieldWithThis
            | Objects::Convoked
            | Objects::WasAttachedToThis(_)
            | Objects::Carried
            | Objects::CarriedYouControl
            | Objects::CardsIn { .. }
            | Objects::Everywhere(_)
            | Objects::Paid(_)
            | Objects::Other(_)) => self.objects(other),
        }
    }
}
