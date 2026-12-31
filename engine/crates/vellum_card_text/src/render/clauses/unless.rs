//! An instruction whose condition is a player's choice or a permanent they may lack: "unless
//! you attacked this turn", "you lose 2 life unless you control a Villain", "each player who
//! doesn't loses 3 life".

use super::super::Ctx;
use super::super::filters::Kind;
use super::subject_of;
use crate::CastingKind;
use crate::Purpose;
use crate::TriggerEvent;
use crate::continuous::{Duration, Governed, RuleChange, When};
use crate::effect::{Amount, Comparison, Condition, Effect, Objects, PaidAmount, Players};

/// The condition after "unless" where Oracle text says "[instruction] unless [condition]" for
/// an instruction done when `condition`, its negation, holds: "unless you attacked this turn",
/// and the life you lose "unless you control a Villain".
pub(super) fn unless(condition: Condition, then: &Effect) -> Option<&'static Condition> {
    let Condition::Not(inner) = condition else {
        return None;
    };
    // "Sacrifice this Aura unless a nonland permanent left the battlefield this turn or a spell
    // was warped this turn."
    if *inner == Condition::VOID && matches!(then, Effect::Sacrifice(Objects::This)) {
        return Some(inner);
    }
    // "Discard a card unless a permanent entered the battlefield face down under your control
    // this turn or you turned a permanent face up this turn."
    if matches!(inner, Condition::FaceDownPlay(_)) {
        return Some(inner);
    }
    // "Discard a card unless this creature's additional cost was paid", "... unless that land had
    // a nonbasic land type."
    if discards_unless_paid(inner, then) {
        return Some(inner);
    }
    match (inner, then) {
        // "~ deals 2 damage to that player unless one of their opponents was dealt damage this
        // turn."
        (
            Condition::Compare(
                Amount::Tally(
                    Players::EachOther(Players::ThatPlayer),
                    crate::Tally::DealtDamage,
                    crate::Span::ThisTurn,
                ),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            Effect::DealDamage { .. },
        )
        | (
            Condition::Compare(
                Amount::Tally(_, crate::Tally::AttackersDeclared, crate::Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            _,
        )
        | (
            Condition::Compare(
                Amount::Count(Objects::All { .. }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            Effect::LoseLife {
                player: Players::You,
                ..
            },
        )
        // "Sacrifice a permanent unless you gained life this turn."
        | (
            Condition::Compare(
                Amount::Tally(Players::You, crate::Tally::LifeGained, crate::Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            Effect::SacrificeChosen { .. },
        )
        // "Then discard a card unless five or more mana was spent to cast that spell."
        | (
            Condition::Compare(Amount::Paid(PaidAmount::ManaSpent(_)), Comparison::AtLeast, Amount::Fixed(_)),
            Effect::Discard { .. },
        ) => Some(inner),
        _ => None,
    }
}

/// Whether `then` is a discard that how a cost was paid prevents: an additional cost with no
/// keyword's name, or the kind of land returned.
fn discards_unless_paid(inner: &Condition, then: &Effect) -> bool {
    matches!(
        inner,
        Condition::Paid(CastingKind::Additional) | Condition::ReturnedLandHadNonbasicType
    ) && matches!(then, Effect::Discard { .. })
}

impl Ctx {
    /// Instructions that Oracle text says as one, tried after the other whole shapes.
    pub(super) fn said_together(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        self.return_then_if_another(effects)
            .or_else(|| self.unless_returning(effects))
            .or_else(|| self.attack_or_block_banned(effects))
            .or_else(|| self.joined_player_bans(effects))
            .or_else(|| self.joined_name_bans(effects))
            .or_else(|| self.joined_bans_of_two_turns(effects))
    }

    /// "Sacrifice it unless you return a land you control to its owner's hand": a choice of
    /// what to return, the return, and a penalty done only when nothing was returned
    /// ([CR 118.12a](https://yawgatog.com/resources/magic-rules/#R11812a)): "This means the
    /// same thing as '[A player may do something else]. If [that player doesn't], [do
    /// something].'"
    fn unless_returning(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            before @ ..,
            choice @ Effect::Choose {
                optional: true,
                prompt,
                ..
            },
            Effect::ReturnToHand(Objects::Those),
            Effect::If {
                condition: Condition::Not(Condition::Did),
                then,
                otherwise: None,
            },
        ] = effects
        else {
            return None;
        };
        if prompt.purpose != Purpose::ReturnToHandCost {
            return None;
        }
        let mut clauses = self.sequence(before);
        let mut penalty = self.effect(then);
        let chosen = self.effect(choice).join(" ");
        let chosen = chosen.split_once("may choose ")?.1;
        // "When this land enters, sacrifice it": the trigger has just named the permanent.
        if matches!(then, Effect::Sacrifice(Objects::This))
            && self
                .trigger
                .is_some_and(|trigger| trigger.event == TriggerEvent::Enters)
            && let Some(first) = penalty.first_mut()
        {
            *first = first.replacen(&self.this, "it", 1);
        }
        if !before.is_empty()
            && let Some(first) = penalty.first_mut()
        {
            first.insert_str(0, "then ");
        }
        let first = penalty.first_mut()?;
        *first = [
            first.as_str(),
            " unless you return ",
            chosen,
            " to its owner's hand",
        ]
        .concat();
        clauses.extend(penalty);
        Some(clauses)
    }

    /// "Target creature can't attack or block this turn", said of the two bans together.
    fn attack_or_block_banned(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::ChangeRule {
                rule:
                    RuleChange {
                        players,
                        what: Governed::Attack(attackers),
                        when: When::Never,
                    },
                duration,
            },
            Effect::ChangeRule {
                rule:
                    RuleChange {
                        what: Governed::Block(blockers),
                        when: When::Never,
                        ..
                    },
                duration: same,
            },
        ] = effects
        else {
            return None;
        };
        if attackers != blockers || duration != same {
            return None;
        }
        // "Each creature with mana value X can't attack or block this turn."
        if let Objects::All { filter, .. } = *attackers
            && *players == Players::You
            && *duration == Duration::EndOfTurn
            && filter.reads_amount().is_some()
        {
            let creature = self.noun(filter, Kind::Permanent).singular(Kind::Permanent);
            return Some(vec![format!(
                "each {creature} can't attack or block this turn"
            )]);
        }
        let both = RuleChange {
            players: *players,
            what: Governed::AttackOrBlock(*attackers),
            when: When::Never,
        };
        Some(self.change_rule(&both, *duration))
    }

    /// A conditional instruction that Oracle text says with "unless" or by who did not.
    pub(super) fn unless_forms(
        &mut self,
        condition: Condition,
        then: &Effect,
        otherwise: Option<&Effect>,
        previous: Option<&Effect>,
    ) -> Option<Vec<String>> {
        if let Some(clauses) = self.printed_instead(condition, then, otherwise) {
            return Some(clauses);
        }
        if otherwise.is_some() {
            return self
                .tapped_before_return(condition, then, otherwise)
                .or_else(|| self.unless_instead(condition, then, otherwise))
                .or_else(|| self.created_if_none(condition, then, otherwise));
        }
        self.done_unless(condition, then, previous)
            .or_else(|| self.each_player_who(condition, then, previous))
    }

    /// "[Instruction] unless [condition]", where [`unless`] says so, or where the negated
    /// condition has no words of its own: "Then discard a card unless there are seven or more
    /// cards in your graveyard."
    fn done_unless(
        &mut self,
        condition: Condition,
        then: &Effect,
        previous: Option<&Effect>,
    ) -> Option<Vec<String>> {
        let draws_first =
            matches!(previous, Some(Effect::Draw { .. })) && matches!(then, Effect::Discard { .. });
        let after_draw;
        let inner = if let Some(inner) = unless(condition, then) {
            after_draw = draws_first && discards_unless_paid(inner, then);
            inner
        } else {
            let Condition::Not(inner) = condition else {
                return None;
            };
            let mentioned = self.mentioned.clone();
            let negated = self.condition(condition);
            self.mentioned = mentioned;
            if !negated.starts_with("it's not true that ") {
                return None;
            }
            after_draw = draws_first;
            inner
        };
        let mut unless = self.condition(*inner);
        if let Condition::Compare(
            Amount::Paid(PaidAmount::ManaSpent(_)),
            Comparison::AtLeast,
            Amount::Fixed(least),
        ) = *inner
        {
            let least = super::super::words::number(least);
            unless = unless.replacen(&format!("at least {least}"), &format!("{least} or more"), 1);
        }
        let mut clauses = self.effect(then);
        if after_draw && let Some(first) = clauses.first_mut() {
            first.insert_str(0, "then ");
        }
        match clauses.first_mut() {
            Some(first) => {
                first.push_str(" unless ");
                first.push_str(&unless);
            }
            None => clauses.push(format!("unless {unless}")),
        }
        Some(clauses)
    }

    /// "Counter target spell unless its controller pays {2}. If [condition], counter that
    /// spell unless its controller pays {4} instead.": one counter whose price depends on the
    /// condition. A counter with no price at all is said the same way: "If [condition], counter
    /// that spell instead."
    fn unless_instead(
        &mut self,
        condition: Condition,
        then: &Effect,
        otherwise: Option<&Effect>,
    ) -> Option<Vec<String>> {
        let Some(
            instruction @ &Effect::Unless {
                effect: &Effect::Counter(Objects::Target(cheaper)),
                player,
                ..
            },
        ) = otherwise
        else {
            return None;
        };
        let dearer = match then {
            Effect::Unless {
                effect: Effect::Counter(Objects::Target(dearer)),
                player: same,
                ..
            } if *same == player => *dearer,
            Effect::Counter(Objects::Target(dearer)) => *dearer,
            _ => return None,
        };
        if dearer != cheaper {
            return None;
        }
        let mut clauses = self.effect(instruction);
        let condition = self.condition(condition);
        let mut alternative = self.effect(then);
        alternative.last_mut()?.push_str(" instead");
        let first = alternative.first_mut()?;
        *first = format!(
            "if {condition}, {}",
            first.replacen("counter it ", "counter that spell ", 1)
        );
        clauses.extend(alternative);
        Some(clauses)
    }

    /// "Create a 1/1 black Snail creature token if you don't control a Snail. Otherwise, put
    /// a +1/+1 counter on a Snail you control.": the condition follows the token.
    fn created_if_none(
        &mut self,
        condition: Condition,
        then: &Effect,
        otherwise: Option<&Effect>,
    ) -> Option<Vec<String>> {
        let (
            Condition::Not(_),
            Effect::CreateTokens { .. },
            Some(&Effect::Sequence(
                &[
                    Effect::Choose { among, .. },
                    Effect::AddCounters {
                        objects: Objects::Those,
                        kind,
                        count: Amount::Fixed(1),
                    },
                ],
            )),
        ) = (condition, then, otherwise)
        else {
            return None;
        };
        let Objects::All { filter, .. } = among else {
            return None;
        };
        let mut clauses = self.effect(then);
        let condition = self.condition(condition);
        let last = clauses.last_mut()?;
        last.push_str(" if ");
        last.push_str(&condition);
        let one = self
            .noun(filter, Kind::Permanent)
            .indefinite(Kind::Permanent);
        clauses.push(format!("otherwise, put a {} counter on {one}", kind.name()));
        Some(clauses)
    }

    /// "Each player may discard a card. Each player who doesn't loses 3 life": what each of a
    /// group of players does, or has happen to them, by whether they did what the instruction
    /// before offered.
    fn each_player_who(
        &mut self,
        condition: Condition,
        then: &Effect,
        previous: Option<&Effect>,
    ) -> Option<Vec<String>> {
        let group = self.group?;
        if subject_of(then) != Some(Players::ThatPlayer) {
            return None;
        }
        let chose = if condition == Condition::Did {
            "does"
        } else if condition == Condition::Not(&Condition::Did) {
            // A discard is not offered, so a player who didn't was unable to.
            if matches!(previous, Some(Effect::Discard { .. })) {
                "can't"
            } else {
                "doesn't"
            }
        } else {
            return None;
        };
        let who = self.player(group);
        let mut clauses = self.effect(then);
        let first = clauses.first_mut()?;
        if let Some(rest) = first.strip_prefix(&who) {
            *first = format!("{who} who {chose}{rest}");
        }
        Some(clauses)
    }
}
