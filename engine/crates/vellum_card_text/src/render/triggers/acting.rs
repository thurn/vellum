//! The words of a trigger about the object that acts or that the event happens to.

use super::super::filters::ATTACKING_YOU;
use super::Ctx;
use super::Kind;
use crate::characteristics::Types;
use crate::continuous::Duration;
use crate::effect::Players;
use crate::filter::Filter;
use crate::trigger::{Subject, Trigger, TriggerEvent};

/// Whether a trigger on `event` that lasts the turn says so after the event: "whenever you cast a
/// noncreature spell this turn", "whenever you gain life this turn", "whenever a card is put into an
/// opponent's graveyard from anywhere this turn".
pub(super) const fn says_this_turn(event: TriggerEvent) -> bool {
    matches!(
        event,
        TriggerEvent::Casts
            | TriggerEvent::CastsFrom(_)
            | TriggerEvent::CastUsingTeamwork
            | TriggerEvent::CastsOrCopies
            | TriggerEvent::Copies
            | TriggerEvent::PlayerAttacks(_)
            | TriggerEvent::GainsLife
            | TriggerEvent::GainsLifeFromSpell(_)
            | TriggerEvent::PutIntoGraveyard { .. }
            | TriggerEvent::PutIntoGraveyardFrom(_)
            | TriggerEvent::DiscardedByOpponent
    )
}

/// A creature that attacks one of the controller's opponents or a planeswalker one controls.
const ATTACKER_OF_AN_OPPONENT: crate::Filter = crate::Filter::All(&[
    crate::Filter::Types(crate::Types::CREATURE),
    crate::Filter::AttackingPlayerOrPlaneswalkers(&Players::EachOpponent),
]);

impl Ctx {
    /// "Whenever damage that would be dealt to you is prevented"
    /// ([`TriggerEvent::DamagePreventedTo`]).
    pub(super) fn damage_prevented_text(&mut self, players: Players) -> String {
        let (who, _) = self.trigger_player(players);
        format!("whenever damage that would be dealt to {who} is prevented")
    }

    /// "Blocks one or more black creatures" ([`Trigger::blocks_one_or_more`]).
    pub(super) fn blocks_one_or_more(&mut self, what: crate::Filter) -> String {
        let creatures =
            (self.noun(what, Kind::Permanent)).phrase_joined(Kind::Permanent, true, "or");
        format!("blocks one or more {creatures}")
    }

    /// "Becomes blocked by one or more colorless creatures"
    /// ([`Trigger::becomes_blocked_by_one_or_more`]).
    pub(super) fn blocked_by_one_or_more(&mut self, by: crate::Filter) -> String {
        let creatures = (self.noun(by, Kind::Permanent)).phrase_joined(Kind::Permanent, true, "or");
        format!("becomes blocked by one or more {creatures}")
    }

    /// "Whenever a white instant or sorcery spell causes `who` to gain life"
    /// ([`TriggerEvent::GainsLifeFromSpell`]).
    pub(super) fn life_from_spell_text(&mut self, filter: &Filter, who: &str) -> String {
        let spell = self.noun(*filter, Kind::Spell).indefinite(Kind::Spell);
        format!("whenever {spell} causes {who} to gain life")
    }

    /// "Whenever you tap an untapped creature an opponent controls" ([`TriggerEvent::Taps`]), or
    /// with "one or more untapped creatures your opponents control", where `player_taps` is "you
    /// tap". The filter leaves "untapped" out.
    pub(super) fn taps_trigger_text(&mut self, trigger: &Trigger, player_taps: &str) -> String {
        let kind = Kind::Permanent;
        let what = match trigger.subject {
            Subject::A(filter) | Subject::Another(filter) | Subject::ThisOr(filter) => {
                let mut noun = self.noun(filter, kind);
                noun.first_adjective("untapped");
                match (trigger.subject, trigger.batched) {
                    (Subject::A(_), false) => noun.indefinite(kind),
                    (Subject::A(_), true) => format!("one or more {}", noun.plural(kind)),
                    (Subject::Another(_), true) => {
                        format!("one or more other {}", noun.plural(kind))
                    }
                    (Subject::ThisOr(_), _) => {
                        format!("{} or another {}", self.this, noun.singular(kind))
                    }
                    _ => format!("another {}", noun.singular(kind)),
                }
            }
            Subject::AttachedTo => self.attached_to(),
            Subject::This | Subject::Carried(_) | Subject::AttackingYouOrYourPlaneswalkers => {
                self.this.clone()
            }
        };
        format!("whenever {player_taps} {what}")
    }

    /// "Whenever you discard a card", "whenever an opponent discards a land card" and "whenever you
    /// discard one or more nonland cards" ([`TriggerEvent::Discards`]), after the player and verb.
    /// "When a spell or ability an opponent controls causes you to discard this card" is
    /// [`TriggerEvent::DiscardedByOpponent`].
    pub(super) fn discards_text(&mut self, trigger: &Trigger, discard: &str) -> String {
        if trigger.event == TriggerEvent::DiscardedByOpponent {
            let cause = "a spell or ability an opponent controls causes you to discard";
            return if matches!(trigger.subject, Subject::This) {
                format!("when {cause} this card")
            } else if trigger.batched {
                format!("whenever {cause} cards")
            } else {
                format!("whenever {cause} a card")
            };
        }
        // "Whenever one or more players discard one or more cards": one event for all of
        // them (CR 603.2c). The trigger is about each player's discard apart, "whenever a player
        // discards one or more cards", so only a limit on it says as much.
        if trigger.batched
            && trigger.whose == Players::EachPlayer
            && self
                .ability
                .is_some_and(|ability| ability.is_once_each_turn())
            && matches!(trigger.subject, Subject::A(crate::filter::Filter::Any))
        {
            return "whenever one or more players discard one or more cards".to_owned();
        }
        let card = if trigger.batched {
            // "Whenever you discard one or more nonland cards".
            let kind = Kind::Card(None);
            let cards = match trigger.subject {
                Subject::A(filter) if filter != crate::filter::Filter::Any => {
                    self.noun(filter, kind).plural(kind)
                }
                _ => "cards".to_owned(),
            };
            format!("one or more {cards}")
        } else {
            match trigger.subject {
                // A card is discarded once: "When you discard this card".
                Subject::This => return format!("when {discard} this card"),
                Subject::Another(filter) => {
                    let kind = Kind::Card(None);
                    format!("another {}", self.noun(filter, kind).singular(kind))
                }
                // "Whenever an opponent discards a land card".
                Subject::A(filter) if filter != crate::filter::Filter::Any => {
                    let kind = Kind::Card(None);
                    self.noun(filter, kind).indefinite(kind)
                }
                Subject::AttachedTo
                | Subject::Carried(_)
                | Subject::AttackingYouOrYourPlaneswalkers
                | Subject::ThisOr(_)
                | Subject::A(_) => "a card".to_owned(),
            }
        };
        format!("whenever {discard} {card}")
    }

    /// A trigger whose subject is the object the event happens to or the object that acts.
    #[allow(clippy::too_many_lines, reason = "one arm per subject")]
    pub(in crate::render) fn object_trigger_text(&mut self, trigger: &Trigger) -> String {
        let duration = if matches!(
            trigger.event,
            TriggerEvent::Attacks
                | TriggerEvent::Dies
                | TriggerEvent::Leaves
                | TriggerEvent::Enters
                | TriggerEvent::Blocks { .. }
                | TriggerEvent::BecomesBlocked { .. }
        ) && trigger.until == Some(Duration::EndOfTurn)
        {
            " this turn"
        } else {
            ""
        };
        if trigger.batched
            && let Some(subject) = self.batched_subject(trigger, Kind::Permanent)
        {
            return format!("whenever {subject} {}{duration}", self.event_verb(trigger));
        }
        if let Some(text) = self.attacks_you_text(trigger, duration) {
            return text;
        }
        if let Some(text) = self.you_attack_with_text(trigger) {
            return text;
        }
        let (word, subject) = match trigger.subject {
            Subject::This => (
                // A delayed ability triggers only once unless it says how long it lasts, and Hellish
                // Rebuke's sacrifices the permanent.
                if happens_again(trigger.event)
                    && !(trigger.delayed && trigger.until.is_none())
                    && !trigger.is_about_the_caster()
                {
                    "whenever"
                } else {
                    "when"
                },
                self.this.clone(),
            ),
            Subject::AttachedTo => (
                if matches!(
                    trigger.event,
                    TriggerEvent::DiesOrExiled | TriggerEvent::Transforms
                ) || (trigger.event == TriggerEvent::Dies
                    && matches!(self.attached, crate::render::Attached::Aura { .. }))
                {
                    "when"
                } else {
                    "whenever"
                },
                self.attached_to(),
            ),
            // "When it dies under your control this turn": the spell has just named its target.
            Subject::Carried(_)
                if trigger.whose != Players::EachPlayer
                    && trigger.event != TriggerEvent::Attacks =>
            {
                ("when", "it".to_owned())
            }
            // "Whenever that creature deals combat damage this turn": only a creature deals
            // combat damage, and it may do so more than once. So too "whenever that creature
            // attacks the monarch this turn".
            Subject::Carried(crate::Filter::Any)
                if matches!(
                    trigger.event,
                    TriggerEvent::DealsDamage { .. } | TriggerEvent::Attacks
                ) =>
            {
                ("whenever", "that creature".to_owned())
            }
            Subject::Carried(filter)
                if matches!(trigger.event, TriggerEvent::IsDealtDamage { .. })
                    && trigger.until == Some(Duration::EndOfTurn) =>
            {
                return format!(
                    "whenever {} {} this turn",
                    self.carried_subject(filter),
                    self.event_verb(trigger)
                );
            }
            // "When that creature leaves the battlefield this turn", of the creature targeted.
            Subject::Carried(crate::Filter::Any)
                if trigger.event == TriggerEvent::Leaves
                    && trigger.until == Some(Duration::EndOfTurn)
                    && self.carried_subject(crate::Filter::Any) == "that permanent" =>
            {
                (
                    "when",
                    self.naming(crate::Objects::Carried, "that creature".to_owned()),
                )
            }
            Subject::Carried(filter) => ("when", self.marked_carried_subject(filter)),
            Subject::AttackingYouOrYourPlaneswalkers => ("whenever", "a creature".to_owned()),
            // The attacker is described by what it attacks.
            Subject::A(filter)
                if trigger.event == TriggerEvent::Attacks && filter == ATTACKER_OF_AN_OPPONENT =>
            {
                return "whenever a creature attacks one of your opponents or a planeswalker an \
                        opponent controls"
                    .to_owned();
            }
            // A spell deals damage too (CR 120.1), so a damage source is no permanent.
            Subject::A(crate::Filter::Whose(&Players::You))
                if matches!(trigger.event, TriggerEvent::DealsDamage { .. }) =>
            {
                ("whenever", "a source you control".to_owned())
            }
            Subject::A(crate::Filter::OneOf(&crate::Objects::PutOntoBattlefieldWithThis)) => (
                "when",
                format!("the creature put onto the battlefield with {}", self.this),
            ),
            Subject::A(crate::Filter::CreatedWithThis) => ("when", "the token".to_owned()),
            Subject::A(filter) => {
                let kind = subject_kind(trigger.event, filter);
                let named = super::parts::named_before_the_verb(trigger.event, filter);
                ("whenever", self.noun(named, kind).indefinite(kind))
            }
            Subject::Another(filter) => (
                "whenever",
                format!(
                    "another {}",
                    self.noun(filter, Kind::Permanent).singular(Kind::Permanent)
                ),
            ),
            // "Whenever this creature or enchanted creature attacks".
            Subject::ThisOr(_) if trigger.subject.is_this_or_host() => (
                "whenever",
                format!("{} or {}", self.this, self.attached_to()),
            ),
            Subject::ThisOr(_) if trigger.subject.is_this_or_partner() => (
                "whenever",
                format!("{} or a creature it's paired with", self.this),
            ),
            Subject::ThisOr(filter) => {
                let other = self.noun(filter, Kind::Permanent).singular(Kind::Permanent);
                ("whenever", format!("{} or another {other}", self.this))
            }
        };
        // "Whenever a creature enchanted player controls enters" or "dies". A carried object's
        // death says whose control it dies under after the verb.
        let carried_death =
            trigger.event == TriggerEvent::Dies && matches!(trigger.subject, Subject::Carried(_));
        let controls = if matches!(trigger.event, TriggerEvent::Enters | TriggerEvent::Dies)
            && trigger.whose != Players::EachPlayer
            && !carried_death
        {
            format!(" {}", self.controls(trigger.whose, true))
        } else {
            String::new()
        };
        let buried = self.while_buried(trigger);
        format!(
            "{word} {subject}{controls} {}{duration}{buried}",
            self.event_verb(trigger)
        )
    }

    /// "Whenever a creature with flying attacks you or a planeswalker you control": the verb
    /// says whom it attacks, so the noun doesn't.
    fn attacks_you_text(&mut self, trigger: &Trigger, duration: &str) -> Option<String> {
        let Subject::A(filter @ crate::Filter::All(parts)) = trigger.subject else {
            return None;
        };
        if trigger.event != TriggerEvent::Attacks
            || !parts.contains(&crate::Filter::AttackingYouOrYourPlaneswalkers)
        {
            return None;
        }
        let kind = Kind::Permanent;
        let mut noun = self.noun(filter, kind);
        noun.drop_suffix(ATTACKING_YOU);
        let subject = noun.indefinite(kind);
        Some(format!(
            "whenever {subject} attacks you or a planeswalker you control{duration}{}",
            self.while_buried(trigger)
        ))
    }
}

/// What kind of object `subject`, the filter of the subject of `event`, is about. Only a spell has
/// targets as it deals damage, and only a spell is an instant or a sorcery as it does.
fn subject_kind(event: TriggerEvent, subject: Filter) -> Kind {
    let TriggerEvent::DealsDamage { to, .. } = event else {
        return Kind::Permanent;
    };
    if matches!(to, crate::DealtTo::SoleTarget(_)) || asks_for_spells(subject) {
        Kind::Spell
    } else if is_a_source_of_a_color(&subject) {
        Kind::Source
    } else {
        Kind::Permanent
    }
}

/// Whether `subject` is "a red source you control": any object of a color and a player's, so not
/// only a permanent (see CR 120.1).
pub(super) const fn is_a_source_of_a_color(subject: &Filter) -> bool {
    matches!(
        subject,
        Filter::All([Filter::ColorWords(_), Filter::Whose(_)])
    )
}

/// Whether `filter` accepts only instants and sorceries.
#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "every other filter accepts permanents too"
)]
fn asks_for_spells(filter: Filter) -> bool {
    match filter {
        Filter::Types(types) => Types::INSTANT.union(Types::SORCERY).contains(types),
        Filter::InZone(crate::Zone::Stack) => true,
        Filter::All(each) => each.iter().any(|&one| asks_for_spells(one)),
        Filter::AnyOf(each) => !each.is_empty() && each.iter().all(|&one| asks_for_spells(one)),
        _ => false,
    }
}

/// Whether `event` may happen to "this" more than once, so that its ability says "whenever this"
/// and not "when this".
const fn happens_again(event: TriggerEvent) -> bool {
    matches!(
        event,
        TriggerEvent::Attacks
            | TriggerEvent::AttacksBattle
            | TriggerEvent::AttacksWith(_)
            | TriggerEvent::AttacksWithOther(_)
            | TriggerEvent::AttacksWithAtLeast(..)
            | TriggerEvent::AttacksAndIsntBlocked
            | TriggerEvent::Blocks { .. }
            | TriggerEvent::DealsDamage { .. }
            | TriggerEvent::BecomesTargetOfSpell
            | TriggerEvent::BecomesTargetOfSpellPermanent
            | TriggerEvent::BecomesTargetOfSpellOf(_)
            | TriggerEvent::BecomesTargetOfSpellPermanentOf(_)
            | TriggerEvent::PhasesIn
            | TriggerEvent::BecomesTargetOfSpellOrAbility
            | TriggerEvent::BecomesTargetOfBackupAbility
            | TriggerEvent::PlayerOrPermanentBecomesTargetOfAbility
            | TriggerEvent::BecomesTargetOfAbilityOf(_)
            | TriggerEvent::BecomeTargetOfActivatedAbility
            | TriggerEvent::AbilityTargetingOnly
            | TriggerEvent::Mutates
            | TriggerEvent::BecomesBlocked { .. }
            | TriggerEvent::BlocksOrBecomesBlocked { .. }
            | TriggerEvent::BlocksOrBecomesBlockedOnce
            | TriggerEvent::BecomesBlockedByAtLeast(_)
            | TriggerEvent::IsDealtDamage { .. }
            | TriggerEvent::IsDealtDamageAtLeast(_)
            | TriggerEvent::BecomesTapped
            | TriggerEvent::BecomesTappedNotAttacking
            | TriggerEvent::BecomesUntapped
            | TriggerEvent::BecomesUnattached
            | TriggerEvent::BecomesAttached { .. }
            | TriggerEvent::EntersAttached(_)
            | TriggerEvent::Transforms
            | TriggerEvent::EntersOrTransformsInto
            | TriggerEvent::EntersAttacking
            | TriggerEvent::Acts(_)
    )
}
