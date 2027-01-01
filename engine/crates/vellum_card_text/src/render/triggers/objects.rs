//! What an instruction calls the object its trigger was about, where Oracle text says "it".

use super::super::Ctx;
use super::super::filters::Kind;
use crate::ability::Behavior;
use crate::effect::{Effect, Objects, Players};
use crate::filter::Filter;
use crate::trigger::{DealtTo, Subject, Trigger, TriggerEvent};

/// What happens to the permanents of a trigger on tapping or on excess damage: "becomes tapped",
/// or "become tapped" of "one or more" of them.
pub(super) const fn becomes(trigger: &Trigger) -> &'static str {
    match (trigger.event, trigger.batched) {
        (TriggerEvent::BecomesTappedNotAttacking, _) => {
            "becomes tapped, if it isn't being declared as an attacker"
        }
        (TriggerEvent::BecomesTapped, true) => "become tapped",
        (TriggerEvent::BecomesTapped, false) => "becomes tapped",
        (TriggerEvent::DealtExcessDamage, true) => "are dealt excess damage",
        (TriggerEvent::DealtExcessDamage, false) => "is dealt excess damage",
        (_, true) => "are dealt excess noncombat damage",
        (_, false) => "is dealt excess noncombat damage",
    }
}

/// "Enters, if it entered from a graveyard or was cast from a graveyard"
/// ([`TriggerEvent::EntersFromOrCastFrom`]), or what "one or more" of them do. An effect that
/// `named` them is about those alone: "enter, if they entered or were cast from a graveyard".
/// With a `caster`, it is "if it entered from a graveyard or you cast it from a graveyard".
pub(super) fn enters_from_or_cast_from(
    zone: crate::Zone,
    batched: bool,
    named: bool,
    caster: Option<&str>,
) -> String {
    let place = super::super::filters::zone_name(zone);
    let from = if zone == crate::Zone::Exile {
        place.to_owned()
    } else {
        format!("a {place}")
    };
    if batched && named {
        return format!("enter, if they entered or were cast from {from}");
    }
    if let Some(caster) = caster {
        return format!("enters, if it entered from {from} or {caster} cast it from {from}");
    }
    let (enters, which) = if batched {
        ("enter", "one or more of them")
    } else {
        ("enters", "it")
    };
    format!("{enters}, if {which} entered from {from} or was cast from {from}")
}

impl Ctx {
    /// "When an exiled card enters under your control this way" ([`TriggerEvent::ReturnedByThis`]).
    pub(super) fn returned_by_this_text(&mut self, trigger: &Trigger) -> String {
        if trigger.whose == Players::You {
            "when an exiled card enters under your control this way".to_owned()
        } else {
            let (who, _) = self.trigger_player(trigger.whose);
            format!("when an exiled card enters under {who}'s control this way")
        }
    }

    /// The object a permanent is attached to: "it" for the creature that entered, as in
    /// "whenever a creature you control enters, you may attach this Equipment to it".
    pub(in crate::render) fn attach_host(&mut self, to: Objects) -> String {
        let entered = |trigger: &Trigger| {
            matches!(
                trigger.event,
                TriggerEvent::Enters | TriggerEvent::EntersFrom(_)
            )
        };
        // "Whenever Shagrat attacks, attach up to one target Equipment to it": the trigger
        // has just named this creature.
        let attacking = |trigger: &Trigger| {
            matches!(trigger.subject, Subject::This) && trigger.event == TriggerEvent::Attacks
        };
        if to == Objects::TriggeredOn && self.trigger.is_some_and(entered) {
            "it".to_owned()
        } else if to == Objects::This && self.trigger.is_some_and(attacking) {
            self.naming(to, "it".to_owned())
        } else {
            self.objects(to)
        }
    }

    /// The object a token copies: "it" for the source of a player's damage, as in "whenever a
    /// creature you control deals combat damage to a player, create a token that's a copy of
    /// it". A creature that entered is "that creature".
    pub(in crate::render) fn copied_object(&mut self, of: Objects) -> String {
        let dealt = |trigger: &Trigger| {
            matches!(
                trigger.event,
                TriggerEvent::DealsDamage {
                    to: DealtTo::Player | DealtTo::PlayerOrPlaneswalker | DealtTo::PlayerOrBattle,
                    ..
                }
            )
        };
        if of == Objects::TriggeredOn && self.trigger.is_some_and(dealt) {
            "it".to_owned()
        } else if of == Objects::Those && self.exiles_those() {
            "the exiled card".to_owned()
        } else {
            self.objects(of)
        }
    }

    /// Whether the ability has its player choose a card to exile and then exiles it, so that
    /// "those" is "the exiled card" afterwards.
    fn exiles_those(&self) -> bool {
        self.ability.is_some_and(|ability| {
            matches!(ability.body(), Behavior::Data(effect)
                if effect.any(&|one| matches!(one, Effect::Exile(Objects::Those)))
                    && effect.any(&|one| matches!(one, Effect::Choose { prompt, .. }
                        if prompt.places[0] == crate::Place::Exile)))
        })
    }
}

impl Ctx {
    /// "Whenever a creature is exiled from the battlefield", of each permanent apart
    /// ([`Trigger::exiled_from_battlefield`]).
    pub(super) fn each_exiled_text(&mut self, trigger: &Trigger) -> String {
        let kind = Kind::Permanent;
        let one = match trigger.subject {
            Subject::A(filter) => self.noun(filter, kind).indefinite(kind),
            Subject::Another(filter) => {
                format!("another {}", self.noun(filter, kind).singular(kind))
            }
            Subject::This
            | Subject::ThisOr(_)
            | Subject::AttachedTo
            | Subject::Carried(_)
            | Subject::AttackingYouOrYourPlaneswalkers => self.this.clone(),
        };
        format!("whenever {one} is exiled from the battlefield")
    }
}

/// Whether `filter` accepts only creatures and planeswalkers.
pub(super) fn creature_or_planeswalker(filter: &crate::Filter) -> bool {
    let both = crate::Types::CREATURE.union(crate::Types::PLANESWALKER);
    match filter {
        crate::Filter::Types(types) => both.contains(*types),
        crate::Filter::All(parts) => parts.iter().any(creature_or_planeswalker),
        crate::Filter::AnyOf(parts) => parts.iter().all(creature_or_planeswalker),
        _ => false,
    }
}

impl Ctx {
    /// "Whenever this creature or another creature is returned to your hand from the
    /// battlefield": the permanents are those you own, whoever controls them, since each goes to
    /// its owner's hand (see CR 400.3). The source is one of them where it is such a permanent.
    pub(in crate::render) fn returned_to_your_hand(&mut self, trigger: &Trigger) -> Option<String> {
        let Subject::A(Filter::All(
            &[kind_of @ Filter::Types(types), Filter::Owned(&Players::You)],
        )) = trigger.subject
        else {
            return None;
        };
        if trigger.batched || trigger.whose != Players::EachPlayer {
            return None;
        }
        let kind = Kind::Permanent;
        let noun = self.noun(kind_of, kind).singular(kind);
        let among = self.face.is_some_and(|face| face.types.contains(types));
        let subject = if among {
            format!("{} or another {noun}", self.this_word())
        } else {
            super::super::words::with_article(&noun)
        };
        Some(format!(
            "whenever {subject} is returned to your hand from the battlefield"
        ))
    }
}
