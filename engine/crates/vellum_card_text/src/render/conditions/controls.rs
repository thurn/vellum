//! Wording for conditions about who controls a permanent.

use crate::{
    Amount, ChoiceEffect, Comparison, Condition, Effect, Filter, Modification, Objects, Players,
    SpecIx, Zone,
};
use vellum_card::CounterEffect;

use super::super::filters::Kind;
use super::super::words::how_many;
use super::super::words::list;
use super::Ctx;
use crate::phrases::YOUR_COMMANDER;

impl Ctx {
    /// "You control a white permanent other than that creature or Sorin": one exists beside
    /// the source and what the instruction before acted on.
    pub(in crate::render) fn another_than_those_and_this(
        &mut self,
        condition: Condition,
    ) -> Option<String> {
        use crate::Amount;
        let Condition::Compare(
            Amount::Count(&Objects::ExceptThose(&Objects::Other(&Objects::All {
                zone: Zone::Battlefield,
                filter,
            }))),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ) = condition
        else {
            return None;
        };
        let kind = Kind::Permanent;
        let one = self.noun(filter, kind).indefinite(kind);
        let one = one.strip_suffix(" you control")?;
        Some(format!(
            "you control {one} other than that creature or {}",
            self.this
        ))
    }

    /// When a permanent gets a counter and immediately checks the total,
    /// the second instruction refers to it as "it".
    pub(in crate::render) fn counter_total_after(
        condition: Condition,
        previous: Option<&Effect>,
    ) -> Option<String> {
        use crate::{Amount, Comparison};
        if let Some(kind) = previous.and_then(changes_own_counters)
            && let Condition::Compare(
                Amount::Counters(Objects::This, counted),
                Comparison::AtLeast,
                Amount::Fixed(n),
            ) = condition
            && kind == counted
            && n > 1
        {
            let many = super::super::words::how_many(Comparison::AtLeast, n);
            return Some(format!("it has {many} {} counters on it", kind.name()));
        }
        None
    }

    /// The antecedent of "if that artifact is put into a graveyard this way" after a
    /// destroy instruction. Its outcome includes all objects that left the battlefield,
    /// so the condition checks which zone they reached.
    pub(in crate::render) fn destroyed_target_in_graveyard(
        &mut self,
        condition: Condition,
        previous: Option<&Effect>,
    ) -> Option<(SpecIx, String)> {
        if condition != Condition::Is(Objects::Those, Filter::InZone(Zone::Graveyard)) {
            return None;
        }
        let previous = previous?;
        let previous = if let Effect::May { effect, .. } = previous {
            *effect
        } else {
            previous
        };
        let Effect::Destroy {
            objects: Objects::Target(target),
            ..
        } = *previous
        else {
            return None;
        };
        let spec = self.targets.get(target.index())?;
        if spec.several() {
            return None;
        }
        let noun = self.noun(super::kind_of(spec.filter), Kind::Permanent);
        Some((target, format!("that {}", noun.singular(Kind::Permanent))))
    }

    /// "If a creature is destroyed this way": whether the destroy instruction just before,
    /// optional or not, destroyed the one permanent it targeted. Returns that target, which
    /// what follows calls "it", and the words of the condition.
    pub(in crate::render) fn was_destroyed(
        &self,
        condition: Condition,
        previous: Option<&Effect>,
    ) -> Option<(SpecIx, String)> {
        let asks = self
            .wording
            .is_some_and(|wording| wording.asks_if_destroyed());
        if condition != Condition::Did || !asks {
            return None;
        }
        let previous = previous?;
        let previous = if let Effect::May { effect, .. } = previous {
            *effect
        } else {
            previous
        };
        let Effect::Destroy {
            objects: Objects::Target(target),
            ..
        } = *previous
        else {
            return None;
        };
        if self.targets.get(target.index())?.several() {
            return None;
        }
        let destroyed = self.destroyed_target.as_deref()?;
        Some((target, format!("{destroyed} is destroyed this way")))
    }

    /// A condition about the controller of the permanent just put onto the battlefield.
    pub(in crate::render) fn condition_after(
        &mut self,
        condition: Condition,
        previous: Option<&Effect>,
    ) -> String {
        if let Condition::Is(Objects::Those, Filter::Whose(players)) = condition {
            let objects = match previous {
                Some(Effect::ReturnToBattlefield(objects)) => Some(*objects),
                Some(Effect::PutOntoBattlefield(onto)) => Some(onto.objects),
                _ => None,
            };
            if let Some(objects) = objects {
                let what = if self.is_plural(objects) {
                    "they"
                } else {
                    "it"
                };
                let whose = self.possessive(*players);
                return format!("{what} entered under {whose} control");
            }
        }
        if let Some(clause) = self
            .had_stat(condition, previous)
            .or_else(|| self.had_counter(condition, previous))
            .or_else(|| self.returned_is(condition, previous))
            .or_else(|| self.token_is(condition, previous))
            .or_else(|| self.controls_or_returned(condition))
        {
            return clause;
        }
        if let Some(said) = nothing_done(condition, previous) {
            return said.to_owned();
        }
        // The instruction before asked an opponent to guess.
        if condition == Condition::Did
            && matches!(
                previous,
                Some(Effect::Choice(
                    ChoiceEffect::ChooseLandOrNonlandOpponentGuesses
                ))
            )
        {
            return "they guessed right".to_owned();
        }
        if condition == Condition::Did
            && matches!(
                previous,
                Some(Effect::Choice(ChoiceEffect::GuessChosenManaValue { .. }))
            )
        {
            return "the player guessed wrong".to_owned();
        }
        if condition == Condition::Did && super::super::guesses::guessed_by_them(previous) {
            return "they guessed wrong".to_owned();
        }
        // The instruction before moved it out of combat: "If it was attacking".
        if let Condition::Is(objects, Filter::Attacking) = condition
            && let Some(
                Effect::ReturnToHand(moved) | Effect::Exile(moved) | Effect::Sacrifice(moved),
            ) = previous
            && *moved == objects
        {
            return "it was attacking".to_owned();
        }
        if let Condition::Is(Objects::Those, filter) = condition
            && std::mem::take(&mut self.taken_this_way)
        {
            let kind = Kind::Card(None);
            let card = self.noun(filter, kind).indefinite(kind);
            return format!("you put {card} into your hand this way");
        }
        if let Some(said) = self.could_not(condition, previous) {
            return said.to_owned();
        }
        // Another player declined: "If they don't, ...".
        if another_declined(condition, previous) {
            return "they don't".to_owned();
        }
        // Another player paid an optional cost or what "unless" asked: "If they do, ...".
        if condition == Condition::Did
            && let Some(Effect::Unless { player, .. } | Effect::MayPay { player, .. }) = previous
            && *player != Players::You
        {
            return "they do".to_owned();
        }
        // A targeted player took an option: "Target opponent may draw four cards. If they do".
        if condition == Condition::Did
            && matches!(
                previous,
                Some(Effect::May {
                    player: Players::Target(_),
                    ..
                })
            )
        {
            return "they do".to_owned();
        }
        // "If you are one of those players": those with the highest number.
        if condition == Condition::Did
            && let Some(Effect::Choice(crate::ChoiceEffect::EachPlayerSecretlyChoosesNumber)) =
                previous
        {
            return "you are one of those players".to_owned();
        }
        // Another player was given control of something: "If they do, ...".
        if condition == Condition::Did && gave_control(previous) {
            return "they do".to_owned();
        }
        self.condition(condition)
    }

    /// "you control a Wizard", "you control an artifact": at least one permanent you control. Or
    /// "an opponent controls a multicolored permanent".
    pub(super) fn controls_one(&mut self, objects: Objects) -> Option<String> {
        // "If that player controls a Plains": of the player whose step it is.
        if let Objects::InZoneOf {
            zone: Zone::Battlefield,
            players: &Players::ThatPlayer,
            filter: filter @ Filter::SubtypeWord(_),
        } = objects
        {
            let noun = self
                .noun(filter, Kind::Permanent)
                .indefinite(Kind::Permanent);
            return Some(format!("that player controls {noun}"));
        }
        let (pool, other) = if let Objects::Other(pool) = objects {
            (*pool, true)
        } else {
            (objects, false)
        };
        let Objects::All {
            zone: Zone::Battlefield,
            filter,
        } = pool
        else {
            return None;
        };
        if let Filter::RingBearer(Players::You) = filter
            && !other
        {
            // The designation is its controller's, so the filter already says "you control".
            return Some("you control a Ring-bearer".to_owned());
        }
        if !other && filter == YOUR_COMMANDER {
            return Some("you control your commander".to_owned());
        }
        let controlled = match self.noun_without_you(filter, Kind::Permanent) {
            Some(noun) => Some((noun, "you control")),
            None => (self.noun_without_whose(filter, Kind::Permanent, Players::YOUR_TEAM))
                .map(|noun| (noun, "your team controls")),
        };
        if let Some((noun, controls)) = controlled {
            // "unless you control another Giant" of a card that calls itself "this
            // creature", and "as long as you control another Villain" of any card that asks for
            // a subtype alone; a card that names itself otherwise says "a red permanent other
            // than Ajani, Nacatl Avenger".
            if other && (self.this.starts_with("this ") || asks_subtype_alone(filter)) {
                return Some(format!(
                    "{controls} another {}",
                    noun.singular(Kind::Permanent)
                ));
            }
            let noun = noun.indefinite(Kind::Permanent);
            if other {
                Some(format!("{controls} {noun} other than {}", self.this))
            } else {
                Some(format!("{controls} {noun}"))
            }
        } else if !other && matches!(filter, Filter::ColorWords(_)) {
            let noun = self
                .noun(filter, Kind::Permanent)
                .indefinite(Kind::Permanent);
            Some(format!("any player controls {noun}"))
        } else if !other {
            // One among all of them is one that some opponent controls, so "each opponent" of the
            // count is said as "an opponent".
            let noun = self
                .noun(filter, Kind::Permanent)
                .indefinite(Kind::Permanent);
            if let Some(noun) = noun.strip_suffix(" an opponent controls") {
                return Some(format!("an opponent controls {noun}"));
            }
            // "An opponent controls a creature with power 4 or greater": one permanent, so one
            // opponent.
            [" an opponent controls", " your opponents control"]
                .into_iter()
                .find(|said| noun.contains(said))
                .map(|said| format!("an opponent controls {}", noun.replacen(said, "", 1)))
        } else {
            None
        }
    }

    /// "Its controller controls no other creatures", of an Aura or Equipment that counts one creature
    /// or fewer among those that the controller of its own creature controls: that creature is the
    /// one. `None` of any other count.
    pub(super) fn hosts_controller_controls(
        &mut self,
        objects: Objects,
        comparison: Comparison,
        n: u8,
    ) -> Option<String> {
        let Objects::InZoneOf {
            zone: Zone::Battlefield,
            players: players @ Players::ControllerOf(Objects::AttachedTo),
            filter: filter @ Filter::Types(crate::Types::CREATURE),
        } = objects
        else {
            return None;
        };
        if comparison != Comparison::AtMost || n != 1 {
            return None;
        }
        let who = self.player(*players);
        let noun = self.noun(filter, Kind::Permanent).plural(Kind::Permanent);
        Some(format!("{who} controls no other {noun}"))
    }

    /// "Defending player controls the most creatures or is tied for the most": as many permanents
    /// of a kind as the most that any one player controls (see CR 508.5).
    pub(super) fn defender_controls_the_most(
        &mut self,
        left: Amount,
        comparison: Comparison,
        right: Amount,
    ) -> Option<String> {
        let (
            Amount::Count(&Objects::InZoneOf {
                zone: Zone::Battlefield,
                players: &Players::DefendingPlayer,
                filter: theirs,
            }),
            Comparison::AtLeast,
            Amount::Most(
                Players::EachPlayer,
                &Amount::Count(&Objects::InZoneOf {
                    zone: Zone::Battlefield,
                    players: &Players::You,
                    filter: anyones,
                }),
            ),
        ) = (left, comparison, right)
        else {
            return None;
        };
        if theirs != anyones {
            return None;
        }
        let things = self.noun(theirs, Kind::Permanent).plural(Kind::Permanent);
        Some(format!(
            "defending player controls the most {things} or is tied for the most"
        ))
    }

    /// "You control at least two creatures that share a creature type".
    pub(super) fn you_control_sharing_a_type(
        &mut self,
        objects: Objects,
        comparison: Comparison,
        n: u8,
    ) -> Option<String> {
        let Objects::All {
            zone: Zone::Battlefield,
            filter,
        } = objects
        else {
            return None;
        };
        if comparison != Comparison::AtLeast {
            return None;
        }
        let kind = Kind::Permanent;
        let creatures = self.noun_without_you(filter, kind)?.plural(kind);
        let n = super::super::words::number(n);
        Some(format!(
            "you control at least {n} {creatures} that share a creature type"
        ))
    }

    /// "Defending player controls an artifact", "defending player controls no Walls", "defending
    /// player controls three or more artifacts": how many permanents the player that the creature
    /// attacks controls (see CR 508.5), or `None` where `objects` are no permanents of theirs.
    pub(super) fn defender_controls(
        &mut self,
        objects: Objects,
        comparison: Comparison,
        n: u8,
    ) -> Option<String> {
        let one = n == 1 && comparison == Comparison::AtLeast;
        let (Objects::InZoneOf {
            zone: Zone::Battlefield,
            players: Players::DefendingPlayer,
            filter,
        }
        | Objects::All {
            zone: Zone::Battlefield,
            filter,
        }) = objects
        else {
            return None;
        };
        if matches!(objects, Objects::All { .. }) && !filter.reads_defending_player() {
            return None;
        }
        let noun = self.noun(filter, Kind::Permanent);
        let said = if one {
            noun.indefinite(Kind::Permanent)
        } else {
            let many = how_many(comparison, n);
            format!("{many} {}", noun.plural(Kind::Permanent))
        };
        // A filter that says whose they are ends with it.
        let said = (said.strip_suffix(" defending player controls")).unwrap_or(&said);
        let said = format!("defending player controls {said}");
        self.defender_named = self.trigger.is_some();
        Some(said)
    }
}

/// What is said of an instruction before that was mandatory and did nothing.
fn nothing_done(condition: Condition, previous: Option<&Effect>) -> Option<&'static str> {
    if condition != Condition::Not(&Condition::Did) {
        return None;
    }
    match previous {
        // "Remove a pupa counter from this Aura. If you can't, sacrifice it". A removal of
        // all of them says "If no counters were removed this way".
        Some(Effect::Counters(CounterEffect::RemoveCounters {
            count: Amount::Fixed(_),
            ..
        })) => Some("you can't"),
        // "Loses life equal to ... If no life is lost this way, convert this".
        Some(Effect::LoseLife { .. }) => Some("no life is lost this way"),
        _ => None,
    }
}

/// Whether all `filter` asks of a permanent besides who controls it is a subtype.
fn asks_subtype_alone(filter: Filter) -> bool {
    let parts = if let Filter::All(filters) = filter {
        filters
    } else {
        &[filter][..]
    };
    (parts.iter()).all(|part| matches!(part, Filter::SubtypeWord(_) | Filter::Whose(_)))
        && (parts.iter()).any(|part| matches!(part, Filter::SubtypeWord(_)))
}

/// Whether `condition` asks that another player did not do what the instruction before offered
/// them, so that "they don't" is said, and then "you" of what you do.
pub(in crate::render) fn another_declined(condition: Condition, previous: Option<&Effect>) -> bool {
    condition == Condition::Not(&Condition::Did)
        && matches!(previous,
            Some(Effect::May { player, .. } | Effect::MayPay { player, .. })
                if *player != Players::You)
}

/// "You control artifacts named Crown of Empires and Throne of Empires", of what `each` says
/// you control: one permanent of the same kind for each name.
pub(super) fn named_together(each: &[&str]) -> Option<String> {
    let split = |one: &str| -> Option<(String, String)> {
        let (noun, name) = one.split_once(" named ")?;
        let (_, noun) = noun
            .split_once(' ')
            .filter(|(a, _)| matches!(*a, "a" | "an"))?;
        Some((noun.to_owned(), name.to_owned()))
    };
    let parts = each
        .iter()
        .map(|one| split(one))
        .collect::<Option<Vec<_>>>()?;
    let (noun, _) = parts.first()?;
    if parts.len() < 2 || parts.iter().any(|(other, _)| other != noun) {
        return None;
    }
    let names: Vec<String> = parts.iter().map(|(_, name)| name.clone()).collect();
    Some(format!("you control {noun}s named {}", list(&names, "and")))
}

/// Whether `previous` gave another player control of an object.
fn gave_control(previous: Option<&Effect>) -> bool {
    matches!(previous, Some(Effect::Modify { modifications, .. })
    if modifications.iter().any(|modification| {
        matches!(modification, Modification::ControlBy(player) if **player != Players::You)
    }))
}

/// The kind of counter that `effect` puts on this object, or lets a player choose to put on it
/// or remove from it.
fn changes_own_counters(effect: &Effect) -> Option<crate::CounterKind> {
    match *effect {
        Effect::AddCounters {
            objects: Objects::This,
            kind,
            ..
        } => Some(kind),
        Effect::May { effect, .. } => changes_own_counters(effect),
        Effect::Choice(crate::ChoiceEffect::OneOfBy { effects, .. }) => {
            effects.iter().find_map(changes_own_counters)
        }
        _ => None,
    }
}

/// The negation of what [`Ctx::controls_one`] says: `said` becomes `negated`, and "an opponent
/// controls" becomes "no opponent controls".
pub(super) fn without_control(controls: &str, said: &str, negated: &str) -> String {
    match controls.strip_prefix("an opponent controls") {
        Some(rest) => format!("no opponent controls{rest}"),
        None => controls.replacen(said, negated, 1),
    }
}
