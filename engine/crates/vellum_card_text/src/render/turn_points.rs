//! When in a turn an ability may be activated or a spell may be cast.

use super::Ctx;
use super::filters::Kind;
use super::words::{number, step_name, step_noun};
use crate::ability::Behavior;
use crate::effect::{Amount, Comparison, Condition, Effect, Objects, Players, TurnPoint};
use crate::{Ability, Filter, TurnPhase, TurnStep, Zone};

/// The casting restriction on this face, for the oracle exporters.
pub fn render_cast_condition(face: &'static crate::Face, name: &str) -> Option<String> {
    face.cast_condition
        .map(|condition| Ctx::of_face(face, name).cast_restriction(*condition))
}

/// The permission to cast this face as though it had flash, for the oracle exporters.
pub fn render_flash_permission(face: &'static crate::Face, name: &str) -> Option<String> {
    face.flash_if
        .map(|condition| Ctx::of_face(face, name).flash_permission(*condition))
}

/// Whether `condition` is the part of a turn after its combat phase: the postcombat main phase or
/// the ending phase.
fn is_after_combat(condition: Condition) -> bool {
    let point = |part: &Condition, at| matches!(part, Condition::During { turn: None, point } if *point == at);
    matches!(condition, Condition::Any([main, ending])
        if point(main, TurnPoint::Step(TurnStep::PostcombatMain))
            && point(ending, TurnPoint::Phase(TurnPhase::Ending)))
}

impl Ctx {
    /// "If there are three or more Lesson cards in your graveyard, you may cast this spell as
    /// though it had flash." ([`crate::Face::flash_if`]).
    pub(super) fn flash_permission(&mut self, condition: Condition) -> String {
        // "... if it targets a permanent you control."
        let condition =
            if let Condition::Is(Objects::This, Filter::Targets { what, only }) = condition {
                format!("it targets {}", self.targeted_by_spell(*what, only))
            } else {
                self.condition(condition)
            };
        format!("If {condition}, you may cast this spell as though it had flash.")
    }

    /// The restriction printed before a spell's instructions. A turn point follows
    /// "only" directly. A separate condition has its own "only if".
    pub(super) fn cast_restriction(&mut self, condition: Condition) -> String {
        if condition == Condition::NOT_IN_YOUR_FIRST_THREE_TURNS {
            return format!(
                "You can't cast {} during your first, second, or third turns of the game.",
                self.name
            );
        }
        if condition == Condition::Not(&Condition::PlayedLandThisTurn) {
            return format!(
                "You can't cast {} if you've played a land this turn.",
                self.name
            );
        }
        let phrase = if is_after_combat(condition) {
            "after combat".to_owned()
        } else if condition == Condition::TurnOf(Players::EachOpponent) {
            "during an opponent's turn".to_owned()
        } else if let Some(when) = self.turn_point(condition) {
            when
        } else if let Condition::All(parts) = condition {
            parts
                .iter()
                .map(|&part| self.cast_clause(part))
                .collect::<Vec<_>>()
                .join(" and only ")
        } else {
            self.cast_clause(condition)
        };
        format!("Cast this spell only {phrase}.")
    }

    /// "You've cast another spell named [this spell's name] this game", or that it isn't so.
    pub(super) fn cast_another_of_this_name(&self, held: bool) -> String {
        let have = if held { "you've" } else { "you haven't" };
        format!("{have} cast another spell named {} this game", self.name)
    }

    /// "You have begun three or fewer turns of the game", or that it isn't so.
    pub(super) fn cycled_this_name(&self, n: u8, held: bool) -> String {
        let name = &self.name;
        let have = if held { "you've" } else { "you haven't" };
        let n = number(n);
        format!("{have} cycled a card named {name} {n} or more times this game")
    }

    pub(super) fn turns_begun(
        &mut self,
        players: Players,
        comparison: Comparison,
        n: u8,
        positive: bool,
    ) -> String {
        let who = self.player(players);
        let verb = match (players == Players::You, positive) {
            (true, true) => "have",
            (true, false) => "haven't",
            (false, true) => "has",
            (false, false) => "hasn't",
        };
        let turns = match comparison {
            Comparison::AtLeast => format!("{n} or more"),
            Comparison::AtMost => format!("{n} or fewer"),
            Comparison::Equal => format!("exactly {n}"),
            Comparison::MoreThan => format!("more than {n}"),
            Comparison::LessThan => format!("fewer than {n}"),
            Comparison::Prime => "a prime number of".to_owned(),
        };
        format!("{who} {verb} begun {turns} turns of the game")
    }

    fn cast_clause(&mut self, condition: Condition) -> String {
        if condition == Condition::CAST_ANOTHER_SPELL_THIS_TURN {
            "if you've cast another spell this turn".to_owned()
        } else if let Some(when) = self.turn_point(condition) {
            when
        } else {
            format!("if {}", self.condition(condition))
        }
    }

    pub(super) fn been_attacked(&mut self, players: Players, negative: bool) -> String {
        let subject = match (players == Players::You, negative) {
            (true, false) => "you've".to_owned(),
            (true, true) => "you haven't".to_owned(),
            (false, false) => format!("{} has", self.player(players)),
            (false, true) => format!("{} hasn't", self.player(players)),
        };
        format!("{subject} been attacked this step")
    }

    /// "You're the defending player" ([`crate::Condition::IsPlayer`]).
    pub(super) fn is_player(&mut self, who: Players, among: Players, holds: bool) -> String {
        let subject = match (who == Players::You, holds) {
            (true, true) => "you're".to_owned(),
            (true, false) => "you aren't".to_owned(),
            (false, true) => format!("{} is", self.player(who)),
            (false, false) => format!("{} isn't", self.player(who)),
        };
        if among == Players::EachOpponent {
            return format!("{subject} an opponent");
        }
        let article = if among == Players::DefendingPlayer {
            "the "
        } else {
            ""
        };
        format!("{subject} {article}{}", self.player(among))
    }

    /// "They didn't attack you that turn", in a delayed ability of a turn to come, and otherwise
    /// "an opponent attacked you this turn" ([`crate::Condition::AttackedPlayerThisTurn`]).
    pub(super) fn attacked_player(
        &mut self,
        attacker: Players,
        defender: Players,
        holds: bool,
    ) -> String {
        let who = if attacker == Players::ThatPlayer {
            "they".to_owned()
        } else {
            self.player(attacker)
        };
        let whom = self.player(defender);
        let verb = if holds { "attacked" } else { "didn't attack" };
        let turn = if self.trigger.is_some_and(|trigger| trigger.delayed) {
            "that turn"
        } else {
            "this turn"
        };
        format!("{who} {verb} {whom} {turn}")
    }

    /// "They were attacked this turn by an Assassin you controlled"
    /// ([`crate::Condition::AttackedPlayerThisTurnWith`]).
    pub(super) fn attacked_player_with(
        &mut self,
        attacker: Players,
        filter: Filter,
        defender: Players,
        holds: bool,
    ) -> String {
        let (whom, plural) = match defender {
            Players::ThatPlayer => ("they".to_owned(), true),
            Players::You => ("you".to_owned(), true),
            Players::EachOpponent => ("an opponent".to_owned(), false),
            Players::EachPlayer => ("a player".to_owned(), false),
            _ => (self.player(defender), false),
        };
        let were = match (plural, holds) {
            (true, true) => "were",
            (true, false) => "weren't",
            (false, true) => "was",
            (false, false) => "wasn't",
        };
        let creature = self
            .noun(filter, Kind::Permanent)
            .indefinite(Kind::Permanent);
        let who = match attacker {
            Players::EachOpponent => "an opponent".to_owned(),
            Players::EachPlayer => "a player".to_owned(),
            _ => self.player(attacker),
        };
        format!("{whom} {were} attacked this turn by {creature} {who} controlled")
    }

    /// "You've done all four this turn", of the four ways of bending the ability named before
    /// ([`crate::Condition::BentAll`]).
    pub(super) fn done_all_four(&mut self, players: Players, holds: bool) -> String {
        let subject = match (players == Players::You, holds) {
            (true, true) => "you've".to_owned(),
            (true, false) => "you haven't".to_owned(),
            (false, true) => format!("{} has", self.player(players)),
            (false, false) => format!("{} hasn't", self.player(players)),
        };
        format!("{subject} done all four this turn")
    }

    /// "A permanent entered the battlefield face down under your control this turn or you turned a
    /// permanent face up this turn" ([`crate::Condition::FaceDownPlay`]).
    pub(super) fn face_down_play(&mut self, players: Players, holds: bool) -> String {
        let (whose, who) = (self.possessive(players), self.player(players));
        if holds {
            format!(
                "a permanent entered the battlefield face down under {whose} control this turn or \
                 {who} turned a permanent face up this turn"
            )
        } else {
            format!(
                "no permanent entered the battlefield face down under {whose} control this turn \
                 and {who} didn't turn a permanent face up this turn"
            )
        }
    }

    /// The phrase after "Activate only" of a condition that says only when in a turn, or none
    /// for any other condition:
    ///
    /// | Condition | Phrase |
    /// |---|---|
    /// | `During { Some(You), Step(Upkeep) }` | "during your upkeep" |
    /// | `During { Some(You), BeforeStep(DeclareAttackers) }` | "during your turn, before attackers are declared" |
    /// | `During { None, BeforeStep(DeclareAttackers) }` | "before attackers are declared" |
    /// | `During { None, Phase(Combat) }` | "during combat" |
    /// | `During { None, InPhaseBefore(DeclareBlockers) }` | "during combat before blockers are declared" |
    /// | `During { None, Step(Upkeep) }` | "during any upkeep step" |
    /// | `During { None, Step(DeclareAttackers) }` | "during the declare attackers step" |
    /// | `During { Some(EachOpponent), Step(Upkeep) }` | "during an opponent's upkeep" |
    /// | `During { Some(You), Step(End) }` | "during your end step" |
    /// | `During { Some(EachOpponent), BeforeStep(BeginningOfCombat) }` | "during an opponent's turn and only before combat" |
    /// | `During { Some(You), Phase(Main) }` | "during your main phase" |
    /// | `All[During { None, Phase(Combat) }, During { None, BeforeStep(DeclareBlockers) }]` | "during combat before blockers are declared" |
    /// | `During { None, AfterBlockersDeclared }` | "during combat after blockers are declared" |
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "every other condition is not a point in the turn"
    )]
    pub(super) fn turn_point(&mut self, condition: Condition) -> Option<String> {
        match condition {
            Condition::During {
                turn: Some(Players::EachOpponent),
                point: TurnPoint::BeforeStep(TurnStep::BeginningOfCombat),
            } => Some("during an opponent's turn and only before combat".to_owned()),
            Condition::During { turn, point } => Some(self.during(turn, point)),
            Condition::DeclareAttackersWithMultipleDefenders => Some(
                "during the declare attackers step and only if you're attacking two or more \
                 opponents"
                    .to_owned(),
            ),
            Condition::All(
                [
                    Condition::During {
                        turn: None,
                        point: TurnPoint::Phase(TurnPhase::Combat),
                    },
                    Condition::During {
                        turn: None,
                        point: before @ TurnPoint::BeforeStep(_),
                    },
                ],
            ) => Some(format!("during combat {}", self.during(None, *before))),
            // "Before combat or during combat before blockers are declared".
            Condition::Any(
                [
                    Condition::During {
                        turn: None,
                        point: TurnPoint::BeforeStep(TurnStep::BeginningOfCombat),
                    },
                    during @ Condition::During {
                        turn: None,
                        point: TurnPoint::InPhaseBefore(_),
                    },
                ],
            ) => {
                let during = self.turn_point(*during)?;
                Some(format!("before combat or {during}"))
            }
            _ => None,
        }
    }

    /// "A combat phase", or "your combat phase".
    pub(super) fn combat_phase(&mut self, turn: Option<Players>) -> String {
        let whose = turn.map_or_else(|| "a".to_owned(), |players| self.possessive(players));
        format!("{whose} combat phase")
    }

    /// "Whenever you cast an instant spell during your main phase": `lead`, the trigger event
    /// as said, followed by when in the turn it counts (`Ability::triggers_while`).
    pub(super) fn during_event(
        &mut self,
        ability: &Ability,
        condition: Condition,
        lead: &str,
    ) -> Option<String> {
        if !ability.condition_at_trigger_only() {
            return None;
        }
        // "Whenever you attack the player who has the initiative".
        if let Condition::AttackingDesignation(designation) = condition {
            let whom = super::conditions::holder_of(designation);
            return Some(format!("{lead} {whom}"));
        }
        // "Whenever a Mutant you control dies during your turn".
        if condition == Condition::TurnOf(Players::You) {
            return Some(format!("{lead} during your turn"));
        }
        // "Whenever you cast an instant or sorcery spell with a single target" (see CR 115.9a).
        if condition == Condition::HasSingleTarget(crate::Objects::TriggeredOn) {
            return Some(format!("{lead} with a single target"));
        }
        if condition == Condition::TurnOf(Players::EachOpponent) {
            // "Whenever you cast your first spell during each opponent's turn": a count kept
            // for each turn, taken only on the opponents' turns.
            return Some(match lead.strip_suffix(" each turn") {
                Some(counted) => format!("{counted} during each opponent's turn"),
                None => format!("{lead} during an opponent's turn"),
            });
        }
        if condition == Condition::TurnOf(Players::ThatPlayer) {
            return Some(match lead.strip_suffix(" each turn") {
                Some(counted) => format!("{counted} during each of their turns"),
                None => format!("{lead} during their turn"),
            });
        }
        if let Some(what) = self.controlled_on_their_turn(condition)
            && lead.contains("an opponent ")
        {
            let who = format!("an opponent who controls {what} ");
            let lead = lead.replacen("an opponent ", &who, 1);
            return Some(format!("{lead} during their turn"));
        }
        // "Whenever you attack with creatures with total power 12 or greater for the first time
        // each turn".
        if let Condition::AttackedWithTotalPower(Players::You, least) = condition {
            let first = " for the first time each turn";
            let (event, often) = lead
                .strip_suffix(first)
                .map_or((lead, ""), |event| (event, first));
            return Some(format!(
                "{event} with creatures with total power {least} or greater{often}"
            ));
        }
        self.turn_point(condition)
            .map(|when| format!("{lead} {when}"))
    }

    /// "An artifact named Wedding Ring", of a condition that the player of the event controls one
    /// and that it is their turn.
    fn controlled_on_their_turn(&mut self, condition: Condition) -> Option<String> {
        let Condition::All(
            &[
                Condition::Compare(
                    Amount::Count(&Objects::InZoneOf {
                        zone: Zone::Battlefield,
                        players: &Players::ThatPlayer,
                        filter,
                    }),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                Condition::TurnOf(Players::ThatPlayer),
            ],
        ) = condition
        else {
            return None;
        };
        Some(
            self.noun(filter, Kind::Permanent)
                .indefinite(Kind::Permanent),
        )
    }

    /// "During your upkeep", "during combat", "before attackers are declared".
    pub(super) fn during(&mut self, turn: Option<Players>, point: TurnPoint) -> String {
        let whose = turn.map(|players| self.turn_owner(players));
        match (whose, point) {
            (
                Some(whose),
                TurnPoint::Step(step @ (TurnStep::DeclareAttackers | TurnStep::DeclareBlockers)),
            ) if turn == Some(Players::EachOpponent) => {
                format!("during the {} on {whose} turn", step_noun(step))
            }
            (Some(whose), TurnPoint::Step(step)) => format!("during {whose} {}", own_step(step)),
            // Every turn has one.
            (None, TurnPoint::Step(TurnStep::Upkeep)) => "during any upkeep step".to_owned(),
            (None, TurnPoint::Step(step)) => format!("during the {}", step_noun(step)),
            (None, TurnPoint::Phase(TurnPhase::Combat)) => "during combat".to_owned(),
            (Some(whose), TurnPoint::Phase(TurnPhase::Combat)) => {
                format!("during combat on {whose} turn")
            }
            (Some(whose), TurnPoint::Phase(phase)) => {
                format!("during {whose} {} phase", phase_name(phase))
            }
            (None, TurnPoint::Phase(TurnPhase::Main)) => "during a main phase".to_owned(),
            (None, TurnPoint::Phase(phase)) => format!("during the {} phase", phase_name(phase)),
            (Some(whose), TurnPoint::BeforeStep(step)) => {
                format!("during {whose} turn, {}", before(step))
            }
            (None, TurnPoint::BeforeStep(step)) => before(step),
            // The first combat damage step of a combat is the first-strike one where there is
            // one (see CR 510.4), so what comes before it comes before all combat damage.
            (None, TurnPoint::InPhaseBefore(TurnStep::FirstStrikeDamage)) => {
                "before the combat damage step".to_owned()
            }
            (whose, TurnPoint::InPhaseBefore(step)) => {
                let turn = whose.map_or_else(String::new, |whose| format!(" on {whose} turn"));
                format!(
                    "during {}{turn} {}",
                    phase_name(TurnPhase::of(step)),
                    before(step)
                )
            }
            (Some(whose), TurnPoint::AfterStep(step)) if turn == Some(Players::EachOpponent) => {
                format!("during {whose} turn after their {}", step_noun(step))
            }
            (Some(whose), TurnPoint::AfterStep(step)) => {
                format!("during {whose} turn after the {}", step_noun(step))
            }
            (None, TurnPoint::AfterStep(step)) => format!("after the {}", step_noun(step)),
            (whose, TurnPoint::AfterBlockersDeclared) => {
                let turn = whose.map_or_else(String::new, |whose| format!(" on {whose} turn"));
                format!("during combat{turn} after blockers are declared")
            }
        }
    }

    /// "Your", "an opponent's": whose turn a [`Condition::During`] asks for.
    fn turn_owner(&mut self, players: Players) -> String {
        if players == Players::EachOpponent {
            "an opponent's".to_owned()
        } else {
            self.possessive(players)
        }
    }
}

/// A step after "during your": "upkeep", "end step", "declare attackers step".
fn own_step(step: TurnStep) -> &'static str {
    if step == TurnStep::BeginningOfCombat {
        step_noun(step)
    } else {
        step_name(step)
    }
}

/// "Before attackers are declared", "before blockers are declared", "before the end step".
#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "every other step is named by its noun"
)]
fn before(step: TurnStep) -> String {
    match step {
        TurnStep::DeclareAttackers => "before attackers are declared".to_owned(),
        TurnStep::DeclareBlockers => "before blockers are declared".to_owned(),
        other => format!("before the {}", step_noun(other)),
    }
}

/// Whether `ability` takes its own object away, so that it happens once and the card says
/// "the end step". A return that an intervening condition guards can fail to happen and
/// try again, and the card says "each end step" of it
/// ([CR 603.4](https://yawgatog.com/resources/magic-rules/#R6034): "If the ability triggers, it
/// checks the stated condition again as it resolves.").
pub(super) fn takes_itself_away_once(ability: &Ability) -> bool {
    match ability.body() {
        Behavior::Data(Effect::Sacrifice(Objects::This) | Effect::Transform(Objects::This)) => true,
        Behavior::Data(Effect::ReturnToHand(Objects::This)) => ability.condition().is_none(),
        _ => false,
    }
}

const fn phase_name(phase: TurnPhase) -> &'static str {
    match phase {
        TurnPhase::Beginning => "beginning",
        TurnPhase::Main => "main",
        TurnPhase::Combat => "combat",
        TurnPhase::Ending => "ending",
    }
}
