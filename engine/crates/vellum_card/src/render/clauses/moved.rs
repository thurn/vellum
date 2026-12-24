//! The objects an instruction moves, named with where they are: "all graveyards", "target creature
//! card from a graveyard".

use crate::effect::{Objects, Players};
use crate::filter::Filter;
use crate::render::Ctx;
use crate::target::TargetKind;

impl Ctx {
    /// Objects an instruction moves: a whole zone is "all cards from target player's
    /// library".
    pub(in crate::render) fn moved(&mut self, objects: Objects) -> String {
        match objects {
            // "Exile target player's graveyard": a graveyard is named whole.
            Objects::InZoneOf {
                zone: crate::Zone::Graveyard,
                players,
                filter: crate::Filter::Any,
            } => {
                let several = matches!(*players, Players::Target(n) if self.target_is_plural(n));
                let graveyard = if several { "graveyards" } else { "graveyard" };
                format!("{} {graveyard}", self.possessive(*players))
            }
            // Rest in Peace's and Farewell's "exile all graveyards".
            Objects::All {
                zone: crate::Zone::Graveyard,
                filter: crate::Filter::Any,
            } => "all graveyards".to_owned(),
            Objects::InZoneOf {
                zone,
                players,
                filter: crate::Filter::Any,
            } => format!(
                "all cards from {} {}",
                self.possessive(*players),
                crate::render::filters::zone_name(zone)
            ),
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
            | Objects::LibraryTop { .. }
            | Objects::Matching(..)
            | Objects::ExceptThose(_)
            | Objects::ExceptThoseOf(..)
            | Objects::PutOntoBattlefieldWithThis
            | Objects::Convoked
            | Objects::WasAttachedToThis(_)
            | Objects::RevealedBy(_)
            | Objects::DrawnThisTurn(_)
            | Objects::Carried
            | Objects::CarriedYouControl
            | Objects::All { .. }
            | Objects::InZoneOf { .. }
            | Objects::CardsIn { .. }
            | Objects::Everywhere(_)
            | Objects::Paid(_)
            | Objects::Other(_)) => self.taken_from(other),
        }
    }

    /// Objects an instruction takes from where they are, as in "exile target creature card
    /// from a graveyard" or "you may cast target sorcery card from your graveyard".
    pub(in crate::render) fn taken_from(&mut self, objects: Objects) -> String {
        let own = self.own_graveyard_target(objects);
        let first_graveyard_target = matches!(objects, Objects::Target(spec) if
            self.mentioned.get(spec.index()) == Some(&false)
                && self.targets.get(spec.index()).is_some_and(|t| t.kind == TargetKind::GraveyardCard));
        let mut said = self.objects(objects);
        // "Target creature card from defending player's graveyard", whose filter names the
        // graveyard's owner.
        if first_graveyard_target
            && let Objects::Target(spec) = objects
            && (self.targets.get(spec.index())).is_some_and(|t| t.filter.reads_defending_player())
        {
            said = said.replacen(" they own", "", 1);
            said.push_str(" from defending player's graveyard");
        }
        if own {
            return said.replacen(" in your graveyard", " from your graveyard", 1);
        }
        if first_graveyard_target && !said.ends_with(" graveyard") {
            // "Exile up to X target cards from graveyards": X targets may come from several.
            let several = matches!(objects, Objects::Target(spec)
                if self.targets.get(spec.index())
                    .is_some_and(|t| t.up_to_x || t.exactly_x || t.up_to_carried));
            said.push_str(if several {
                " from graveyards"
            } else {
                " from a graveyard"
            });
            // "... from a graveyard that was put there this turn" (Abyssal Harvester).
            if let Objects::Target(spec) = objects
                && (self.targets.get(spec.index()))
                    .is_some_and(|t| t.filter.requires(Filter::PutIntoGraveyardThisTurn))
            {
                said.push_str(" that was put there this turn");
            }
        }
        said
    }
}
