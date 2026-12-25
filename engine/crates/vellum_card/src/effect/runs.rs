//! Asking an effect whether it can run an instruction of some kind, so that what a prompt
//! says can follow what the ability that asks does.

use super::{
    Amount, Branches, CastFace, Condition, Effect, ExileMatch, KeywordEffect, Objects, PickLimit,
    Players,
};
use crate::ability::{Ability, Behavior};

impl Effect {
    /// Whether this instruction, or one it can run (inside a sequence, a condition, a "may" or
    /// a repeat), is one that `is` accepts.
    pub fn runs(&self, is: &dyn Fn(&Effect) -> bool) -> bool {
        if is(self) {
            return true;
        }
        match self.branches() {
            Branches::Sequence(effects) | Branches::OneOf(effects) => {
                effects.iter().any(|effect| effect.runs(is))
            }
            Branches::If {
                then, otherwise, ..
            } => then.runs(is) || otherwise.is_some_and(|effect| effect.runs(is)),
            Branches::May(effect)
            | Branches::Unless(effect, _)
            | Branches::ForEachPlayer(effect)
            | Branches::ForEachObject(effect)
            | Branches::Within(effect) => effect.runs(is),
            Branches::Repeat { body, action, .. } => {
                body.runs(is) || action.is_some_and(|effect| effect.runs(is))
            }
            Branches::Table(rows) => rows
                .iter()
                .any(|row| row.effect.iter().any(|effect| effect.runs(is))),
            Branches::Single => false,
        }
    }

    /// N, where this instruction is the exiling and the offer of "discover N"
    /// ([`crate::discover`]): exile until a card of mana value N or less, which its player may
    /// cast and otherwise puts into their hand.
    pub fn discovers(&self) -> Option<&'static Amount> {
        let Effect::ExileUntil {
            player: Players::You,
            matching:
                ExileMatch::Card {
                    below: Some(Amount::Plus(1, n)),
                    ..
                },
            when_found:
                Effect::ForEachObject {
                    effect:
                        Effect::Sequence(
                            [
                                Effect::MayCast {
                                    free_below: Some(_),
                                    ..
                                },
                                Effect::If {
                                    then: Effect::ReturnToHand(Objects::Each),
                                    ..
                                },
                            ],
                        ),
                    ..
                },
        } = *self
        else {
            return None;
        };
        Some(n)
    }

    /// The condition of the first permission to cast in this effect that has one
    /// ([`crate::CastTerms::only_if`]).
    pub(crate) fn permit_condition(&self) -> Option<&'static Condition> {
        if let Effect::PermitCast { terms, .. } = self {
            return terms.only_if;
        }
        match self.branches() {
            Branches::Sequence(effects) | Branches::OneOf(effects) => {
                effects.iter().find_map(Effect::permit_condition)
            }
            Branches::If {
                then, otherwise, ..
            } => (then.permit_condition()).or_else(|| otherwise.and_then(Effect::permit_condition)),
            Branches::May(effect)
            | Branches::Unless(effect, _)
            | Branches::ForEachPlayer(effect)
            | Branches::ForEachObject(effect)
            | Branches::Within(effect) => effect.permit_condition(),
            Branches::Repeat { body, .. } => body.permit_condition(),
            Branches::Table(rows) => (rows.iter())
                .flat_map(|row| row.effect)
                .find_map(Effect::permit_condition),
            Branches::Single => None,
        }
    }
}

impl Ability {
    /// The instructions its controller chooses one of as it resolves ([`Effect::OneOf`]), if
    /// it has such a choice. The definition check allows an ability one.
    pub fn one_of(&self) -> Option<&'static [Effect]> {
        let found = std::cell::Cell::new(None);
        let is_choice = |effect: &Effect| {
            if let Effect::OneOf(effects) = *effect {
                found.set(Some(effects));
            }
            found.get().is_some()
        };
        if let Behavior::Data(effect) = self.body() {
            effect.runs(&is_choice);
        }
        if let Some(modal) = self.modes() {
            let effects = (modal.shared.into_iter()).chain(modal.modes.iter().map(|m| m.effect));
            effects.for_each(|effect| {
                effect.runs(&is_choice);
            });
        }
        found.get()
    }

    /// Whether the ability's effect can tell a permanent to connive
    /// ([`KeywordEffect::Connive`]), as Ledger Shredder's and Raffine's Informant's do.
    pub fn connives(&self) -> bool {
        self.runs_effect(&|effect| matches!(effect, Effect::Keyword(KeywordEffect::Connive { .. })))
    }

    /// Whether its effect puts counters of the kinds that made it trigger
    /// ([`Effect::PutOneOfEachTriggeredCounterKind`]), so that it carries them.
    pub fn puts_triggered_counter_kinds(&self) -> bool {
        self.runs_effect(&|effect| matches!(effect, Effect::PutOneOfEachTriggeredCounterKind(_)))
    }

    /// The objects this ability has a player choose any number of ([`Effect::ChooseCards`] with
    /// [`PickLimit::UpTo`]), as "you may sacrifice any number of other creatures" does.
    pub fn any_number_of(&self) -> Option<Objects> {
        let found = std::cell::Cell::new(None);
        for effect in self.data_effects() {
            effect.any(&|instruction| {
                if let Effect::ChooseCards {
                    among,
                    limit: PickLimit::UpTo,
                    ..
                } = *instruction
                {
                    found.set(Some(among));
                }
                found.get().is_some()
            });
        }
        found.get()
    }

    /// Whether this ability offers its controller a transform in place, as "you may transform this
    /// creature" does, or for a cost, as "you may pay {4}{U}. If you do, transform this creature".
    pub fn may_transform(&self) -> bool {
        self.data_effects().any(|effect| {
            effect.any(&|instruction| {
                matches!(
                    instruction,
                    Effect::May {
                        effect: Effect::Transform(_),
                        ..
                    } | Effect::If {
                        condition: Condition::Did,
                        then: Effect::Transform(_),
                        otherwise: None,
                    }
                )
            })
        })
    }

    /// Whether the ability's effect can let a player play a card ([`CastFace::Played`]), as
    /// Shelldock Isle's and Mosswort Bridge's play of the card they hid.
    pub fn plays_a_card(&self) -> bool {
        self.runs_effect(&|effect| {
            matches!(
                effect,
                Effect::MayCast {
                    face: CastFace::Played,
                    ..
                }
            )
        })
    }

    /// Whether the ability's effect can discover ([`Effect::discovers`]), as Monstrous Vortex's
    /// does.
    pub fn discovers(&self) -> bool {
        self.runs_effect(&|effect| effect.discovers().is_some())
    }

    /// Whether the ability's effect can exile several of the cards a player looks at face down
    /// ([`Taken::FaceDown`](crate::Taken)), as Black Cat, Cunning Thief's does. Hideaway's one
    /// card is not several.
    pub fn exiles_several_face_down(&self) -> bool {
        self.runs_effect(&|effect| {
            matches!(
                effect,
                Effect::Dig {
                    take: crate::Taken::FaceDown(2..),
                    ..
                }
            )
        })
    }

    /// How the ability's effect turns face down the cards chosen from a look, if it does
    /// ([`PutTo::BattlefieldFaceDown`](crate::PutTo)), as Hide in Plain Sight cloaks two.
    pub fn looks_and_turns_face_down(&self) -> Option<crate::FaceDownWay> {
        use crate::FaceDownWay::{Cloak, Manifest};
        [Cloak, Manifest].into_iter().find(|&way| {
            self.runs_effect(&|effect| {
                matches!(effect, Effect::Dig { .. }) && effect.turns_face_down(|w| w == way)
            })
        })
    }

    /// Whether the ability's effect, or one of its modes, tells `objects` to endure
    /// ([`KeywordEffect::Endure`]), so the last controller of a permanent that has left creates
    /// the token.
    pub fn endures(&self, objects: Objects) -> bool {
        let endures = |effect: &Effect| {
            effect.any(&|instruction| {
                matches!(instruction, Effect::Keyword(KeywordEffect::Endure { objects: these, .. })
                    if *these == objects)
            })
        };
        if let Some(modal) = self.modes() {
            return modal.shared.is_some_and(endures)
                || modal.modes.iter().any(|mode| endures(mode.effect));
        }
        matches!(self.body(), Behavior::Data(effect) if endures(effect))
    }

    fn runs_effect(&self, is: &dyn Fn(&Effect) -> bool) -> bool {
        matches!(self.body(), Behavior::Data(effect) if effect.runs(is))
    }
}
