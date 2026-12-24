//! Which word the text uses for an object it has named: "it", "that creature", or the name.

use super::Ctx;
use super::joins::joined_by_and;
use crate::effect::{Amount, Effect, Objects};
use crate::index::SpecIx;
use crate::trigger::{Subject, TriggerEvent};
use crate::{Ability, Behavior, Declared, Modification, Trigger, Types};

/// Whether the first thing `effect` does is something this object does or has done to it.
fn acts_on_this_first(effect: &Effect) -> bool {
    if let Effect::Sequence([first, ..]) = effect {
        return acts_on_this_first(first);
    }
    if let Effect::May { effect, .. } = effect {
        return acts_on_this_first(effect);
    }
    matches!(
        effect,
        Effect::DealDamage { .. }
            | Effect::AddCounters {
                objects: Objects::This,
                ..
            }
            | Effect::Modify {
                objects: Objects::This,
                ..
            }
            | Effect::Regenerate(Objects::This)
            | Effect::Untap(Objects::This)
            | Effect::Sacrifice(Objects::This)
            | Effect::SkipNextUntap(Objects::This)
            | Effect::Explore(Objects::This)
            | Effect::Fight(Objects::This, _)
    )
}

impl Ctx {
    /// Whether the trigger's lead names this object and the first instruction acts with or on
    /// it, so that the instruction says "it": "When this creature leaves the battlefield, it
    /// deals 4 damage to target creature", "whenever this creature attacks, it doesn't untap
    /// during its controller's next untap step", "whenever this creature deals combat damage
    /// to a player, you may sacrifice it". An intervening "if" keeps the name.
    pub(super) fn lead_names_the_actor(trigger: &Trigger, ability: &Ability) -> bool {
        let Behavior::Data(effect) = ability.body() else {
            return false;
        };
        if !matches!(trigger.subject, Subject::This) || ability.condition().is_some() {
            return false;
        }
        matches!(
            effect,
            Effect::Sequence([
                Effect::May {
                    effect: Effect::Sacrifice(Objects::This),
                    ..
                },
                ..
            ])
        ) || matches!(
            trigger.event,
            TriggerEvent::Attacks
                | TriggerEvent::AttacksWith(Declared::ALONE)
                | TriggerEvent::Enters
                | TriggerEvent::Leaves
                | TriggerEvent::BecomesTapped
                | TriggerEvent::TurnedFaceUp
                | TriggerEvent::BecomesBlocked { by: None }
        ) && acts_on_this_first(effect)
    }

    /// What the trigger event was about: "that card", "that spell", "that creature"
    /// ([CR 603.2](https://yawgatog.com/resources/magic-rules/#R6032)).
    pub(super) fn triggered_on(&self) -> String {
        let said = self.triggered_noun();
        if said == "that creature" && self.triggered_on_is_it() {
            return "it".to_owned();
        }
        said
    }

    /// Whether the creature a trigger is about is "it" rather than "that creature": nothing
    /// else has been named that "it" could mean. "Whenever a creature you control attacks, it
    /// gets +2/+0", "whenever a creature enters, this enchantment deals 2 damage to it". A
    /// trigger for this object or "another" creature entering keeps "that creature", as do a
    /// clause after "if you do", an exclusion and a copy ("a token that's a copy of that
    /// creature").
    pub(super) fn triggered_on_is_it(&self) -> bool {
        let copies = self.ability.is_some_and(|ability| {
            matches!(ability.body(), Behavior::Data(Effect::CreateCopies { .. }))
        });
        !copies
            && !self.after_if_you_do
            && !self.excluding
            && !self.mentioned.iter().any(|&said| said)
            && self.trigger.is_some_and(|trigger| {
                matches!(trigger.subject, Subject::A(_) | Subject::AttachedTo)
                    && matches!(
                        trigger.event,
                        TriggerEvent::Attacks
                            | TriggerEvent::AttacksWith(_)
                            | TriggerEvent::DealsDamage { .. }
                            | TriggerEvent::Enters
                    )
                    || matches!(trigger.subject, Subject::Another(_))
                        && trigger.event == TriggerEvent::Attacks
            })
    }

    /// Whether this object's possessive is "its": the ability has named it and no target
    /// since, as in "this creature gets +X/+0 until end of turn, where X is its toughness",
    /// or its own death or departure is the trigger: "when this creature dies, you gain life
    /// equal to its power".
    pub(super) fn this_possessive_is_its(&self) -> bool {
        self.this_is_it
            || !self.mentioned.iter().any(|&said| said)
                && (self.this_named.get()
                    || self.trigger.is_some_and(|trigger| {
                        matches!(trigger.subject, Subject::This)
                            && matches!(trigger.event, TriggerEvent::Dies | TriggerEvent::Leaves)
                    }))
    }

    /// Whether the `n`th target is one creature.
    pub(super) fn target_is_one_creature(&self, n: SpecIx) -> bool {
        self.targets.get(n.index()).is_some_and(|spec| {
            !spec.several() && super::enchanted_type(spec.filter) == Some(Types::CREATURE)
        })
    }

    /// Notes the start of a sentence after `previous`. After damage to a target, attaching to
    /// it or destroying something, the next sentence calls a creature target named before "that
    /// creature": "This spell deals 1 damage to target creature. That creature can't block
    /// this turn."
    pub(super) fn new_sentence(&mut self, previous: Option<&Effect>, joined: bool) {
        if joined {
            return;
        }
        let after = matches!(
            previous,
            Some(Effect::DealDamage { .. } | Effect::Attach { .. } | Effect::Destroy { .. })
        );
        self.that_creature.set(if after {
            self.mentioned.clone()
        } else {
            Vec::new()
        });
    }

    /// Whether the back-reference to the `n`th target says "that creature"
    /// ([`Ctx::new_sentence`]). Only the first one in the sentence does.
    pub(super) fn says_that_creature(&self, n: SpecIx) -> bool {
        let mut earlier = self.that_creature.take();
        if earlier.get(n.index()) == Some(&true) && self.target_is_one_creature(n) {
            return true;
        }
        earlier.resize(self.targets.len(), false);
        self.that_creature.set(earlier);
        false
    }

    /// Whether untapping the `n`th target, just after `change` to it, says "that creature":
    /// after a control change, a bonus or a new color.
    pub(super) fn untaps_that_creature(&self, n: SpecIx, change: &Modification) -> bool {
        self.target_is_one_creature(n)
            && matches!(
                change,
                Modification::Control
                    | Modification::ModifyPt(..)
                    | Modification::SetColorWords(..)
            )
    }

    /// Whether an instant or sorcery says its last instruction, after `before`, in a sentence
    /// of its own where a permanent's ability would say "and": "You gain 3 life. Draw a
    /// card."
    fn spell_says_apart(&self, before: &Effect, last: &Effect) -> bool {
        self.trigger.is_none()
            && self.face.is_some_and(crate::Face::is_instant_or_sorcery)
            && matches!(
                (before, last),
                (
                    Effect::GainLife {
                        amount: Amount::Fixed(_),
                        ..
                    },
                    Effect::Draw {
                        count: Amount::Fixed(1),
                        ..
                    }
                )
            )
    }

    /// Whether "and" joins `effect` to the instruction before it, `before`, with `rest` still
    /// to come.
    pub(super) fn says_and(&self, before: &Effect, effect: &Effect, rest: &[Effect]) -> bool {
        joined_by_and(before, effect, rest.first())
            && !(rest.is_empty() && self.spell_says_apart(before, effect))
    }

    /// [`Ctx::choose_unmentioned_target`], after which "it" would not mean this object.
    pub(super) fn choose_before_first(&mut self, effects: &[Effect]) -> Option<String> {
        let chosen = self.choose_unmentioned_target(effects);
        if chosen.is_some() {
            self.it_next.set(false);
        }
        chosen
    }
}
