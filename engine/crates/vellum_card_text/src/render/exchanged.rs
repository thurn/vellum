//! "Exchange its power and the power of target creature it's blocking until end of combat":
//! both powers are read before either is set, and nothing is done once this has left.

use crate::{Amount, Condition, Effect, Modification, Objects};

use super::Ctx;

impl Ctx {
    /// The sentence of an exchange of this creature's power with another's, or `None` where
    /// `condition` and `then` say something else.
    pub(super) fn exchanged_power(
        &mut self,
        condition: Condition,
        then: &Effect,
    ) -> Option<String> {
        let (
            Condition::OnBattlefield(Objects::This),
            Effect::WithSavedCount(
                Amount::Power(Objects::This),
                Effect::Sequence(
                    [
                        Effect::Modify {
                            objects: Objects::This,
                            modifications: [Modification::SetBasePower(Amount::Power(read))],
                            duration,
                        },
                        Effect::Modify {
                            objects: other,
                            modifications: [Modification::SetBasePower(Amount::Carried)],
                            duration: lasting,
                        },
                    ],
                ),
            ),
        ) = (condition, then)
        else {
            return None;
        };
        if read != other || duration != lasting {
            return None;
        }
        // "Target creature it's blocking".
        let other = self
            .objects(*other)
            .replacen("blocked by it", "it's blocking", 1);
        let lasting = super::words::duration_suffix(*duration, &self.this);
        Some(format!(
            "exchange its power and the power of {other}{lasting}"
        ))
    }
}
