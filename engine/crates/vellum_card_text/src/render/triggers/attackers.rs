//! The wording of triggers on a declaration of attackers that say how many creatures attack:
//! "whenever you attack with three or more creatures", "whenever two or more creatures attack",
//! "whenever this creature and at least two other creatures attack" and "whenever [subject]
//! attacks alone".

use super::super::filters::Kind;
use super::super::words::number;
use super::Ctx;
use crate::effect::{Amount, Players};
use crate::filter::Filter;
use crate::phrases::ATTACKING_PLAYER;
use crate::trigger::{Declared, Subject, Trigger};
use crate::{Comparison, Condition, Objects, TriggerEvent};

impl Ctx {
    /// "Whenever enchanted player is attacked", or "whenever a player attacks enchanted player with one
    /// or more creatures" where the ability goes on about "that attacking player".
    fn enchanted_player_attacked(&self) -> String {
        let names_attacker = (self.ability.iter())
            .flat_map(vellum_card::Ability::targets)
            .any(|spec| spec.chosen_by_carried == Some(crate::CarriedChoice::AttackingPlayer));
        if names_attacker {
            "whenever a player attacks enchanted player with one or more creatures".to_owned()
        } else {
            "whenever enchanted player is attacked".to_owned()
        }
    }

    /// "Whenever you attack", "whenever you attack with one or more [subject]", "whenever you
    /// attack with three or more creatures" and "whenever two or more creatures attack"
    /// ([`crate::TriggerEvent::PlayerAttacks`]).
    #[allow(
        clippy::too_many_lines,
        reason = "one arm per way of declaring attackers"
    )]
    pub(super) fn player_attacks_text(&mut self, trigger: &Trigger, declared: Declared) -> String {
        if declared.is_at_your_opponents() {
            return "whenever one or more of your opponents are attacked".to_owned();
        }
        if declared.is_at_enchanted_player() && trigger.whose == Players::EachPlayer {
            return self.enchanted_player_attacked();
        }
        if declared.is_between_you_and_enchanted() {
            let enchanted = self.player(Players::Enchanted);
            return format!(
                "when you attack {enchanted} or a planeswalker they control or when they attack \
                 you or a planeswalker you control"
            );
        }
        if declared.is_at_players() {
            return self.attack_players_text(trigger);
        }
        let (who, third) = self.trigger_player(trigger.whose);
        let attack = if third {
            format!("{who} attacks")
        } else {
            format!("{who} attack")
        };
        // "Whenever an opponent attacks one or more planeswalkers you control", or once for each,
        // "attacks a planeswalker you control with one or more creatures".
        if declared.is_at_your_planeswalkers() {
            let what = if declared.per_planeswalker() {
                "a planeswalker you control with one or more creatures"
            } else {
                "one or more planeswalkers you control"
            };
            return format!("whenever {attack} {what}");
        }
        if declared.is_at_enchanted_player() {
            return format!("whenever {attack} enchanted player");
        }
        let attack = if declared.per_planeswalker() {
            format!("{attack} a player or planeswalker")
        } else if declared.per_player() {
            format!("{attack} a player")
        } else {
            attack
        };
        if declared.is_with_planeswalkers() {
            let whom = "one of your opponents or a planeswalker they control";
            return self.attack_whom_text(trigger, declared, &who, whom);
        }
        if declared.is_at_an_opponent() {
            let whom = one_of_your_opponents(trigger.whose);
            return self.attack_whom_text(trigger, declared, &who, whom);
        }
        if declared.is_at_you() {
            return self.attack_whom_text(trigger, declared, &who, "you");
        }
        let (filter, other) = match trigger.subject {
            Subject::A(crate::Filter::Any) if declared == Declared::ANY => {
                return format!("whenever {attack}");
            }
            // "Whenever you attack a player."
            Subject::A(crate::Filter::Any)
                if declared == Declared::ANY.at_player()
                    && trigger.whose != Players::EachPlayer =>
            {
                return format!("whenever {attack}");
            }
            Subject::A(crate::Filter::Any) if declared.per_player() => {
                (crate::Filter::Types(crate::Types::CREATURE), "")
            }
            Subject::A(filter) => (filter, ""),
            Subject::Another(filter) => (filter, "other "),
            Subject::This
            | Subject::AttachedTo
            | Subject::Carried(_)
            | Subject::AttackingYouOrYourPlaneswalkers => return format!("whenever {attack}"),
            // "Whenever you attack with this creature and/or your commander."
            Subject::ThisOr(filter) => {
                let others = if filter == crate::phrases::YOUR_COMMANDER {
                    "your commander".to_owned()
                } else {
                    let noun = self.noun(filter, Kind::Permanent);
                    format!("one or more other {}", noun.plural(Kind::Permanent))
                };
                return format!("whenever {attack} with {} and/or {others}", self.this);
            }
        };
        // "One or more Goblins and/or Orcs": creature types alone, any mix of which counts.
        let several_types = matches!(filter, crate::Filter::AnyOf(kinds)
            if kinds.iter().all(|kind| matches!(kind, crate::Filter::SubtypeWord(_))));
        let noun = self.noun(filter, Kind::Permanent);
        let attackers = if several_types && declared == Declared::at_least(1) {
            noun.phrase_joined(Kind::Permanent, true, "and/or")
        } else {
            noun.plural(Kind::Permanent)
        };
        // "Whenever an opponent attacks with creatures".
        if trigger.whose == Players::EachOpponent && declared == Declared::ANY {
            return format!("whenever {attack} with {other}{attackers}");
        }
        let how_many = declared_count(declared);
        // Argent Dais's "Whenever two or more creatures attack": any player's attack.
        if trigger.whose == Players::EachPlayer
            && declared != Declared::ANY
            && !declared.per_player()
        {
            return format!("whenever {how_many} {other}{attackers} attack");
        }
        // "Whenever three or more creatures you control with flying attack", where another
        // card says "whenever you attack with three or more creatures with flying".
        if trigger.whose == Players::You && declared != Declared::ANY && self.says_yours_attack() {
            let mut yours = self.noun(filter, Kind::Permanent);
            yours.prepend_suffix("you control".to_owned());
            let yours = yours.plural(Kind::Permanent);
            return format!("whenever {how_many} {other}{yours} attack");
        }
        format!("whenever {attack} with {how_many} {other}{attackers}")
    }

    /// "Whenever one or more Devils you control attack one or more players"
    /// ([`Declared::at_players`]).
    fn attack_players_text(&mut self, trigger: &Trigger) -> String {
        let Subject::A(filter) = trigger.subject else {
            unreachable!("the definition check allows no other subject");
        };
        let attackers = self.noun(filter, Kind::Permanent).plural(Kind::Permanent);
        format!("whenever one or more {attackers} you control attack one or more players")
    }

    /// "Whenever one or more creatures attack you" ([`Declared::at_you`]), of any player's
    /// creatures, "whenever an opponent attacks you", or, of some kind or number of attackers,
    /// "whenever an opponent attacks you with two or more creatures". `whom` is "you",
    /// or "one of your opponents" ([`Declared::at_an_opponent`]).
    fn attack_whom_text(
        &mut self,
        trigger: &Trigger,
        declared: Declared,
        who: &str,
        whom: &str,
    ) -> String {
        // "Whenever a player attacks one of your opponents", of an ability that names that player
        // later, where others say "whenever one or more creatures attack one of your opponents".
        // "Whenever a player attacks you, you may attach this Aura to that player" too.
        if trigger.whose == Players::EachPlayer
            && (self.names_attacking_player()
                || (!declared.per_player() && self.names_that_attacker()))
        {
            // "... with one or more creatures", of an ability that counts them.
            let counted = if self.counts_the_attackers() {
                " with one or more creatures"
            } else {
                ""
            };
            return format!("whenever a player attacks {whom}{counted}");
        }
        // "Whenever an opponent attacks you."
        if trigger.whose != Players::EachPlayer
            && matches!(trigger.subject, Subject::A(crate::Filter::Any))
            && declared.number() == 1
            && !declared.is_exact()
        {
            return format!("whenever {who} attacks {whom}");
        }
        let (filter, other) = match trigger.subject {
            Subject::A(filter) if filter != crate::Filter::Any => (filter, ""),
            Subject::Another(filter) => (filter, "other "),
            Subject::A(_)
            | Subject::This
            | Subject::AttachedTo
            | Subject::Carried(_)
            | Subject::AttackingYouOrYourPlaneswalkers
            | Subject::ThisOr(_) => (crate::Filter::Types(crate::Types::CREATURE), ""),
        };
        let attackers = self.noun(filter, Kind::Permanent).plural(Kind::Permanent);
        let how_many = declared_count(declared);
        if trigger.whose == Players::EachPlayer {
            format!("whenever {how_many} {other}{attackers} attack {whom}")
        } else {
            format!("whenever {who} attacks {whom} with {how_many} {other}{attackers}")
        }
    }

    /// Whether the ability's effect reads how many creatures attacked.
    fn counts_the_attackers(&self) -> bool {
        let mut counted = false;
        if let Some(ability) = self.ability {
            ability.walk(&mut |node| {
                counted |= matches!(node, crate::Node::Amount(&Amount::Carried));
            });
        }
        counted
    }

    /// "Whenever all non-Wall creatures you control attack": a trigger on your attack with such
    /// creatures, while none of yours stays back.
    pub(in crate::render) fn all_of_yours_attack(
        &mut self,
        trigger: &Trigger,
        condition: Condition,
    ) -> Option<String> {
        let Subject::A(filter) = trigger.subject else {
            return None;
        };
        let Condition::Compare(
            Amount::Count(&Objects::All {
                filter:
                    Filter::All(
                        &[
                            those,
                            Filter::Whose(&Players::You),
                            Filter::Not(&Filter::Attacking),
                        ],
                    ),
                ..
            }),
            Comparison::AtMost,
            Amount::Fixed(0),
        ) = condition
        else {
            return None;
        };
        if trigger.event != TriggerEvent::PlayerAttacks(Declared::at_least(1))
            || trigger.whose != Players::You
            || those != filter
        {
            return None;
        }
        let attackers = self.noun(filter, Kind::Permanent).plural(Kind::Permanent);
        Some(format!("whenever all {attackers} you control attack"))
    }

    /// "Whenever you attack with a creature an opponent owns" (see CR 508.3c), of one trigger for each
    /// attacker: Oracle says who attacks where the noun would say "you control" beside "an opponent
    /// owns".
    pub(super) fn you_attack_with_text(&mut self, trigger: &Trigger) -> Option<String> {
        let Subject::A(filter) = trigger.subject else {
            return None;
        };
        if !attacks_with_anothers(trigger) {
            return None;
        }
        let mut noun = self.noun(filter, Kind::Permanent);
        noun.drop_suffix("you control");
        let attacker = noun.indefinite(Kind::Permanent);
        Some(format!("whenever you attack with {attacker}"))
    }

    /// Whether the ability's effect calls the player who attacked "that player".
    fn names_that_attacker(&self) -> bool {
        let mut named = false;
        if let Some(ability) = self.ability {
            ability.walk(&mut |node| {
                named |= matches!(node, crate::Node::Players(&Players::ThatPlayer));
            });
        }
        named
    }

    /// Whether the ability's effect names the attacking player beside the player attacked.
    fn names_attacking_player(&self) -> bool {
        let mut named = false;
        if let Some(ability) = self.ability {
            ability.walk(&mut |node| {
                named |= matches!(node, crate::Node::Players(&who) if who == ATTACKING_PLAYER);
            });
        }
        named
    }

    /// The verb of [`crate::TriggerEvent::AttacksAndIsntBlocked`]: every player a creature can
    /// attack is an opponent, so a trigger that names opponents says "a player".
    pub(super) fn unblocked_verb(trigger: &Trigger) -> String {
        if trigger.batched {
            let whom = if trigger.whose == Players::You {
                " you"
            } else {
                ""
            };
            format!("attack{whom} and aren't blocked")
        } else if trigger.whose == Players::EachOpponent {
            "attacks a player and isn't blocked".to_owned()
        } else {
            "attacks and isn't blocked".to_owned()
        }
    }

    /// "Whenever a creature you control attacks a player alone": an attack alone whose subject's
    /// last filter asks for a creature attacking a player, rather than a planeswalker or battle.
    pub(super) fn attacks_a_player_alone(&mut self, trigger: &Trigger) -> Option<String> {
        let Subject::A(Filter::All([rest @ .., Filter::AttackingPlayer(Players::EachPlayer)])) =
            trigger.subject
        else {
            return None;
        };
        let noun = self
            .noun(Filter::All(rest), Kind::Permanent)
            .indefinite(Kind::Permanent);
        Some(format!("whenever {noun} attacks a player alone"))
    }

    /// The verb of [`crate::TriggerEvent::AttacksWith`] after its subject: "attacks alone", or
    /// "and at least two other creatures attack".
    pub(super) fn attacks_with_verb(declared: Declared) -> String {
        if declared == Declared::ALONE {
            return "attacks alone".to_owned();
        }
        let others = declared.number().saturating_sub(1);
        let creatures = if others == 1 { "creature" } else { "creatures" };
        let bound = if declared.is_exact() {
            "exactly"
        } else {
            "at least"
        };
        format!("and {bound} {} other {creatures} attack", number(others))
    }

    /// The verb of [`crate::TriggerEvent::AttacksWithOther`] after its subject: "and at least
    /// one other creature [filter] attack".
    pub(super) fn attacks_with_other_verb(&mut self, filter: &crate::Filter) -> String {
        // "Whenever this creature and another creature attack different players".
        if let crate::Filter::AttackingAnotherPlayerThan(_) = filter {
            return "and another creature attack different players".to_owned();
        }
        let other = self
            .noun(*filter, Kind::Permanent)
            .singular(Kind::Permanent);
        format!("and at least one other {other} attack")
    }

    /// The verb of [`crate::TriggerEvent::AttacksWithAtLeast`] after its subject: "and at least
    /// one Human attack", "and at least two Zombies attack".
    pub(super) fn attacks_with_at_least_verb(&mut self, n: u8, filter: &crate::Filter) -> String {
        let noun = self.noun(*filter, Kind::Permanent);
        let those = if n == 1 {
            noun.singular(Kind::Permanent)
        } else {
            noun.plural(Kind::Permanent)
        };
        format!("and at least {} {those} attack", number(n))
    }
}

/// Whether `trigger` is on you attacking with a creature that an opponent owns, whose effect calls
/// that owner "that player".
pub(in crate::render) fn attacks_with_anothers(trigger: &Trigger) -> bool {
    trigger.event == crate::TriggerEvent::Attacks
        && matches!(trigger.subject, Subject::A(Filter::All(parts))
            if parts.contains(&Filter::Whose(&Players::You))
                && parts.contains(&Filter::Owned(&Players::EachOpponent)))
}

/// Whom `whose` attack: "one of your opponents", or of an opponent, who can't attack themselves,
/// "another one of your opponents".
fn one_of_your_opponents(whose: Players) -> &'static str {
    if whose == Players::EachOpponent {
        "another one of your opponents"
    } else {
        "one of your opponents"
    }
}

/// "One or more", "three or more", "exactly two".
fn declared_count(declared: Declared) -> String {
    let n = number(declared.number());
    if declared.is_exact() {
        format!("exactly {n}")
    } else {
        format!("{n} or more")
    }
}
