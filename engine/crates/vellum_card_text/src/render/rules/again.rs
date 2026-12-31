//! "That ability triggers an additional time" ([`crate::Governed::TriggersAgain`]), and "don't cause
//! abilities to trigger" ([`crate::Governed::EnteringCausesNoTriggers`]).

use super::super::Ctx;
use super::super::filters::Kind;
use crate::continuous::{
    Duration, Governed, PermanentRule, RuleChange, TriggerCause, TriggerSources,
};
use crate::effect::Objects;
use crate::filter::Filter;
use crate::ids::{Zone, ZoneSet};

/// How long a rule change that says it last lasts: "Its activated abilities can't be activated
/// this turn", and otherwise the usual suffix.
pub(in crate::render) fn suffix(what: Governed, duration: Duration, this: &str) -> String {
    match (what, duration) {
        (Governed::ActivateAbilitiesOf(_) | Governed::Regenerate(_), Duration::EndOfTurn) => {
            " this turn".to_owned()
        }
        (Governed::AttackingDoesntTap { .. }, Duration::EndOfCombat) => {
            format!(" this combat if {this} is untapped")
        }
        _ => crate::render::words::duration_suffix(duration, this),
    }
}

/// Whether an effect that starts `what` says how long it lasts at the end: "Its activated abilities
/// can't be activated for as long as it remains tapped", "It can't have counters put on it for as
/// long as this creature remains on the battlefield".
pub(in super::super) fn says_how_long_last(what: Governed) -> bool {
    matches!(
        what,
        Governed::ActivateAbilitiesOf(_)
            | Governed::AttackYouOrYourPlaneswalkers(Objects::Those)
            | Governed::AttackYouOrYourPermanents(Objects::Those)
            | Governed::Regenerate(_)
            | Governed::AttackingDoesntTap { .. }
            | Governed::GetAnyCounters
            | Governed::OfPermanents {
                rule: PermanentRule::CantGetAnyCounters,
                ..
            }
    )
}

/// Whether an effect that starts `what` for the turn says "this turn" after all the rest: "Permanents
/// you control can't be the targets of blue or black spells your opponents control this turn."
pub(in super::super) const fn says_this_turn_last(what: Governed) -> bool {
    matches!(
        what,
        Governed::AttackYou(_)
            | Governed::SpellCosts {
                spells: crate::Filter::Chosen(crate::ChosenKind::CardName),
                ..
            }
            | Governed::PreventDamage { .. }
            | Governed::BeAttackedWithPlaneswalkers
            | Governed::CantAttackMatchingPlaneswalkers { .. }
            | Governed::PlayFromZone {
                zones: ZoneSet::GRAVEYARD,
            }
            | Governed::PlayerBeAttacked
            | Governed::AttackPlayer(_)
            | Governed::BeSacrificed(Objects::This | Objects::Those)
            | Governed::SearchLibraries
            | Governed::ChooseVotes
            | Governed::Block(Objects::Target(_))
            | Governed::CantBeTargetedByOpponents(Objects::All { .. })
            | Governed::CantBeTargetedByOpponentsSpells { .. }
            | Governed::CantBeTargetedByOnly(..)
            | Governed::CantBeTargetedBySpells { .. }
            | Governed::Counter(Objects::All {
                zone: Zone::Stack,
                ..
            })
            | Governed::CounterBy {
                objects: Objects::All {
                    zone: Zone::Stack,
                    ..
                },
                ..
            }
    )
}

impl Ctx {
    /// "If a triggered ability of an Ally you control triggers, that ability triggers an
    /// additional time.", or with a cause, "If a permanent entering causes a
    /// triggered ability of a permanent you control to trigger, that ability triggers an
    /// additional time." With `spells` and `another`, "a triggered ability of a colorless spell
    /// you control or another colorless permanent you control".
    pub(super) fn triggers_again(
        &mut self,
        sources: TriggerSources,
        cause: TriggerCause,
        spells: bool,
        another: bool,
    ) -> String {
        let source = match sources {
            TriggerSources::Permanents(filter) => {
                let noun = self.noun(filter, Kind::Permanent);
                let permanent = if another {
                    format!("another {}", noun.singular(Kind::Permanent))
                } else {
                    noun.indefinite(Kind::Permanent)
                };
                if spells {
                    let spell = self.noun(filter, Kind::Spell).indefinite(Kind::Spell);
                    format!("{spell} or {permanent}")
                } else {
                    permanent
                }
            }
            TriggerSources::ThisOrAttached(filter) => {
                let attached = self
                    .noun(*filter, Kind::Permanent)
                    .indefinite(Kind::Permanent);
                format!("{} or {attached} attached to it", self.this)
            }
            TriggerSources::Host => self.objects(crate::effect::Objects::AttachedTo),
            TriggerSources::ThisOrYourEmblem => format!("{} or an emblem you own", self.this),
            TriggerSources::Object(objects) => self.objects(objects),
            TriggerSources::DungeonRoomsYouOwn => {
                return "room abilities of dungeons you own trigger an additional time".to_owned();
            }
        };
        let cause = match cause {
            TriggerCause::Any => {
                return format!(
                    "if a triggered ability of {source} triggers, that ability triggers an \
                     additional time"
                );
            }
            TriggerCause::PermanentEntering(filter) => {
                let entering = self
                    .noun(*filter, Kind::Permanent)
                    .indefinite(Kind::Permanent);
                format!("{entering} entering")
            }
            TriggerCause::PermanentEnteringOrLeaving(filter) => {
                let moving = self
                    .noun(*filter, Kind::Permanent)
                    .indefinite(Kind::Permanent);
                format!("{moving} entering or leaving the battlefield")
            }
            TriggerCause::CreatureDying => "a creature dying".to_owned(),
            TriggerCause::CreatureAttacking => "a creature attacking".to_owned(),
            TriggerCause::ControlledCreatureAttacking => {
                "a creature you control attacking".to_owned()
            }
            TriggerCause::YouGainLife => "you gaining life".to_owned(),
            TriggerCause::CardDrawn => "a player drawing a card".to_owned(),
            TriggerCause::CastOrCopySpell(filter) => {
                let spell = self.noun(*filter, Kind::Spell).indefinite(Kind::Spell);
                format!("you casting or copying {spell}")
            }
            TriggerCause::YourCreatureHitsPlayer => {
                "a creature you control dealing combat damage to a player".to_owned()
            }
            TriggerCause::DamageToYourCreature => {
                "a creature you control being dealt damage".to_owned()
            }
            TriggerCause::TurningFaceUp => "turning a face-down permanent face up".to_owned(),
        };
        format!(
            "if {cause} causes a triggered ability of {source} to trigger, that ability triggers \
             an additional time"
        )
    }

    /// "Artifacts and creatures entering don't cause abilities to trigger."
    /// ([`crate::Governed::EnteringCausesNoTriggers`]).
    pub(in crate::render) fn silent_event(&mut self, filter: Filter, event: &str) -> String {
        let subject = self.noun(filter, Kind::Permanent).plural(Kind::Permanent);
        format!("{subject} {event} don't cause abilities to trigger")
    }

    /// "Permanents entering don't cause abilities of permanents your opponents control to trigger."
    /// ([`crate::Governed::EnteringCausesNoTriggersOf`]).
    fn entering_is_silent_to(&mut self, entering: Filter, sources: Filter) -> String {
        let entering = self.noun(entering, Kind::Permanent).plural(Kind::Permanent);
        let sources = self.noun(sources, Kind::Permanent).plural(Kind::Permanent);
        format!("{entering} entering don't cause abilities of {sources} to trigger")
    }

    /// A rule about some permanents ([`crate::Governed::OfPermanents`]), for `who`, or about entries
    /// that trigger nothing for some.
    pub(super) fn permanent_rule(&mut self, what: Governed, who: &str) -> String {
        if let Governed::EnteringCausesNoTriggersOf { entering, sources } = what {
            return self.entering_is_silent_to(entering, sources);
        }
        let Governed::OfPermanents { permanents, rule } = what else {
            unreachable!("a rule about some permanents");
        };
        match rule {
            PermanentRule::ActivateAsThoughHasty => format!(
                "{who} may activate abilities of {} as though those creatures had haste",
                self.group(permanents)
            ),
            PermanentRule::LethalDamageByPower => format!(
                "lethal damage dealt to {} is determined by their power rather than their toughness",
                self.group(permanents)
            ),
            PermanentRule::LethalDamageFromOneSource => format!(
                "{} can't be destroyed by lethal damage unless lethal damage dealt by a single \
                 source is marked on it",
                self.objects(permanents)
            ),
            PermanentRule::SurvivesZeroLoyalty => format!(
                "{} aren't put into their owners' graveyards for having 0 loyalty",
                self.group(permanents)
            ),
            PermanentRule::BoastTwice => format!(
                "{} can boast twice during each of your turns rather than once",
                self.group(permanents)
            ),
            PermanentRule::AttackedByAtMost(limit) => {
                let creatures = if limit == 1 { "creature" } else { "creatures" };
                format!(
                    "no more than {} {creatures} can attack {} each combat",
                    super::super::words::number(limit),
                    self.objects(permanents)
                )
            }
            PermanentRule::ActivateLoyaltyTwice => {
                let of = if what.group().is_some() {
                    self.group(permanents)
                } else {
                    self.objects(permanents)
                };
                format!(
                    "{who} may activate the loyalty abilities of {of} twice each turn rather than \
                     only once"
                )
            }
            PermanentRule::AttachedOnlyTo(hosts) => {
                let host = self.noun(*hosts, Kind::Permanent).singular(Kind::Permanent);
                format!(
                    "{} can be attached only to {}",
                    self.objects(permanents),
                    super::super::words::with_article(&host)
                )
            }
            PermanentRule::CantBeEquipped => {
                format!("{} can't be equipped", self.objects(permanents))
            }
            PermanentRule::CantBeEnchanted => {
                format!("{} can't be enchanted", self.objects(permanents))
            }
            PermanentRule::CantBeEnchantedByOthers => {
                format!(
                    "{} can't be enchanted by other Auras",
                    self.objects(permanents)
                )
            }
            PermanentRule::CantBeBeamedUp => {
                format!("{} can't be beamed up", self.objects(permanents))
            }
            PermanentRule::CantGetCounters(kind) => format!(
                "{} can't have {} counters put on them",
                self.group(permanents),
                kind.name()
            ),
            PermanentRule::CountersAtMost(kind, limit) => format!(
                "{} can't have more than {} {} counters on it",
                self.objects(permanents),
                super::super::words::number(limit),
                kind.name()
            ),
            // "Counters can't be put on artifacts, creatures, enchantments, or lands."
            PermanentRule::CantGetAnyCounters if matches!(permanents, Objects::All { .. }) => {
                let permanents = self.group(permanents).replace(", and ", ", or ");
                format!("counters can't be put on {permanents}")
            }
            PermanentRule::CantGetAnyCounters => {
                let it = self.objects(permanents);
                format!("{it} can't have counters put on it")
            }
        }
    }

    /// A rule change as an effect starts it: as a static ability says it, except that a second
    /// loyalty activation, or more of them, is for "this turn" rather than "each turn".
    pub(in super::super) fn started_change(&mut self, rule: &RuleChange) -> String {
        if let Governed::ExtraLoyaltyActivations(added) = rule.what {
            let who = self.player(rule.players);
            return super::super::paid::extra_loyalty(added, &who, "this turn");
        }
        let Governed::OfPermanents {
            permanents,
            rule: PermanentRule::ActivateLoyaltyTwice,
        } = rule.what
        else {
            return self.rule_change(rule);
        };
        let who = self.player(rule.players);
        let abilities = if rule.what.group().is_some() {
            format!("the loyalty abilities of {}", self.group(permanents))
        } else {
            format!("loyalty abilities of {}", self.objects(permanents))
        };
        format!("{who} may activate {abilities} twice this turn rather than only once")
    }
}
