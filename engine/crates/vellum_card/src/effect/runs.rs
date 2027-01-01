//! Asking an effect whether it can run an instruction of some kind, so that what a prompt
//! says can follow what the ability that asks does.

use super::{
    Branches, CastFace, CastTerms, ChoiceEffect, Condition, Effect, KeywordEffect, Objects,
    PickLimit,
};
use crate::CounterEffect;
use crate::ability::{Ability, Behavior};
use crate::continuous::{Duration, Modification};
use crate::filter::Filter;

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
            Branches::FirstWilling(accept, decline) => accept.runs(is) || decline.runs(is),
            Branches::May(effect)
            | Branches::Unless(effect, _)
            | Branches::ForEachPlayer(effect)
            | Branches::ForEachObject(effect)
            | Branches::Within(effect) => effect.runs(is),
            Branches::Repeat { body, action, .. } => {
                body.runs(is) || action.is_some_and(|effect| effect.runs(is))
            }
            Branches::Table(zero_or_less, rows) => {
                zero_or_less.iter().any(|effect| effect.runs(is))
                    || rows
                        .iter()
                        .any(|row| row.effect.iter().any(|effect| effect.runs(is)))
            }
            Branches::Flips(outcomes) => outcomes.iter().any(|effect| effect.runs(is)),
            Branches::Single => false,
        }
    }

    /// The condition of the first permission to cast in this effect that has one
    /// ([`crate::CastTerms::only_if`]).
    pub(crate) fn permit_condition(&self) -> Option<&'static Condition> {
        self.permission(&|effect| Some(effect.permitted_terms()?.1.only_if))
            .flatten()
    }

    /// What takes off the increase in cost of the first permission in this effect that has one
    /// ([`crate::CastTerms::costs_more_unless`]).
    pub(crate) fn permit_costs_more_unless(&self) -> Option<&'static crate::RuleChange> {
        self.permission(&|effect| Some(effect.permitted_terms()?.1.lowered_by()))
            .flatten()
    }

    /// The affinity that the first permission in this effect that gives one gives the spell cast
    /// under it ([`crate::CastTerms::with_affinity`]).
    pub(crate) fn permit_affinity(&self) -> Option<&'static crate::RuleChange> {
        self.permission(&|effect| Some(effect.permitted_terms()?.1.given_affinity()))
            .flatten()
    }

    /// The spells that the first permission in this effect that names some lets its player cast
    /// without paying their mana costs ([`Effect::PermitCastFreeFor`]).
    pub(crate) fn permit_free_for(&self) -> Option<&'static Filter> {
        self.permission(&|effect| {
            if let Effect::PermitCastFreeFor { free_for, .. } = effect {
                Some(*free_for)
            } else {
                None
            }
        })
    }

    /// How long a permission to cast that this instruction gives lasts, and its terms:
    /// [`Effect::PermitCast`]'s or [`Effect::PermitCastFreeFor`]'s.
    pub const fn permitted_terms(&self) -> Option<(Duration, &CastTerms)> {
        if let Effect::PermitCast {
            duration, terms, ..
        } = self
        {
            Some((*duration, terms))
        } else if let Effect::PermitCastFreeFor {
            duration, terms, ..
        } = self
        {
            Some((*duration, *terms))
        } else {
            None
        }
    }

    /// What `read` says of the first permission to cast in this effect that it says something of.
    fn permission<T>(&self, read: &dyn Fn(&Effect) -> Option<T>) -> Option<T> {
        match self.branches() {
            Branches::Sequence(effects) | Branches::OneOf(effects) => {
                effects.iter().find_map(|effect| effect.permission(read))
            }
            Branches::If {
                then, otherwise, ..
            } => (then.permission(read))
                .or_else(|| otherwise.and_then(|effect| effect.permission(read))),
            Branches::FirstWilling(accept, decline) => {
                accept.permission(read).or_else(|| decline.permission(read))
            }
            Branches::May(effect)
            | Branches::Unless(effect, _)
            | Branches::ForEachPlayer(effect)
            | Branches::ForEachObject(effect)
            | Branches::Within(effect) => effect.permission(read),
            Branches::Repeat { body, .. } => body.permission(read),
            Branches::Table(zero_or_less, rows) => zero_or_less
                .iter()
                .chain((rows.iter()).flat_map(|row| row.effect))
                .find_map(|effect| effect.permission(read)),
            Branches::Flips(outcomes) => {
                (outcomes.iter()).find_map(|effect| effect.permission(read))
            }
            Branches::Single => read(self),
        }
    }
}

impl Ability {
    /// Does the resolving choice use the wording of a villainous choice (CR 701.55a)?
    pub fn has_villainous_choice(&self) -> bool {
        self.data_effects().any(|effect| {
            effect.runs(&|step| {
                matches!(
                    step,
                    Effect::Choice(ChoiceEffect::OneOfBy {
                        villainous: true,
                        ..
                    })
                )
            })
        })
    }

    /// The instructions a player chooses one of as it resolves ([`Effect::OneOf`],
    /// [`ChoiceEffect::OneOfBy`](super::ChoiceEffect::OneOfBy)), if it has such a choice. The definition check allows an ability one.
    pub fn one_of(&self) -> Option<&'static [Effect]> {
        let found = std::cell::Cell::new(None);
        let is_choice = |effect: &Effect| {
            if let Effect::OneOf(effects)
            | Effect::Choice(super::ChoiceEffect::OneOfBy { effects, .. }) = *effect
            {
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

    /// The options of the [`ChoiceEffect::ModifyOneOf`](super::ChoiceEffect::ModifyOneOf) its
    /// controller chooses one of as it resolves, if it has such a choice.
    pub fn modify_one_of(&self) -> Option<&'static [&'static [Modification]]> {
        let found = std::cell::Cell::new(None);
        let is_choice = |effect: &Effect| {
            if let Effect::Choice(ChoiceEffect::ModifyOneOf { options, .. }) = *effect {
                found.set(Some(options));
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

    /// The options of the vote it holds as it resolves
    /// ([`ChoiceEffect::Vote`](super::ChoiceEffect::Vote),
    /// [`ChoiceEffect::SecretVote`](super::ChoiceEffect::SecretVote)), if it holds one. The definition check
    /// allows an ability one.
    pub fn vote_options(&self) -> Option<&'static [&'static str]> {
        let found = std::cell::Cell::new(None);
        for effect in self.data_effects() {
            effect.any(&|instruction| {
                if let Effect::Choice(
                    ChoiceEffect::Vote { options, .. } | ChoiceEffect::SecretVote { options, .. },
                ) = *instruction
                {
                    found.set(Some(options));
                }
                found.get().is_some()
            });
        }
        found.get()
    }

    /// The two words that each opponent secretly chooses one of as it resolves
    /// ([`ChoiceEffect::SecretBinary`](super::ChoiceEffect::SecretBinary)), if it asks that. The
    /// definition check allows an ability one.
    pub fn secret_options(&self) -> Option<[&'static str; 2]> {
        let found = std::cell::Cell::new(None);
        for effect in self.data_effects() {
            effect.any(&|instruction| {
                if let Effect::Choice(ChoiceEffect::SecretBinary { options, .. }) = *instruction {
                    found.set(Some(options));
                }
                found.get().is_some()
            });
        }
        found.get()
    }

    /// Whether it has players secretly choose one of a few numbers as it resolves
    /// ([`ChoiceEffect::SecretNumbers`](super::ChoiceEffect::SecretNumbers)).
    pub fn chooses_secret_numbers(&self) -> bool {
        self.data_effects().any(|effect| {
            effect.any(&|instruction| {
                matches!(
                    instruction,
                    Effect::Choice(ChoiceEffect::SecretNumbers { .. })
                )
            })
        })
    }

    /// The assignment of two retained rolls that the controller makes as the ability resolves.
    /// The definition check allows an ability one assignment.
    pub fn dice_assignment(&self) -> Option<Effect> {
        let assignment = std::cell::Cell::new(None);
        for effect in self.data_effects() {
            if effect.any(&|instruction| {
                if matches!(instruction, Effect::Choice(ChoiceEffect::AssignPair { .. })) {
                    assignment.set(Some(*instruction));
                }
                assignment.get().is_some()
            }) {
                break;
            }
        }
        assignment.get()
    }

    /// The options that players are given one answer each among as it resolves
    /// ([`ChoiceEffect::CollectOptions`](super::ChoiceEffect::CollectOptions)), after the players and
    /// who answers for them, if it asks that. The definition check allows an ability one.
    pub fn collected_options(
        &self,
    ) -> Option<(super::Players, super::Players, &'static [&'static str])> {
        let found = std::cell::Cell::new(None);
        for effect in self.data_effects() {
            effect.any(&|instruction| {
                if let Effect::Choice(ChoiceEffect::CollectOptions {
                    players,
                    chooser,
                    options,
                    ..
                }) = *instruction
                {
                    found.set(Some((players, chooser, options)));
                }
                found.get().is_some()
            });
        }
        found.get()
    }

    /// Whether the players vote in secret as it resolves ([`ChoiceEffect::asks_in_secret`]), for
    /// words, creatures or players. A secret choice that is no vote doesn't count.
    pub fn votes_in_secret(&self) -> bool {
        self.data_effects().any(|effect| {
            effect.any(&|instruction| {
                matches!(
                    instruction,
                    Effect::Choice(
                        ChoiceEffect::SecretVote { .. }
                            | ChoiceEffect::SecretCreatureVote
                            | ChoiceEffect::SecretPlayerVote { .. }
                            | ChoiceEffect::SecretVoteForPlayers { .. }
                            | ChoiceEffect::SecretVoteForCreatures { .. }
                    )
                )
            })
        })
    }

    /// Whether it has the players vote for objects as it resolves
    /// ([`ChoiceEffect::VoteForOne`](super::ChoiceEffect::VoteForOne),
    /// [`ChoiceEffect::VoteForCards`](super::ChoiceEffect::VoteForCards)).
    pub fn votes_for_objects(&self) -> bool {
        self.data_effects().any(|effect| {
            effect.any(&|instruction| {
                matches!(
                    instruction,
                    Effect::Choice(
                        ChoiceEffect::VoteForOne { .. } | ChoiceEffect::VoteForCards { .. }
                    )
                )
            })
        })
    }

    /// The cards its controller chooses to return face up or face down as it resolves
    /// ([`ChoiceEffect::ReturnEitherFace`](super::ChoiceEffect::ReturnEitherFace)), if it has such
    /// a choice.
    pub fn returned_either_face(&self) -> Option<Objects> {
        let found = std::cell::Cell::new(None);
        for effect in self.data_effects() {
            effect.any(&|instruction| {
                if let Effect::Choice(ChoiceEffect::ReturnEitherFace(objects)) = *instruction {
                    found.set(Some(objects));
                }
                found.get().is_some()
            });
        }
        found.get()
    }

    /// Whether the ability's effect can tell a permanent to connive
    /// ([`KeywordEffect::Connive`]), as Ledger Shredder's and Raffine's Informant's do.
    pub fn connives(&self) -> bool {
        self.runs_effect(&|effect| matches!(effect, Effect::Keyword(KeywordEffect::Connive { .. })))
    }

    /// Whether the ability's effect can tell a player to recruit ([`KeywordEffect::Recruit`]),
    /// as Patient Instructor's does.
    pub fn recruits(&self) -> bool {
        self.runs_effect(&|effect| matches!(effect, Effect::Keyword(KeywordEffect::Recruit { .. })))
    }

    /// Whether its effect puts counters of the kinds that made it trigger
    /// ([`CounterEffect::PutOneOfEachTriggeredCounterKind`]), so that it carries them.
    pub fn puts_triggered_counter_kinds(&self) -> bool {
        self.runs_effect(&|effect| {
            matches!(
                effect,
                Effect::Counters(CounterEffect::PutOneOfEachTriggeredCounterKind(_))
            )
        })
    }

    /// Whether the ability names the players damaged in the event that made it trigger
    /// ([`crate::Players::DamagedOpponents`]), so that it carries them.
    pub fn names_damaged_opponents(&self) -> bool {
        let mut named = false;
        self.walk(&mut |node| {
            named |= matches!(node, crate::Node::Players(crate::Players::DamagedOpponents));
        });
        named
    }

    /// Whether the ability's effect puts the same number and kind of counters its event put
    /// ([`CounterEffect::PutTriggeredCounters`], [`super::CounterChoice::RepeatPlacedCounters`]), so that
    /// it carries each kind and its count.
    pub fn puts_triggered_counters(&self) -> bool {
        self.runs_effect(&|effect| {
            matches!(
                effect,
                Effect::Counters(CounterEffect::PutTriggeredCounters(_))
                    | Effect::Choice(super::ChoiceEffect::Counters(
                        super::CounterChoice::RepeatPlacedCounters(_)
                    ))
            )
        })
    }

    /// Whether this ability updates the last noted life total or noted life loss of its source.
    pub fn notes_life(&self) -> bool {
        self.runs_effect(&|effect| {
            matches!(
                effect,
                Effect::NoteLifeTotal(_) | Effect::NoteLifeLost | Effect::GainLinkedLife
            )
        })
    }

    /// Whether this ability has its permanent note the mana value of each card put into exile, for
    /// the power it gives it ([`super::Amount::GreatestExiledThisTurn`]).
    pub fn notes_exiled(&self) -> bool {
        let mut notes = false;
        if self.layer().is_some() {
            self.walk(&mut |node| {
                notes |= matches!(
                    node,
                    crate::Node::Amount(super::Amount::GreatestExiledThisTurn(_))
                );
            });
        }
        notes
    }

    /// Whether its effect reads the card name noted for its source
    /// ([`super::FaceDownEffect::MayCastCopyWithNotedName`]), so that it must know the name even once
    /// that source has left.
    pub fn reads_noted_card(&self) -> bool {
        self.runs_effect(&|effect| {
            matches!(
                effect,
                Effect::Keyword(super::KeywordEffect::FaceDown(
                    super::FaceDownEffect::MayCastCopyWithNotedName
                ))
            )
        })
    }

    /// Whether this ability exiles objects that stay linked to the permanent it is an ability of:
    /// "exile it until this leaves the battlefield" or "exile a card" that another ability finds
    /// as one exiled with this permanent.
    pub fn exiles_linked(&self) -> bool {
        self.runs_effect(&|effect| {
            matches!(
                effect,
                Effect::ExileUntilThisLeaves(_) | Effect::ExileLinked(_)
            )
        })
    }

    /// Whether this ability records or reads a linked player on its source.
    pub fn links_player(&self) -> bool {
        self.runs_effect(&|effect| {
            matches!(effect, Effect::LinkPlayer(_) | Effect::ForLinkedPlayer(_))
        })
    }

    /// Whether this ability records a linked player on its source (`Effect::LinkPlayer`).
    pub fn records_linked_player(&self) -> bool {
        self.runs_effect(&|effect| matches!(effect, Effect::LinkPlayer(_)))
    }

    /// Whether its effect notes a creature type for its source
    /// ([`super::ChoiceEffect::NoteUnnotedCreatureType`]), so that it must know which were noted
    /// even once that source has left.
    pub fn notes_creature_type(&self) -> bool {
        self.runs_effect(&|effect| {
            matches!(
                effect,
                Effect::Choice(super::ChoiceEffect::NoteUnnotedCreatureType)
            )
        })
    }

    /// Whether its effect stores the results of dice on its source
    /// ([`super::ChoiceEffect::StoreRollResults`]), so that each token has results of its own.
    pub fn stores_rolls(&self) -> bool {
        self.runs_effect(&|effect| {
            matches!(
                effect,
                Effect::Choice(super::ChoiceEffect::StoreRollResults { .. })
            )
        })
    }

    /// Whether its effect notes a creature type of another object for its source
    /// ([`super::ChoiceEffect::NoteUnnotedTypeOf`]). It notes nothing once that source has left, so
    /// it carries no earlier notes, unlike [`Self::notes_creature_type`].
    pub fn notes_type_of_another(&self) -> bool {
        self.runs_effect(&|effect| {
            matches!(
                effect,
                Effect::Choice(super::ChoiceEffect::NoteUnnotedTypeOf(_))
            )
        })
    }

    /// Whether its effect goads the creatures with a name chosen for its source
    /// ([`crate::DesignationEffect::GoadNamedHere`]), so that the names must be known even once the source
    /// has left.
    pub fn goads_named_here(&self) -> bool {
        self.runs_effect(&|effect| {
            matches!(
                effect,
                Effect::Keyword(crate::KeywordEffect::Designation(
                    crate::DesignationEffect::GoadNamedHere
                ))
            )
        })
    }

    /// Whether its effect has its controller choose, as it resolves, the name of a card to copy or a
    /// number among those not chosen before ([`super::ChoiceEffect::ChooseUnchosenCardCopy`],
    /// [`super::ChoiceEffect::GuessUnused`]), so that it must know which were chosen even once its
    /// source has left.
    pub fn chooses_unchosen(&self) -> bool {
        self.runs_effect(&|effect| {
            matches!(
                effect,
                Effect::Choice(
                    super::ChoiceEffect::ChooseUnchosenCardCopy(_)
                        | super::ChoiceEffect::GuessUnused { .. }
                )
            )
        })
    }

    /// The objects this ability has a player choose any number of ([`Effect::ChooseCards`] with
    /// [`PickLimit::UpTo`]), as "you may sacrifice any number of other creatures" does, or remove
    /// counters from ([`super::CounterChoice::RemoveAnyCountersAmong`]).
    pub fn any_number_of(&self) -> Option<Objects> {
        let found = std::cell::Cell::new(None);
        for effect in self.data_effects() {
            effect.any(&|instruction| {
                if let Effect::ChooseCards {
                    among,
                    limit: PickLimit::UpTo,
                    ..
                }
                | Effect::Choice(super::ChoiceEffect::Counters(
                    super::CounterChoice::RemoveAnyCountersAmong { among, .. }
                    | super::CounterChoice::RemoveUpToAmong { among, .. }
                    | super::CounterChoice::RemoveAnyKindsAmong { among },
                )) = *instruction
                {
                    found.set(Some(among));
                }
                found.get().is_some()
            });
        }
        found.get()
    }

    /// Whether the ability's effect attaches a permanent to another, as equip does.
    pub fn attaches(&self) -> bool {
        self.data_effects().any(|effect| {
            effect.any(&|instruction| {
                matches!(
                    instruction,
                    Effect::Attach { .. }
                        | Effect::EquipPlaneswalker(_)
                        | Effect::ReattachAura { .. }
                )
            })
        })
    }

    /// Whether this ability offers its controller a transform in place, as "you may transform this
    /// creature" does, or for a cost, as "you may pay {4}{U}. If you do, transform this creature".
    pub fn may_transform(&self) -> bool {
        self.data_effects().any(|effect| {
            effect.any(&|instruction| {
                if let Effect::May { effect, .. }
                | Effect::If {
                    condition: Condition::Did,
                    then: effect,
                    otherwise: None,
                } = instruction
                {
                    effect.turns_over().is_some()
                } else {
                    false
                }
            })
        })
    }

    /// Whether the ability's effect can let a player play one card ([`CastFace::Played`]), as
    /// Shelldock Isle's and Mosswort Bridge's play of the card they hid. Playing any number of
    /// the cards an ability exiled is not this.
    pub fn plays_a_card(&self) -> bool {
        self.runs_effect(&|effect| {
            matches!(
                effect,
                Effect::MayCast {
                    face: CastFace::Played,
                    any_number: false,
                    ..
                }
            )
        })
    }

    /// Whether the ability's effect can discover ([`Effect::Discover`]), as Monstrous Vortex's
    /// does.
    pub fn discovers(&self) -> bool {
        self.runs_effect(&|effect| matches!(effect, Effect::Discover { .. }))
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
        let found = std::cell::Cell::new(None);
        self.runs_effect(&|effect| {
            matches!(effect, Effect::Dig { .. })
                && effect.turns_face_down(|way| {
                    found.set(Some(way));
                    true
                })
        });
        found.get()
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

    /// Whether the ability's effect, or one of its modes, has `objects` explore
    /// ([`Effect::Explore`]) or connive ([`KeywordEffect::Connive`]), so who last controlled a
    /// permanent that has left does it.
    pub fn explores_or_connives(&self, objects: Objects) -> bool {
        let acts = |effect: &Effect| {
            effect.any(&|instruction| {
                matches!(instruction, Effect::Explore(these)
                    | Effect::Keyword(KeywordEffect::Connive { objects: these, .. })
                    if *these == objects)
            })
        };
        if let Some(modal) = self.modes() {
            return modal.shared.is_some_and(acts)
                || modal.modes.iter().any(|mode| acts(mode.effect));
        }
        matches!(self.body(), Behavior::Data(effect) if acts(effect))
    }

    /// Whether the ability has its own source or what it triggered on explore or connive
    /// ([`Ability::explores_or_connives`]), either of which may have left by then.
    pub fn explores_or_connives_after_leaving(&self) -> bool {
        self.explores_or_connives(Objects::This) || self.explores_or_connives(Objects::TriggeredOn)
    }

    fn runs_effect(&self, is: &dyn Fn(&Effect) -> bool) -> bool {
        matches!(self.body(), Behavior::Data(effect) if effect.runs(is))
    }
}
