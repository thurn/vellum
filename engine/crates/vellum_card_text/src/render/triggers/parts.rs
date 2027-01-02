//! The wording of triggers that need a helper of their own: blocking and blocked-by,
//! graveyard triggers, batched subjects and whose step.

use super::super::filters::{Kind, zone_name};
use super::super::words::{self, ordinal, step_name, with_article};
use super::Ctx;
use crate::continuous::Duration;
use crate::effect::{Amount, Comparison, Condition, Objects, Players, Span, Tally};
use crate::ids::{TurnStep, Zone, ZoneSet};
use crate::trigger::{Subject, Trigger, TriggerEvent};

mod transforms;
mod zones;

pub(super) use transforms::named_before_the_verb;

impl Ctx {
    /// "Whenever you play a land" ([`TriggerEvent::PlaysLand`]).
    pub(super) fn plays_land_text(&mut self, trigger: &Trigger, play: &str) -> String {
        // "When you play another land" is City of Traitors' wording, whose ability
        // sacrifices it; the others say "whenever".
        let (word, land) = match trigger.subject {
            Subject::Another(crate::Filter::Any) => ("when", "another land".to_owned()),
            Subject::Another(filter) => {
                let noun = self.noun(filter, Kind::Permanent).singular(Kind::Permanent);
                ("when", format!("another {noun}"))
            }
            Subject::A(crate::Filter::Any)
            | Subject::This
            | Subject::AttachedTo
            | Subject::Carried(_)
            | Subject::AttackingYouOrYourPlaneswalkers
            | Subject::ThisOr(_) => ("whenever", "a land".to_owned()),
            Subject::A(filter) => (
                "whenever",
                self.noun(filter, Kind::Permanent)
                    .indefinite(Kind::Permanent),
            ),
        };
        format!("{word} {play} {land}")
    }

    /// "Whenever a player puts a permanent onto the battlefield"
    /// ([`TriggerEvent::PutOntoBattlefieldBy`]).
    pub(super) fn puts_onto_battlefield_text(&mut self, trigger: &Trigger, put: &str) -> String {
        let permanent = match trigger.subject {
            Subject::A(filter) if filter != crate::Filter::Any => self
                .noun(filter, Kind::Permanent)
                .indefinite(Kind::Permanent),
            _ => "a permanent".to_owned(),
        };
        format!("whenever {put} {permanent} onto the battlefield")
    }

    /// Two events of one subject said with "or" between their verbs.
    pub(in crate::render) fn either_of_two_verbs(&mut self, trigger: &Trigger) -> Option<String> {
        self.gains_or_loses_life(trigger)
            .or_else(|| self.loses_control(trigger))
            .or_else(|| self.whenever_attacks_or_blocks(trigger))
            .or_else(|| self.whenever_one_subject(trigger))
    }

    /// "Whenever you gain or lose life": the two life events of one player, in either order.
    fn gains_or_loses_life(&mut self, trigger: &Trigger) -> Option<String> {
        let mut events = trigger.events();
        let (first, second) = (events.next()?, events.next()?);
        let both = matches!(
            (first.event, second.event),
            (TriggerEvent::GainsLife, TriggerEvent::LosesLife)
                | (TriggerEvent::LosesLife, TriggerEvent::GainsLife)
        );
        if !both || first.whose != second.whose || events.next().is_some() {
            return None;
        }
        let (who, third) = self.trigger_player(first.whose);
        let verbs = if third {
            "gains or loses"
        } else {
            "gain or lose"
        };
        Some(format!("whenever {who} {verbs} life"))
    }

    /// "Whenever one or more creatures you control fight or become blocked" and "whenever a
    /// noncreature artifact is sacrificed or destroyed": the subject, and a verb they share, are
    /// said once.
    fn whenever_one_subject(&mut self, trigger: &Trigger) -> Option<String> {
        let mut events = trigger.events();
        let (first, second) = (events.next()?, events.next()?);
        if events.next().is_some() {
            return None;
        }
        let (ends, end, joined) = match (first.event, second.event) {
            (TriggerEvent::Fights, TriggerEvent::BecomesBlocked { by: None })
                if first.batched && second.batched =>
            {
                (" fight", " become blocked", "fight or become blocked")
            }
            // "When this creature phases out or leaves the battlefield".
            (TriggerEvent::PhasesOut, TriggerEvent::Leaves)
                if !first.batched && !second.batched =>
            {
                (
                    " phases out",
                    " leaves the battlefield",
                    "phases out or leaves the battlefield",
                )
            }
            (TriggerEvent::Sacrifices, TriggerEvent::Destroyed)
                if first.whose == Players::EachPlayer
                    && matches!((first.subject, second.subject),
                        (Subject::A(one), Subject::A(other)) if one == other) =>
            {
                let said = self.trigger_text(second);
                let subject = said.strip_suffix(" is destroyed")?;
                return Some(format!("{subject} is sacrificed or destroyed"));
            }
            _ => return None,
        };
        let (one, other) = (self.trigger_text(first), self.trigger_text(second));
        let subject = one.strip_suffix(ends)?;
        (Some(subject) == other.strip_suffix(end)).then(|| format!("{subject} {joined}"))
    }

    /// "Whenever a creature you control attacks or blocks": the two events of one subject.
    fn whenever_attacks_or_blocks(&mut self, trigger: &Trigger) -> Option<String> {
        let mut events = trigger.events();
        let (first, second) = (events.next()?, events.next()?);
        if first.event != TriggerEvent::Attacks
            || second.event != (TriggerEvent::Blocks { what: None })
            || events.next().is_some()
        {
            return None;
        }
        let (attacks, blocks) = (self.trigger_text(first), self.trigger_text(second));
        (attacks.strip_suffix(" attacks")? == blocks.strip_suffix(" blocks")?)
            .then(|| format!("{attacks} or blocks"))
    }

    /// "Whenever one or more opponents each lose exactly 1 life"
    /// ([`TriggerEvent::LosesExactLife`]).
    pub(super) fn loses_exact_life_text(&mut self, trigger: &Trigger, n: u8) -> String {
        let who = match trigger.whose {
            Players::EachOpponent => "one or more opponents each".to_owned(),
            Players::EachPlayer => "one or more players each".to_owned(),
            other => self.trigger_player(other).0,
        };
        format!("whenever {who} lose exactly {n} life")
    }

    /// `who` "casts or copies a spell". A number is of the casts alone: "casts a spell other than
    /// the first spell they cast each turn or copies a spell".
    pub(in crate::render) fn cast_or_copy_text(
        &mut self,
        trigger: &Trigger,
        who: &str,
        third: bool,
    ) -> String {
        let (cast, copy) = [("cast", "copy"), ("casts", "copies")][usize::from(third)];
        if trigger.cast_number.is_none() {
            return self.cast_trigger_text(trigger, &format!("{who} {cast} or {copy}"), None);
        }
        let casts = self.cast_trigger_text(trigger, &format!("{who} {cast}"), None);
        let spell = if let Subject::A(filter) = trigger.subject {
            self.noun(filter, Kind::Spell).indefinite(Kind::Spell)
        } else {
            "a spell".to_owned()
        };
        format!("{casts} or {copy} {spell}")
    }

    /// A player casts a spell, optionally specifying its previous zone.
    pub(in crate::render) fn cast_trigger_text(
        &mut self,
        trigger: &Trigger,
        cast: &str,
        from: Option<Zone>,
    ) -> String {
        use crate::trigger::CastNumber;

        if let Some(number) = trigger.cast_number {
            return match number {
                CastNumber::InTurn(n) => {
                    format!("whenever the {} spell of a turn is cast", ordinal(n))
                }
                CastNumber::ByCaster(n) => {
                    let whose = if trigger.whose == Players::You {
                        "your"
                    } else {
                        "their"
                    };
                    format!("whenever {cast} {whose} {} spell each turn", ordinal(n))
                }
                CastNumber::ByCasterPaidFrom(n, subtype) => {
                    let whose = if trigger.whose == Players::You {
                        "your"
                    } else {
                        "their"
                    };
                    format!(
                        "whenever {cast} {whose} {} spell each turn that mana from {} was spent to cast",
                        ordinal(n),
                        with_article(subtype.name()),
                    )
                }
                CastNumber::InTurnMatching(n) => format!(
                    "whenever the {} {} of a turn is cast",
                    ordinal(n),
                    self.counted_spell(trigger)
                ),
                CastNumber::ByCasterMatching(n) => {
                    let whose = if trigger.whose == Players::You {
                        "your"
                    } else {
                        "their"
                    };
                    let spell = self.counted_spell(trigger);
                    format!("whenever {cast} {whose} {} {spell} each turn", ordinal(n))
                }
                CastNumber::ByCasterMatchingAtLeast(n) => {
                    let player = if trigger.whose == Players::You {
                        "you cast"
                    } else {
                        "that player casts"
                    };
                    let spell = self.counted_spell(trigger);
                    let earlier = match n {
                        0..=2 => format!("first {spell}"),
                        _ => format!("first {} {spell}s", crate::render::words::number(n - 1)),
                    };
                    format!(
                        "whenever {cast} {} other than the {earlier} {player} each turn",
                        with_article(&spell)
                    )
                }
                CastNumber::ByCasterAtLeast(n) => {
                    let they = ["they", "you"][usize::from(trigger.whose == Players::You)];
                    let earlier = match n {
                        0..=2 => "first spell".to_owned(),
                        _ => format!("first {} spells", crate::render::words::number(n - 1)),
                    };
                    format!(
                        "whenever {cast} a spell other than the {earlier} {they} cast each turn"
                    )
                }
            };
        }

        let spell = match trigger.subject {
            // Ancient Cornucopia's "Whenever you cast a spell that's one or more colors".
            Subject::A(crate::Filter::Colored) => {
                format!(
                    "a spell that's {}",
                    super::super::protection::ONE_OR_MORE_COLORS
                )
            }
            // "Whenever you cast your commander".
            Subject::A(crate::Filter::All(
                [
                    crate::Filter::Commander,
                    crate::Filter::Owned(crate::Players::You),
                ],
            )) if trigger.whose == Players::You => "your commander".to_owned(),
            Subject::A(crate::Filter::Chosen(crate::ChosenKind::CardName)) => {
                "a spell with the chosen name".to_owned()
            }
            Subject::A(filter) => self.noun(filter, Kind::Spell).indefinite(Kind::Spell),
            Subject::Another(filter) => {
                format!(
                    "another {}",
                    self.noun(filter, Kind::Spell).singular(Kind::Spell)
                )
            }
            // Only the player who casts a spell controls its cast trigger, so Oracle text says
            // "When you cast this spell".
            Subject::This if from.is_none() => return "when you cast this spell".to_owned(),
            Subject::This => self.this.clone(),
            Subject::AttachedTo => self.attached_to(),
            Subject::AttackingYouOrYourPlaneswalkers | Subject::Carried(_) | Subject::ThisOr(_) => {
                unreachable!("the card table refuses this subject for a cast trigger")
            }
        };
        let spell = if trigger.chosen_type {
            format!("{spell} of that type")
        } else {
            spell
        };
        let (when, cast, suffix) = if trigger.this_turn {
            (
                "when",
                cast.replacen(" cast", " next cast", 1),
                " this turn",
            )
        } else {
            ("whenever", cast.to_owned(), "")
        };
        if let Some(zone) = from {
            let name = zone_name(zone);
            // "From your graveyard" for your own spells, but "from exile".
            // A card in your graveyard is one you own, so "a spell from your graveyard" says
            // both (CR 404.1). A trigger that doesn't ask who owns the card also hears you cast
            // one from an opponent's graveyard, so its words are "from a graveyard".
            let yours = zone == Zone::Graveyard
                && trigger.whose == Players::You
                && spell.contains(" you own");
            let spell = if yours {
                spell.replacen(" you own", "", 1)
            } else {
                spell
            };
            if zone == Zone::Hand || yours {
                let whose = if trigger.whose == Players::You {
                    "your"
                } else {
                    "their"
                };
                format!("{when} {cast} {spell} from {whose} {name}{suffix}")
            } else if zone == Zone::Graveyard {
                format!("{when} {cast} {spell} from a {name}{suffix}")
            } else {
                format!("{when} {cast} {spell} from {name}{suffix}")
            }
        } else {
            format!("{when} {cast} {spell}{suffix}")
        }
    }

    /// "Becomes the target of a spell or ability an opponent controls", or "of a backup
    /// ability" ([CR 702.165](https://yawgatog.com/resources/magic-rules/#R702165)).
    pub(super) fn becomes_target(&mut self, trigger: &Trigger) -> String {
        let what = match trigger.event {
            TriggerEvent::BecomesTargetOfBackupAbility => "a backup ability".to_owned(),
            TriggerEvent::PlayerOrPermanentBecomesTargetOfAbility => "an ability".to_owned(),
            TriggerEvent::AbilityTargetingOnly => "an ability that targets only it".to_owned(),
            TriggerEvent::BecomesTargetOfAbilityOf(filter) => {
                let source = self
                    .noun(*filter, Kind::Permanent)
                    .indefinite(Kind::Permanent);
                format!("an ability of {source}")
            }
            TriggerEvent::BecomesTargetOfSpellOf(filter)
            | TriggerEvent::BecomesTargetOfSpellPermanentOf(filter) => {
                self.noun(*filter, Kind::Spell).indefinite(Kind::Spell)
            }
            event if event.targets_with_either() => "a spell or ability".to_owned(),
            _ => "a spell".to_owned(),
        };
        let mut verb = format!("becomes the target of {what}");
        if trigger.whose == Players::EachOpponent {
            verb.push_str(" an opponent controls");
        } else if trigger.whose == Players::You {
            verb.push_str(" you control");
        }
        verb
    }

    /// "Whenever a permanent you control transforms or a permanent you control enters
    /// transformed": one ability with those two events.
    pub(in crate::render) fn transforms_or_enters_transformed(
        &mut self,
        trigger: &Trigger,
    ) -> Option<String> {
        let mut events = trigger.events();
        let (first, second) = (events.next()?, events.next()?);
        if first.event != TriggerEvent::Transforms
            || second.event != TriggerEvent::EntersTransformed
            || events.next().is_some()
        {
            return None;
        }
        let transforms = self.trigger_text(first);
        let enters = self.trigger_text(second);
        let enters = enters.strip_prefix("whenever ").unwrap_or(&enters);
        Some(format!("{transforms} or {enters}"))
    }

    /// "Whenever this creature enters or becomes the target of an Aura spell" and "whenever this
    /// Aura enters or enchanted creature becomes the target of an Aura spell": one ability with
    /// those two events.
    pub(in crate::render) fn enters_or_becomes_target(
        &mut self,
        trigger: &Trigger,
    ) -> Option<String> {
        let mut events = trigger.events();
        let (first, second) = (events.next()?, events.next()?);
        if first.event != TriggerEvent::Enters
            || !matches!(first.subject, Subject::This)
            || !matches!(second.event, TriggerEvent::BecomesTargetOfSpellOf(_))
            || events.next().is_some()
        {
            return None;
        }
        let targeted = self.trigger_text(second);
        let mut targeted = targeted.strip_prefix("whenever ").unwrap_or(&targeted);
        if matches!(second.subject, Subject::This) {
            targeted = (targeted.strip_prefix(&self.this)).map_or(targeted, str::trim_start);
        }
        Some(format!("whenever {} enters or {targeted}", self.this))
    }

    /// "becomes blocked", or "becomes blocked by a non-Wall creature" with the filter the
    /// opposing creature must pass.
    pub(super) fn blocked_by(&mut self, verb: &str, by: Option<&crate::Filter>) -> String {
        match by {
            None => verb.to_owned(),
            Some(filter) => {
                let creature = self
                    .noun(*filter, Kind::Permanent)
                    .indefinite(Kind::Permanent);
                format!("{verb} by {creature}")
            }
        }
    }

    /// "At the beginning of your upkeep", "at the beginning of combat on your turn", "at the end
    /// of combat on your turn": a trigger on a step.
    pub(super) fn step_text(&mut self, trigger: &Trigger, step: TurnStep) -> String {
        // "At the beginning of each combat this turn", of a delayed ability that lasts the turn.
        if trigger.until == Some(Duration::EndOfTurn) && trigger.whose == Players::EachPlayer {
            return format!("at the beginning of each {} this turn", step_name(step));
        }
        if trigger.until == Some(Duration::Indefinite) && trigger.whose == Players::You {
            return format!(
                "at the beginning of each of your {}s for the rest of the game",
                step_name(step)
            );
        }
        // Every such step of one player while it lasts, about the one card.
        if trigger.until == Some(Duration::WhileAnyCarriedExiled)
            && trigger.whose == Players::ThatPlayer
        {
            return format!(
                "at the beginning of each of that player's {}s, if that card is exiled",
                step_name(step)
            );
        }
        // Every such step while it lasts, not the next one alone.
        if trigger.until == Some(Duration::WhileAnyCarriedExiled) {
            return format!(
                "for as long as any of those cards remain exiled, at the beginning of each \
                 player's {}",
                step_name(step)
            );
        }
        let yours = trigger.whose == Players::You
            && !trigger.delayed
            && !trigger.next_turn
            && !trigger.exact_turn;
        if step == TurnStep::BeginningOfCombat
            && trigger.whose == Players::Enchanted
            && !trigger.delayed
        {
            let whose = self.player(Players::Enchanted);
            return format!("at the beginning of combat on {whose}'s turn");
        }
        if step == TurnStep::BeginningOfCombat
            && let Some(combat) = words::combat_trigger(trigger)
        {
            return combat.to_owned();
        }
        if yours && step == TurnStep::PostcombatMain {
            return "at the beginning of each of your postcombat main phases".to_owned();
        }
        if step == TurnStep::EndOfCombat {
            if yours {
                return "at the end of combat on your turn".to_owned();
            }
            if trigger.this_turn {
                return "at this turn's next end of combat".to_owned();
            }
            // "Destroy that creature at end of combat": the next end of combat step, which Oracle
            // text words without "the beginning of" or "step".
            // An ability that triggers at every end of combat is worded the same (Greater
            // Werewolf, Kjeldoran Frostbeast).
            if trigger.whose == Players::EachPlayer {
                return "at end of combat".to_owned();
            }
        }
        format!(
            "at the beginning of {}",
            self.whose_step(trigger, step_name(step))
        )
    }

    /// "blocks a creature with flying": the filter an attacker it blocks must pass.
    pub(super) fn blocks_what(&mut self, what: &crate::Filter) -> String {
        let creature = self
            .noun(*what, Kind::Permanent)
            .indefinite(Kind::Permanent);
        format!("blocks {creature}")
    }

    /// "Exploits a nontoken creature" ([`TriggerEvent::ExploitsMatching`]).
    pub(super) fn exploits_what(&mut self, what: &crate::Filter) -> String {
        let creature = self
            .noun(*what, Kind::Permanent)
            .indefinite(Kind::Permanent);
        format!("exploits {creature}")
    }

    /// "Whenever an opponent gains control of a permanent from you", or with any player gaining
    /// it, "when you lose control of that Equipment this turn"
    /// ([`Trigger::control_changes`]).
    pub(super) fn control_changes_text(&mut self, trigger: &Trigger, from: Players) -> String {
        let kind = Kind::Permanent;
        let (word, what) = match trigger.subject {
            Subject::Carried(filter) => (
                "when",
                format!("that {}", self.noun(filter, kind).singular(kind)),
            ),
            Subject::Another(filter) => (
                "whenever",
                format!("another {}", self.noun(filter, kind).singular(kind)),
            ),
            Subject::A(filter) => ("whenever", self.noun(filter, kind).indefinite(kind)),
            Subject::AttachedTo => ("whenever", self.attached_to()),
            Subject::This | Subject::ThisOr(_) | Subject::AttackingYouOrYourPlaneswalkers => {
                ("when", self.this.clone())
            }
        };
        let this_turn = if trigger.this_turn { " this turn" } else { "" };
        if trigger.whose == Players::EachPlayer {
            let (who, third) = self.trigger_player(from);
            let lose = if third { "loses" } else { "lose" };
            return format!("{word} {who} {lose} control of {what}{this_turn}");
        }
        let (who, third) = self.trigger_player(trigger.whose);
        let gain = if third { "gains" } else { "gain" };
        let from = if trigger.whose == Players::You && from == Players::EachOpponent {
            // "When you gain control" of it from any of the others.
            " from another player".to_owned()
        } else if from == Players::EachPlayer {
            String::new()
        } else {
            format!(" from {}", self.trigger_player(from).0)
        };
        format!("{word} {who} {gain} control of {what}{from}{this_turn}")
    }

    /// Whose step it is: "your upkeep", "each opponent's upkeep", "each end step", and for
    /// a delayed trigger "the next end step", "your next main phase" or "that turn's end step"
    /// (CR 603.7).
    pub(in crate::render) fn whose_step(&mut self, trigger: &Trigger, step: &str) -> String {
        if trigger.that_phase {
            return format!("that {step}");
        }
        if trigger.exact_turn {
            return format!("that turn's {step}");
        }
        if trigger.next_turn && trigger.whose == Players::You {
            return format!("the {step} on your next turn");
        }
        if trigger.next_turn {
            return format!("the next turn's {step}");
        }
        match (trigger.whose, trigger.delayed) {
            (Players::You, true) => format!("your next {step}"),
            (Players::EachPlayer, true) => format!("the next {step}"),
            // "Return that card ... under its owner's control at the beginning of that player's
            // next end step."
            (Players::OwnerOf(Objects::Carried), true) => format!("that player's next {step}"),
            (other, true) => format!("{} next {step}", self.possessive(other)),
            (Players::You, false) => format!("your {step}"),
            (Players::EachOpponent, false) => format!("each opponent's {step}"),
            (Players::EachPlayer, false) => format!("each {step}"),
            // "The upkeep of enchanted creature's controller", never two possessives.
            (other @ Players::ControllerOf(Objects::AttachedTo), false) => {
                format!("the {step} of {}", self.player(other))
            }
            (other, false) => format!("{} {step}", self.possessive(other)),
        }
    }
}

impl Ctx {
    /// When a triggered ability triggers: "when this creature enters", "whenever you cast a
    /// noncreature spell", "at the beginning of your upkeep"
    /// ([CR 603.2](https://yawgatog.com/resources/magic-rules/#R6032)).
    pub(in crate::render) fn trigger_text(&mut self, trigger: &Trigger) -> String {
        let text = self
            .you_and_or_becomes_target(trigger)
            .unwrap_or_else(|| self.event_text(trigger));
        // "Whenever one or more lands enter under an opponent's control without being played."
        if trigger.event == TriggerEvent::EntersUnplayed && trigger.batched {
            return text.replacen(
                " your opponents control enter",
                " enter under an opponent's control",
                1,
            );
        }
        let ends_with_turn = super::acting::says_this_turn(trigger.event);
        let attacks = matches!(trigger.event, TriggerEvent::PlayerAttacks(_));
        // A delayed attack trigger that happens once: "when you next attack this turn".
        if attacks && trigger.delayed && trigger.until.is_none() {
            let text =
                text.replacen("whenever ", "when ", 1)
                    .replacen(" attack", " next attack", 1);
            let duration = if trigger.this_turn { " this turn" } else { "" };
            return format!("{text}{duration}");
        }
        // "When you next activate an exhaust ability that isn't a mana ability this turn".
        if matches!(trigger.event, TriggerEvent::Acts(_))
            && trigger.delayed
            && trigger.until.is_none()
        {
            let text = text.replacen("whenever you ", "when you next ", 1);
            let duration = if trigger.this_turn { " this turn" } else { "" };
            return format!("{text}{duration}");
        }
        // "When this artifact leaves the battlefield this turn", once.
        // So is "when that creature becomes blocked this turn".
        if trigger.this_turn
            && matches!(
                trigger.event,
                TriggerEvent::Leaves | TriggerEvent::BecomesBlocked { by: None }
            )
        {
            return format!("{text} this turn");
        }
        // One that lasts the turn: "whenever you cast a noncreature spell this turn".
        if ends_with_turn && trigger.until == Some(Duration::EndOfTurn) {
            return format!("{text} this turn");
        }
        text
    }

    /// The intervening condition of `trigger`, in words. A spell's trigger about itself counts
    /// that spell too: two or more spells cast this turn are "another spell".
    pub(super) fn intervening_condition(
        &mut self,
        trigger: &Trigger,
        condition: Condition,
    ) -> String {
        if trigger.event == TriggerEvent::Casts
            && matches!(trigger.subject, Subject::This)
            && condition == ANOTHER_SPELL_BESIDE_THIS
        {
            return "you've cast another spell this turn".to_owned();
        }
        self.condition(condition)
    }

    /// What a trigger about another object dying says when it works in the graveyard alone.
    pub(super) fn while_buried(&self, trigger: &Trigger) -> &'static str {
        let graveyard_alone = self.ability.is_some_and(|ability| {
            ability.zones().includes(ZoneSet::GRAVEYARD)
                && !ability.zones().contains(Zone::Battlefield)
        });
        if graveyard_alone
            && trigger.event == TriggerEvent::Dies
            && matches!(trigger.subject, Subject::A(_) | Subject::Another(_))
        {
            " while this card is in your graveyard"
        } else {
            ""
        }
    }
}

/// Your second spell of the turn or a later one, on your own turn.
pub(in crate::render) const LATER_SPELL_ON_YOUR_TURN: Condition = Condition::All(&[
    Condition::TurnOf(Players::You),
    Condition::Compare(
        Amount::Tally(Players::You, Tally::SpellsCast, Span::ThisTurn),
        Comparison::AtLeast,
        Amount::Fixed(2),
    ),
]);

/// Two or more spells cast this turn, as a spell asks it once it has been cast.
const ANOTHER_SPELL_BESIDE_THIS: Condition = Condition::Compare(
    Amount::Tally(Players::You, Tally::SpellsCast, Span::ThisTurn),
    Comparison::AtLeast,
    Amount::Fixed(2),
);

/// "Whenever you cast a spell during your turn other than your first spell that turn" and "whenever
/// you cast your first spell during each of your turns", from `lead`, which says the rest of the
/// trigger, and the `condition` on it.
pub(super) fn cast_on_your_turn(lead: &str, condition: Condition) -> Option<String> {
    if condition == LATER_SPELL_ON_YOUR_TURN {
        return Some(format!(
            "{lead} during your turn other than your first spell that turn"
        ));
    }
    let numbered = lead.strip_suffix(" each turn")?;
    (condition == Condition::TurnOf(Players::You))
        .then(|| format!("{numbered} during each of your turns"))
}
