//! Which word the text uses for an object it has named: "it", "that creature", or the name.

use super::Ctx;
use super::joins::joined_by_and;
use crate::DealtTo;
use crate::effect::{Amount, Comparison, Condition, Effect, Objects, Players};
use crate::index::SpecIx;
use crate::target::TargetKind;
use crate::trigger::{Subject, TriggerEvent};
use crate::{Ability, Behavior, Declared, Filter, Modification, Trigger, Types};
use vellum_card::CounterEffect;

/// Whether the first thing `effect` does is something this object does or has done to it.
fn acts_on_this_first(effect: &Effect) -> bool {
    if let Effect::Sequence([first, ..]) = effect {
        return acts_on_this_first(first);
    }
    if let Effect::May { effect, .. }
    | Effect::Unless { effect, .. }
    | Effect::UnlessAny { effect, .. } = effect
    {
        return acts_on_this_first(effect);
    }
    matches!(
        effect,
        Effect::DealDamage { .. }
            | Effect::AddCounters {
                objects: Objects::This,
                ..
            }
            | Effect::Counters(CounterEffect::AddCounterKinds {
                objects: Objects::This,
                ..
            })
            | Effect::Modify {
                objects: Objects::This,
                ..
            }
            | Effect::Regenerate(Objects::This)
            | Effect::RemoveAllDamage(Objects::This)
            | Effect::Untap(Objects::This)
            | Effect::Sacrifice(Objects::This)
            | Effect::SkipNextUntap(Objects::This)
            | Effect::Explore(Objects::This)
            | Effect::Tap(Objects::This)
            | Effect::Keyword(crate::effect::KeywordEffect::Connive {
                objects: Objects::This,
                ..
            })
            | Effect::Fight(Objects::This, _)
    )
}

/// What a blocking trigger that compares the two creatures' powers calls the opposing one.
fn opposing_role(event: TriggerEvent) -> Option<&'static str> {
    match event {
        TriggerEvent::BecomesBlocked { by: Some(by) } if by.reads_triggering_power() => {
            Some("the blocking creature")
        }
        TriggerEvent::Blocks { what: Some(what) } if what.reads_triggering_power() => {
            Some("the attacking creature")
        }
        _ => None,
    }
}

/// The most effects written one inside another. A printed card stays far below this.
pub(super) const DEEPEST: u8 = 32;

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
        // "If this creature dealt damage to an opponent this turn, put a +1/+1 counter on it":
        // the condition has named the creature.
        if matches!(
            ability.condition(),
            Some(Condition::Compare(
                Amount::DamageDealtByThisToPlayerThisTurn(Players::EachOpponent),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
        ) {
            return true;
        }
        // A condition about how the object was cast has said "it" already: "if it was
        // kicked, it gains haste".
        let said_it = matches!(ability.condition(), None | Some(Condition::Paid(_)))
            || matches!(ability.condition(), Some(Condition::SpentMana(_)))
                && !matches!(effect, Effect::DealDamage { .. });
        if !matches!(trigger.subject, Subject::This) || !said_it {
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
                | TriggerEvent::AttacksBattle
                | TriggerEvent::AttacksWith(Declared::ALONE | Declared::ALONE_AT_A_PLAYER)
                | TriggerEvent::Enters
                | TriggerEvent::Leaves
                | TriggerEvent::BecomesTapped
                | TriggerEvent::TurnedFaceUp
                | TriggerEvent::BecomesBlocked { by: None }
                | TriggerEvent::BecomesBlockedByAtLeast(_)
                | TriggerEvent::BlocksOrBecomesBlocked { by: None, .. }
                | TriggerEvent::BecomesUntapped
                | TriggerEvent::Cycles
                | TriggerEvent::BecomesPlotted
        ) && acts_on_this_first(effect)
            || matches!(trigger.event, TriggerEvent::DealsDamage { .. })
                && matches!(
                    effect,
                    Effect::Explore(Objects::This)
                        | Effect::Keyword(crate::effect::KeywordEffect::Connive {
                            objects: Objects::This,
                            ..
                        })
                )
    }

    /// What the trigger event was about: "that card", "that spell", "that creature"
    /// ([CR 603.2](https://yawgatog.com/resources/magic-rules/#R6032)).
    pub(super) fn triggered_on(&self) -> String {
        // "When that mana is spent to cast a red instant or sorcery spell, copy that spell".
        match self.triggering_mana() {
            Some(crate::Rider::CopyPaidAction { .. }) => return "that spell or ability".to_owned(),
            // "When you spend this mana to cast a Dragon creature spell, it enters with".
            Some(_) if self.names_you_spending() => return "it".to_owned(),
            Some(_) => return "that spell".to_owned(),
            None => {}
        }
        // "Destroy the blocking creature", where the trigger names a creature on each side and
        // compares their powers.
        if let Some(role) = self
            .trigger
            .and_then(|trigger| opposing_role(trigger.event))
        {
            return role.to_owned();
        }
        let said = self.triggered_noun();
        // "Whenever you cast your second spell each turn, copy it". A spell of a named kind
        // stays "that spell".
        let copies_the_numbered = self.trigger.is_some_and(|trigger| {
            trigger.cast_number.is_some()
                && matches!(trigger.subject, Subject::A(crate::Filter::Any))
        }) && self.ability.is_some_and(|ability| {
            matches!(ability.body(), Behavior::Data(Effect::CopySpell { .. }))
        });
        if copies_the_numbered {
            return "it".to_owned();
        }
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
                // "Whenever this creature deals combat damage, you may sacrifice it." Where it
                // deals damage "to a creature", the trigger is about that creature instead.
                matches!(trigger.subject, Subject::This)
                    && matches!(trigger.event, TriggerEvent::DealsDamage { to: DealtTo::Anything, .. })
                    || matches!(trigger.subject, Subject::A(_) | Subject::AttachedTo)
                    && matches!(
                        trigger.event,
                        TriggerEvent::Attacks
                            | TriggerEvent::AttacksBattle
                            | TriggerEvent::AttacksWith(_)
                            | TriggerEvent::DealsDamage { .. }
                            | TriggerEvent::Enters
                            | TriggerEvent::EntersTransformed
                            | TriggerEvent::Transforms
                    )
                    // "Whenever this creature or equipped creature attacks, ... it gets".
                    || trigger.subject.is_this_or_host()
                        && trigger.event == TriggerEvent::Attacks
                    || matches!(trigger.subject, Subject::Another(_))
                        && matches!(
                            trigger.event,
                            TriggerEvent::Attacks | TriggerEvent::TurnedFaceUp
                        )
                    // "... is turned face up, if it's a creature, it gets +2/+2": the
                    // intervening "if" has just called it "it".
                    || trigger.event == TriggerEvent::TurnedFaceUp
                        && self.ability.is_some_and(|ability| {
                            matches!(
                                ability.condition(),
                                Some(Condition::Is(Objects::TriggeredOn, Filter::Types(_)))
                            )
                        })
                    // "Whenever you turn a permanent face up, put a +1/+1 counter on it."
                    || trigger.event == TriggerEvent::TurnedFaceUp
                        && trigger.whose != Players::EachPlayer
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
    pub(super) fn new_sentence(
        &mut self,
        previous: Option<&Effect>,
        current: &Effect,
        joined: bool,
    ) {
        if joined {
            return;
        }
        // What this object did to itself, the next sentence says of "it": "Put a +1/+1
        // counter on this creature. It gains menace."
        let on_this = |effect: &Effect| {
            matches!(
                effect,
                Effect::AddCounters {
                    objects: Objects::This,
                    ..
                } | Effect::Counters(CounterEffect::AddCounterKinds {
                    objects: Objects::This,
                    ..
                }) | Effect::Modify {
                    objects: Objects::This,
                    modifications: [Modification::AddKeywords(_) | Modification::ModifyPt(..)],
                    ..
                } | Effect::Tap(Objects::This)
            )
        };
        // "This creature loses this ability and becomes an Aura enchantment with enchant creature.
        // Attach it to target creature."
        let attaches_what_it_became = matches!(
            (previous, current),
            (
                Some(Effect::Modify {
                    objects: Objects::This,
                    modifications: [Modification::LoseThisAbility, ..],
                    ..
                }),
                Effect::Attach {
                    objects: Objects::This,
                    ..
                }
            )
        );
        if (attaches_what_it_became || previous.is_some_and(on_this) && on_this(current))
            && !self.mentioned.iter().any(|&said| said)
        {
            self.it_next.set(true);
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

    /// "That creature", "that land": what `filter` picked out, named again.
    pub(super) fn that_noun(&mut self, filter: crate::Filter) -> String {
        self.noun(filter, super::filters::Kind::Permanent)
            .that_permanent()
    }

    /// "That creature's controller", "that land's controller": where this object is the one
    /// acting or "you" are, "its" would mean the wrong one, so a permanent named before is
    /// named by its kind.
    pub(super) fn possessive_by_kind(&mut self, objects: Objects) -> Option<String> {
        // "That source's controller loses 2 life".
        if objects == Objects::TriggeredOn && self.triggered_noun() == "that source" {
            return Some("that source's".to_owned());
        }
        // "If a creature is destroyed this way, you gain life equal to its toughness": the
        // condition has just spoken of the one target, so "its" is it though "you" act.
        if let (Objects::Target(n), Some((target, possessive))) =
            (objects, &self.named_condition_target)
            && n == *target
            && possessive == "its"
        {
            return Some(possessive.clone());
        }
        if !self.by_kind {
            return None;
        }
        // "You gain life equal to that creature's toughness", after "sacrifice a creature".
        if matches!(objects, Objects::Sacrificed) {
            let what = self.sacrificed.as_deref().unwrap_or("permanent");
            return Some(format!("that {what}'s"));
        }
        let filter = if let Objects::Target(n) = objects {
            let spec = *self.targets.get(n.index())?;
            if self.mentioned.get(n.index()) != Some(&true) || spec.several() {
                return None;
            }
            if spec.kind == TargetKind::Spell && self.dealing {
                return Some("that spell's".to_owned());
            }
            (spec.kind == TargetKind::Permanent).then_some(spec.filter)?
        } else if objects == Objects::TriggeredOn
            && self.dealing
            && !matches!(
                self.trigger?.event,
                crate::TriggerEvent::Casts
                    | crate::TriggerEvent::CastsFrom(_)
                    | crate::TriggerEvent::CastUsingTeamwork
            )
        {
            // Only where this object deals damage: "that spell's mana value" says more.
            if let Subject::A(filter) | Subject::Another(filter) = self.trigger?.subject {
                filter
            } else {
                return None;
            }
        } else {
            return None;
        };
        Some(format!("{}'s", self.that_noun(filter)))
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
        // "Choose a card at random exiled with this enchantment and put it onto the
        // battlefield tapped."
        let puts_chosen = matches!(
            (before, effect),
            (
                Effect::ChooseAtRandom(Objects::ExiledWithThis),
                Effect::PutOntoBattlefield(_)
            )
        );
        puts_chosen
            || joined_by_and(before, effect, rest.first())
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

    /// The clauses an effect says, each a sentence once capitalized and closed: "draw three
    /// cards", "put two cards from your hand on top of your library in any order".
    pub(super) fn effect(&mut self, effect: &Effect) -> Vec<String> {
        // Once the text has nested too deeply it stays unwritten: writing on from each
        // level again could take exponential time.
        if self.endless || self.nested >= DEEPEST {
            self.endless = true;
            return vec!["[abilities that name each other without end]".to_owned()];
        }
        // Damage this object deals, and what "you" gain, lose or create for a number read from
        // something else.
        let by_kind = matches!(
            effect,
            Effect::DealDamage { .. }
                | Effect::GainLife {
                    player: Players::You,
                    ..
                }
                | Effect::LoseLife {
                    player: Players::You,
                    ..
                }
        );
        let saved = std::mem::replace(&mut self.by_kind, by_kind);
        let dealing = matches!(effect, Effect::DealDamage { .. });
        let saved_dealing = std::mem::replace(&mut self.dealing, dealing);
        self.nested += 1;
        let clauses = self.effect_clauses(effect);
        self.nested -= 1;
        self.by_kind = saved;
        self.dealing = saved_dealing;
        clauses
    }
}
