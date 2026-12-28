//! Wordings of instructions about targets that a sentence of its own names first, or that are
//! listed together: "choose up to one target Vehicle you control. Until end of turn, it
//! becomes an artifact creature", "return up to one target creature card and up to one target
//! Mount card from your graveyard to your hand".

use super::Ctx;
use super::words::list;
use crate::continuous::{Duration, Modification};
use crate::effect::{Objects, Players};
use crate::filter::Filter;
use crate::target::{TargetKind, TargetSpec};
use crate::{Colors, Keywords, Types};

impl Ctx {
    /// "Return up to one target creature card, up to one target Mount card, and up to one
    /// target Vehicle card from your graveyard to your hand": targets joined by
    /// [`Objects::And`], all cards in their chooser's own graveyard, which the text names once.
    /// `None` for any other objects.
    pub(super) fn return_several_to_hand(&mut self, objects: Objects) -> Option<String> {
        const IN: &str = " in your graveyard";
        if !matches!(objects, Objects::And(..)) {
            return None;
        }
        if let Some(said) = self.return_from_graveyard_and_battlefield(objects) {
            return Some(said);
        }
        if self.one_of_each_color() {
            return Some(
                "for each color, return up to one target creature card of that color from your \
                 graveyard to your hand"
                    .to_owned(),
            );
        }
        let mut targets = Vec::new();
        let mut left = vec![objects];
        while let Some(next) = left.pop() {
            if let Objects::And(one, other) = next {
                left.extend([*other, *one]);
            } else if self.own_graveyard_target(next) {
                targets.push(next);
            } else {
                return None;
            }
        }
        let named: Vec<String> = targets
            .into_iter()
            .map(|target| {
                let said = self.objects(target);
                said.strip_suffix(IN).map(str::to_owned).unwrap_or(said)
            })
            .collect();
        Some(format!(
            "return {} from your graveyard to your hand",
            list(&named, "and")
        ))
    }

    /// "Return target creature card from a graveyard and target creature on the battlefield to
    /// their owners' hands": two targets that differ in where they are, so each says so.
    fn return_from_graveyard_and_battlefield(&mut self, objects: Objects) -> Option<String> {
        let Objects::And(&card @ Objects::Target(first), &permanent @ Objects::Target(second)) =
            objects
        else {
            return None;
        };
        if self.targets.get(first.index())?.kind != TargetKind::GraveyardCard
            || self.targets.get(second.index())?.kind != TargetKind::Permanent
        {
            return None;
        }
        let card = self.objects(card);
        // A card in one player's graveyard has said whose it is.
        let from = if card.contains("graveyard") {
            ""
        } else {
            " from a graveyard"
        };
        let permanent = self.objects(permanent);
        Some(format!(
            "return {card}{from} and {permanent} on the battlefield to their owners' hands"
        ))
    }

    /// Whether the targets are "up to one target creature card of that color from your
    /// graveyard" for each of the five colors, no card chosen twice.
    fn one_of_each_color(&self) -> bool {
        const COLORS: [Colors; 5] = [
            Colors::WHITE,
            Colors::BLUE,
            Colors::BLACK,
            Colors::RED,
            Colors::GREEN,
        ];
        self.targets.len() == COLORS.len()
            && self
                .targets
                .iter()
                .zip(COLORS)
                .enumerate()
                .all(|(i, (spec, color))| {
                    let Filter::All([what, colored, whose]) = spec.filter else {
                        return false;
                    };
                    let one = TargetSpec::up_to_one(TargetKind::GraveyardCard, spec.filter);
                    *spec == if i == 0 { one } else { one.distinct() }
                        && *what == Filter::Types(Types::CREATURE)
                        && *colored == Filter::Colors(color)
                        && *whose == Filter::Whose(&Players::You)
                })
    }

    /// "Choose up to one target Vehicle you control. Until end of turn, it becomes an artifact
    /// creature and gains haste": a target that may be left out, named in a sentence of its own.
    /// The words "artifact creature" say that it keeps its other types
    /// ([CR 205.1b](https://yawgatog.com/resources/magic-rules/#R2051b)).
    pub(super) fn chosen_becomes_artifact_creature(
        &mut self,
        objects: Objects,
        modifications: &[Modification],
        duration: Duration,
    ) -> Option<Vec<String>> {
        let Objects::Target(target) = objects else {
            return None;
        };
        let (
            &[
                Modification::AddTypes(types),
                Modification::AddKeywords(keywords),
            ],
            [spec],
        ) = (modifications, self.targets)
        else {
            return None;
        };
        if types != Types::ARTIFACT.union(Types::CREATURE)
            || keywords != Keywords::HASTE
            || duration != Duration::EndOfTurn
            || *spec != TargetSpec::up_to_one(spec.kind, spec.filter)
        {
            return None;
        }
        let chosen = self.target(target)?;
        Some(vec![
            format!("choose {chosen}"),
            "until end of turn, it becomes an artifact creature and gains haste".to_owned(),
        ])
    }
}
