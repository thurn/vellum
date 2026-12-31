//! Damage, destruction and sacrifice clauses that name what happened "this way" as Oracle text
//! does.

use super::Ctx;
use super::filters::Kind;
use crate::characteristics::{Supertypes, Types};
use crate::effect::{Amount, Condition, Effect, Objects, Players, Recipients, Regeneration};
use crate::filter::Filter;
use crate::ids::Zone;

impl Ctx {
    /// Those of the permanents just destroyed that reached a graveyard, counted for one player:
    /// all of them less the ones that player didn't control.
    pub(super) fn buried_that_were_theirs(
        &self,
        all: Objects,
        rest: Objects,
        players: Players,
    ) -> Option<String> {
        let buried = Objects::Matching(&Objects::Those, Filter::InZone(Zone::Graveyard));
        (all == buried && rest == buried && players == Players::ThatPlayer).then(|| {
            format!(
                "the number of {}s they controlled that were put into a graveyard this way",
                self.destroyed_kind()
            )
        })
    }

    /// "The controller of each of those artifacts gains life equal to its mana value."
    pub(super) fn controllers_gain_mana_value(
        &self,
        objects: Objects,
        effect: &Effect,
    ) -> Option<String> {
        let gains = matches!(
            effect,
            Effect::GainLife {
                player: Players::ControllerOf(Objects::Each),
                amount: Amount::ManaValue(Objects::Each),
            }
        );
        (gains && objects == Objects::Those && self.destroyed_this_way.is_some()).then(|| {
            format!(
                "the controller of each of those {}s gains life equal to its mana value",
                self.destroyed_kind()
            )
        })
    }

    /// "This deals X damage to each creature with flying and 1 additional damage to each blue
    /// creature": the parts are the first group without the second, both, and the second without
    /// the first, so that whoever is in both is dealt the sum at once.
    pub(super) fn additional_damage(
        &mut self,
        source: &str,
        parts: &[(Recipients, Amount)],
    ) -> Option<String> {
        let group = |to: Recipients| match to {
            Recipients::Permanents(Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(all),
            }) => Some(all),
            _ => None,
        };
        let [(first, base), (both, sum), (second, extra)] = *parts else {
            return None;
        };
        let (first, both, second) = (group(first)?, group(both)?, group(second)?);
        let &[kind, with, Filter::Not(&also)] = first else {
            return None;
        };
        let Amount::Plus(more, &summed) = sum else {
            return None;
        };
        let &[second_kind, second_group, Filter::Not(&without)] = second else {
            return None;
        };
        if both != [kind, with, also]
            || [second_kind, second_group, without] != [kind, also, with]
            || summed != base
            || extra != Amount::Fixed(more)
        {
            return None;
        }
        let dealt = self.quantity(base, "damage");
        let first = self.noun(Filter::All(&first[..2]), Kind::Permanent);
        let second = self.noun(Filter::All(&second[..2]), Kind::Permanent);
        Some(format!(
            "{source} deals {dealt} to each {} and {more} additional damage to each {}",
            first.singular(Kind::Permanent),
            second.singular(Kind::Permanent)
        ))
    }

    /// Eye of Singularity's two destructions by name.
    pub(super) fn destroys_namesakes(objects: Objects) -> Option<String> {
        let Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(all),
        } = objects
        else {
            return None;
        };
        match *all {
            [
                Filter::SharesNameWithAnother(&Filter::Any),
                Filter::Not(&Filter::All(&[Filter::Supertypes(basic), Filter::Types(Types::LAND)])),
            ] if basic == Supertypes::BASIC => Some(
                "destroy each permanent with the same name as another permanent, except for basic \
                 lands"
                    .to_owned(),
            ),
            [
                Filter::SameNameAs(&Objects::TriggeredOn),
                Filter::Not(&Filter::OneOf(&Objects::TriggeredOn)),
            ] => Some("destroy all other permanents with that name".to_owned()),
            _ => None,
        }
    }

    /// "Destroy target creature if it's white. A creature destroyed this way can't be
    /// regenerated."
    pub(super) fn destroy_if_colored(
        &mut self,
        condition: Condition,
        then: &Effect,
        otherwise: Option<&Effect>,
    ) -> Option<Vec<String>> {
        let Condition::Is(target @ Objects::Target(_), filter @ Filter::ColorWords(_)) = condition
        else {
            return None;
        };
        let &Effect::Destroy {
            objects,
            regeneration: Regeneration::Forbidden,
        } = then
        else {
            return None;
        };
        if objects != target || otherwise.is_some() {
            return None;
        }
        let said = self.is_condition(target, filter);
        let (_, color) = said.rsplit_once(" is ")?;
        let destroy = self.acts(("destroy", "destroys"), target, "");
        Some(vec![
            format!("{destroy} if it's {color}"),
            "a creature destroyed this way can't be regenerated".to_owned(),
        ])
    }

    /// "If the player does, they create a token", after "that creature's controller sacrifices
    /// it".
    pub(super) fn sacrificer_creates(
        &mut self,
        condition: Condition,
        then: &Effect,
        otherwise: Option<&Effect>,
        previous: Option<&Effect>,
    ) -> Option<Vec<String>> {
        if condition != Condition::Did
            || otherwise.is_some()
            || !matches!(previous, Some(Effect::Sacrifice(Objects::Carried)))
            || !matches!(
                then,
                Effect::CreateTokens {
                    player: Players::SacrificedThisWay,
                    ..
                }
            )
        {
            return None;
        }
        let clauses = self.effect(then);
        let [clause] = &clauses[..] else {
            return None;
        };
        let (_, token) = clause.split_once(" creates ")?;
        Some(vec![format!("if the player does, they create {token}")])
    }
}
