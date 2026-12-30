//! "You draw X cards and you lose X life, where X is the mana value of [one of these objects]": the
//! choice of an object for its mana value ([`crate::ChoiceEffect::ChooseForManaValue`]) and the
//! instructions that read it. Also the counters that the player who put some puts again.

use super::filters::Kind;
use super::{Ctx, commanders};
use crate::Objects;
use crate::effect::{Amount, ChoiceEffect, Effect};

impl Ctx {
    /// The clauses of a choice among objects for their mana value and of what is done with the
    /// value, which the text calls X. The choice itself is not said: "a commander you own" is
    /// whichever one you like.
    pub(super) fn measured_by_choice(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let &[
            Effect::Choice(ChoiceEffect::ChooseForManaValue(among)),
            Effect::WithSavedCount(Amount::ManaValue(Objects::Those), body),
        ] = effects
        else {
            return None;
        };
        let one = self.one_measured(among);
        self.x_is = Some(format!("the mana value of {one}"));
        self.carried_x = true;
        let clauses = self.effect_clauses(body);
        self.carried_x = false;
        Some(clauses)
    }

    /// "A commander you own on the battlefield or in the command zone": one of the objects.
    pub(super) fn one_measured(&mut self, among: Objects) -> String {
        if let Some(commander) = commanders::one_in_play_or_command_zone(among) {
            return commander;
        }
        if let Objects::All {
            zone: crate::Zone::Battlefield,
            filter,
        } = among
        {
            return (self.noun(filter, Kind::Permanent)).indefinite(Kind::Permanent);
        }
        format!("one of {}", self.objects(among))
    }

    /// "They put the same number and kind of counters on this creature".
    pub(super) fn repeat_placed_counters(&mut self, on: Objects) -> String {
        format!(
            "they put the same number and kind of counters on {}",
            self.objects(on)
        )
    }
}
