//! Two instructions that Oracle text says as one, naming what the first did: "for each permanent
//! exiled this way", "the power of the creature exiled this way", "the color of your choice".

use super::super::Ctx;
use crate::effect::{Amount, Effect, Objects, PickLimit, Players};
use crate::filter::Filter;
use crate::{ChosenKind, TargetKind, Types, Zone};

impl Ctx {
    /// "Exile any number of other nonland permanents you control until ~ leaves the battlefield.
    /// Create a 1/1 white Soldier creature token for each permanent exiled this way." It says no
    /// "may", and the tokens are counted by what was exiled, not by what was chosen.
    pub(super) fn any_number_exiled_then_token_each(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let [
            Effect::Sequence(moved),
            Effect::CreateTokens {
                player: Players::You,
                token,
                count: Amount::ThatMany,
                arrival,
            },
        ] = effects
        else {
            return None;
        };
        let [
            Effect::ChooseCards {
                player: Players::You,
                among,
                count: Amount::Fixed(u8::MAX),
                limit: PickLimit::UpTo,
                ..
            },
            Effect::ExileUntilThisLeaves(Objects::Those),
        ] = moved
        else {
            return None;
        };
        if !matches!(
            *among,
            Objects::Other(&Objects::All {
                zone: Zone::Battlefield,
                ..
            })
        ) {
            return None;
        }
        let exiled = self.several(*among, false);
        let exile = format!(
            "exile any number of {exiled} until {} leaves the battlefield",
            self.this
        );
        let mut clauses = vec![exile];
        let one = Effect::CreateTokens {
            player: Players::You,
            token,
            count: Amount::Fixed(1),
            arrival: *arrival,
        };
        let mut created = self.effect(&one);
        if let Some(last) = created.last_mut() {
            last.push_str(" for each permanent exiled this way");
        }
        clauses.append(&mut created);
        Some(clauses)
    }

    /// "Exile target creature. Put X +1/+1 counters on a commander creature you control, where X
    /// is the power of the creature exiled this way." The creature the counters go on is chosen as
    /// the spell resolves.
    pub(super) fn exiled_then_counters_by_its_power(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let [
            exile @ Effect::Exile(Objects::Target(exiled)),
            Effect::Sequence(put),
        ] = effects
        else {
            return None;
        };
        let [
            Effect::Choose {
                player: Players::You,
                among,
                optional: false,
                ..
            },
            Effect::AddCounters {
                objects: Objects::Those,
                kind,
                count: Amount::Power(Objects::Target(measured)),
            },
        ] = put
        else {
            return None;
        };
        let creature = (self.targets.get(exiled.index())).is_some_and(|spec| {
            spec.kind == TargetKind::Permanent && spec.filter == Filter::Types(Types::CREATURE)
        });
        if exiled != measured || !creature {
            return None;
        }
        let mut clauses = self.effect(exile);
        let chosen = self.one_of(*among);
        let kind = kind.name();
        clauses.push(format!(
            "put X {kind} counters on {chosen}, where X is the power of the creature exiled this \
             way"
        ));
        Some(clauses)
    }

    /// "Return all permanents of the color of your choice to their owners' hands": the color is
    /// chosen as the spell resolves, for this one instruction.
    pub(super) fn returned_of_your_color(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            choose @ Effect::ChooseValue {
                player: Players::You,
                kind: ChosenKind::Color,
                among: None,
            },
            returned @ Effect::ReturnToHand(Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::Chosen(ChosenKind::Color),
            }),
        ] = effects
        else {
            return None;
        };
        // Writing the choice first is what names the color in the instruction after it.
        let mut clauses = self.effect(choose);
        let said = self.effect(returned);
        if let [one] = said.as_slice()
            && one.contains("of the chosen color")
        {
            return Some(vec![one.replacen(
                "of the chosen color",
                "of the color of your choice",
                1,
            )]);
        }
        clauses.extend(said);
        Some(clauses)
    }

    /// "Put a +1/+1 counter on each tapped creature you control, then untap them": one set of
    /// permanents, counted and then untapped, so the second instruction says "them".
    pub(super) fn counters_then_untap_them(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            add @ Effect::AddCounters {
                objects:
                    countered @ Objects::All {
                        filter: Filter::All(filters),
                        ..
                    },
                ..
            },
            Effect::Untap(untapped),
        ] = effects
        else {
            return None;
        };
        // Only a set of tapped permanents: "Untap those creatures" is another card's wording.
        if countered != untapped || !filters.contains(&Filter::Tapped) {
            return None;
        }
        let said = self.effect(add);
        let [one] = said.as_slice() else {
            return None;
        };
        Some(vec![format!("{one}, then untap them")])
    }
}
