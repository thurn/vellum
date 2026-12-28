//! Returning every card of a kind from your graveyard: "return all land cards from your
//! graveyard to the battlefield tapped".

use super::super::Ctx;
use super::super::filters::Kind;
use super::super::words::{capitalized, list};
use crate::Behavior;
use crate::continuous::Modification;
use crate::effect::build::onto_battlefield_under;
use crate::effect::{Effect, Found, Objects, Players, PutOnto};
use crate::filter::Filter;

impl Ctx {
    /// "Put those cards onto the battlefield under your control": every card that the searches of
    /// another player's library, one for each of some objects, found and left there. None was on
    /// the battlefield before, so none returns.
    pub(in crate::render) fn puts_what_searches_found(
        &mut self,
        onto: &PutOnto,
    ) -> Option<Vec<String>> {
        let searches = |effect: &Effect| {
            matches!(
                effect,
                Effect::ForEachObject {
                    effect: Effect::SearchZones {
                        found: Found::KeepWithoutShuffle,
                        ..
                    },
                    ..
                }
            )
        };
        let found = *onto == onto_battlefield_under(Objects::Those, Players::You)
            && matches!(self.ability?.body(), Behavior::Data(effect) if effect.any(&searches));
        found.then(|| {
            vec![self.clause(Players::You, ("put", "puts"), |_| {
                "those cards onto the battlefield under your control".to_owned()
            })]
        })
    }

    /// "That creature is a black Zombie in addition to its other colors and types."
    pub(super) fn colored_as_entering(&self, changed: &[Modification]) -> Option<String> {
        let [
            Modification::AddColorWords(colors),
            Modification::AddSubtypeWord(word),
        ] = changed
        else {
            return None;
        };
        let colors = colors.read(&self.words);
        let colors: Vec<String> = (crate::Colors::EACH.iter().zip(crate::Colors::NAMES))
            .filter(|&(&color, _)| colors.intersects(color))
            .map(|(_, name)| name.to_lowercase())
            .collect();
        let word = word.read(&self.words).name();
        Some(format!(
            "that creature is a {} {word} in addition to its other colors and types",
            list(&colors, "and")
        ))
    }

    /// When both branches return the same cards, name them once, then describe what
    /// they are as they enter if the condition holds.
    pub(in crate::render) fn return_as_creatures(
        &mut self,
        condition: crate::Condition,
        then: &crate::Effect,
        otherwise: Option<&crate::Effect>,
    ) -> Option<Vec<String>> {
        use crate::effect::build::onto_battlefield;
        use crate::{Amount, Effect, Types};

        let (Effect::PutOntoBattlefield(onto), Effect::ReturnToBattlefield(objects)) =
            (then, otherwise?)
        else {
            return None;
        };
        let [
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(Amount::Fixed(power), Amount::Fixed(toughness)),
        ] = onto.changed
        else {
            return None;
        };
        let plain = PutOnto {
            changed: &[],
            ..**onto
        };
        if plain != onto_battlefield(*objects) || !self.is_plural(*objects) {
            return None;
        }
        let mut clauses = self.return_to_battlefield(*objects, false, None);
        let condition = self.condition(condition);
        clauses.push(format!(
            "if {condition}, those permanents are {power}/{toughness} creatures in addition to \
             their other types"
        ));
        Some(clauses)
    }

    /// "Return each creature card from your graveyard to the battlefield with a finality
    /// counter on it. Those creatures are Vampires in addition to their other types."
    pub(super) fn return_each_from_your_graveyard(
        &mut self,
        onto: &PutOnto,
        tapped: &str,
    ) -> Option<String> {
        let Objects::InZoneOf {
            zone: crate::Zone::Graveyard,
            players: Players::You,
            filter,
        } = onto.objects
        else {
            return None;
        };
        if onto.under.is_some() || onto.attacking.is_some() {
            return None;
        }
        // "Return all land cards from your graveyard to the battlefield tapped".
        if onto.changed.is_empty() {
            if !onto.counters.is_empty() {
                return None;
            }
            let kind = Kind::Card(None);
            let cards = self.noun(filter, kind).plural(kind);
            self.plural = true;
            return Some(format!(
                "return all {cards} from your graveyard to the battlefield{tapped}"
            ));
        }
        let Filter::Types(types) = filter else {
            return None;
        };
        if types != crate::Types::CREATURE
            || !matches!(onto.changed, [Modification::AddSubtypeWord(_)])
        {
            return None;
        }
        let counters = self.with_counters(onto, false);
        let changed = self.changed_as_entering(onto.changed, true)?;
        let changed = changed.replacen("they're ", "those creatures are ", 1);
        self.plural = true;
        Some(format!(
            "return each creature card from your graveyard to the battlefield{tapped}{counters}. \
             {}",
            capitalized(&changed)
        ))
    }

    /// [`Self::put_onto_attached`], after "its controller chooses target creature one of their
    /// opponents controls" where the player a trigger carries chooses the host
    /// ([`crate::TargetSpec::creature_chosen_by_that_player`]).
    pub(in crate::render) fn attached_to_chosen(
        &mut self,
        put: &PutOnto,
        host: &Filter,
    ) -> Vec<String> {
        let text = self.put_onto_attached(put, host);
        if !matches!(self.targets, [spec] if spec.chosen_by_carried) {
            return vec![text];
        }
        let from = "return this card from its owner's graveyard to ";
        vec![
            "its controller chooses target creature one of their opponents controls".to_owned(),
            text.replacen("return this card to ", from, 1).replacen(
                "attached to target creature",
                "attached to that creature",
                1,
            ),
        ]
    }

    /// "Return target Aura or Equipment card from your graveyard to the battlefield attached to
    /// a creature you control" ([`crate::Effect::PutOntoAttached`]).
    pub(in crate::render) fn put_onto_attached(&mut self, put: &PutOnto, host: &Filter) -> String {
        if let Some(text) = self.returned_each_attached(put, host) {
            return text;
        }
        let mut text = self.put_onto(put);
        // "Return this card to the battlefield attached to that creature": a card's own return
        // says nobody's control.
        if matches!(put.objects, Objects::ThisIn(_)) {
            for said in [" under your control", " under its owner's control"] {
                text = text.replacen(said, "", 1);
            }
        }
        // A host that can only be this permanent is named: "attached to this creature".
        let host = match *host {
            Filter::OneOf(&objects @ (Objects::This | Objects::Target(_) | Objects::Carried)) => {
                self.objects(objects)
            }
            _ => self
                .noun(*host, Kind::Permanent)
                .indefinite(Kind::Permanent),
        };
        format!("{text} attached to {host}")
    }
}
