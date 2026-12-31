//! Requirements to attack or block that a rule makes of creatures a filter accepts, as rules
//! text says them.

use super::super::Ctx;
use super::super::filters::Kind;
use super::super::words::number;
use crate::characteristics::Types;
use crate::continuous::{Duration, Governed, Group, RuleChange, When};
use crate::cost::CostPart;
use crate::effect::{Amount, Effect, Objects, Players};
use crate::filter::Filter;
use crate::ids::Zone;

/// Whether `effect` requires the objects of the instruction before to attack: after one that dealt
/// damage they are "each creature dealt damage this way".
pub(in crate::render) fn makes_those_attack(effect: &Effect) -> bool {
    matches!(
        effect,
        Effect::ChangeRule {
            rule: RuleChange {
                what: Governed::MustAttack(Objects::Those),
                ..
            },
            ..
        }
    )
}

/// "If a creature an opponent controls attacks, ..." ([`Governed::AllAttackIfAnyDoes`]). The card table
/// accepts it of each opponent alone.
pub(super) fn all_attack_if_any_does() -> &'static str {
    "if a creature an opponent controls attacks, all creatures that opponent controls attack if able"
}

/// "[Subject] can't attack unless at least two other creatures attack.", and a sentence of its own that
/// says the same of blocking ([`Governed::UnlessOthers`]).
pub(super) fn unless_others(subject: &str, (attack, block): (bool, bool), others: u8) -> String {
    let sentence = |verb: &str| {
        if others == 1 {
            format!("{subject} can't {verb} unless at least one other creature {verb}s")
        } else {
            let others = number(others);
            format!("{subject} can't {verb} unless at least {others} other creatures {verb}")
        }
    };
    said_of_each(subject, (attack, block), sentence)
}

/// "[Subject] can't attack unless [other] also attacks.", and a sentence of its own that says the same
/// of blocking ([`Governed::UnlessAlso`]).
pub(super) fn unless_also(subject: &str, sides: (bool, bool), other: &str) -> String {
    said_of_each(subject, sides, |verb| {
        format!("{subject} can't {verb} unless {other} also {verb}s")
    })
}

/// What `sentence` says of attacking and of blocking, each if `sides` has it. The second is a
/// paragraph of its own.
fn said_of_each(
    subject: &str,
    (attack, block): (bool, bool),
    sentence: impl Fn(&str) -> String,
) -> String {
    let said: Vec<String> = [(attack, "attack"), (block, "block")]
        .into_iter()
        .filter(|&(says, _)| says)
        .map(|(_, verb)| sentence(verb))
        .collect();
    let mut text = said.join(".\n");
    if let (true, Some(first)) = (said.len() == 2, subject.chars().next()) {
        let second = said[0].len() + 2;
        let end = second + first.len_utf8();
        text.replace_range(second..end, &first.to_uppercase().collect::<String>());
    }
    text
}

/// What [`Governed::BlocksByRandomPiles`] has each defending player do.
pub(super) const RANDOM_PILES: &str = "instead of declaring blockers, each defending player \
    chooses any number of creatures they control and divides them into a number of piles equal to \
    the number of attacking creatures for whom that player is the defending player. Creatures \
    those players control that can block additional creatures may likewise be put into additional \
    piles. Assign each pile to a different one of those attacking creatures at random. Each \
    creature in a pile that can block the creature that pile is assigned to does so";

impl Ctx {
    /// "If a creature with a magnet counter on it attacks, all creatures with magnet counters on them
    /// attack if able" ([`Governed::AllAttackIfAnyMatchingDoes`]).
    pub(super) fn all_attack_if_any_matching(&mut self, filter: Filter) -> String {
        let mut noun = self.noun(Filter::Types(Types::CREATURE), Kind::Permanent);
        self.add(&mut noun, filter, Kind::Permanent);
        let one = noun.singular(Kind::Permanent);
        let article = super::super::words::article(&one);
        format!(
            "if {article} {one} attacks, all {} attack if able",
            noun.plural(Kind::Permanent)
        )
    }

    /// "All creatures with magnet counters on them block that creature this turn if able": a
    /// requirement of a kind of creatures that a resolving effect starts about one attacker.
    fn all_block_this_turn(&mut self, what: Governed) -> Option<String> {
        let Governed::MustBlockBy {
            attackers,
            blockers,
        } = what
        else {
            return None;
        };
        let blockers = self.creatures_matching(*blockers);
        let attackers = self.objects(attackers);
        Some(format!(
            "all {blockers} block {attackers} this turn if able"
        ))
    }

    /// "This creature can't block creatures with power 3 or greater unless you pay {1}." and "Nonblue
    /// creatures can't block creatures you control unless their controller pays 1 life for each
    /// blocking creature they control." ([`Governed::BlockCostAgainst`]).
    pub(super) fn cost_to_block(
        &mut self,
        blockers: Objects,
        attackers: Filter,
        cost: CostPart,
    ) -> String {
        let attackers = self.creatures_matching(attackers);
        let pay = self.cost_part(cost).unwrap_or_default();
        let paid = pay.strip_prefix("pay ").unwrap_or(&pay);
        if let Objects::All { zone, filter } = blockers {
            let blockers = self.every_object(zone, filter, true);
            return format!(
                "{blockers} can't block {attackers} unless their controller pays {paid} for each \
                 blocking creature they control"
            );
        }
        let pays = if blockers == Objects::This {
            "you pay"
        } else {
            "its controller pays"
        };
        let blocker = self.objects(blockers);
        format!("{blocker} can't block {attackers} unless {pays} {paid}")
    }

    /// "Choose up to two target attacking creatures. For each of them, you may reselect which
    /// player or permanent that creature is attacking" (see CR 508.7).
    pub(in crate::render) fn reselects(&mut self, attackers: Objects, optional: bool) -> String {
        let attackers = self.objects(attackers);
        let may = if optional { "you may " } else { "" };
        format!(
            "choose {attackers}. For each of them, {may}reselect which player or permanent that \
             creature is attacking"
        )
    }

    /// "All Tribbles are goaded", and "Kang and that creature are goaded" of a resolving effect.
    pub(super) fn goaded(&mut self, objects: Objects) -> String {
        if let Some(group) = Governed::GoadedMatching(objects).group() {
            let all = if group.other { "" } else { "all " };
            return format!("{all}{} are goaded", self.banned_creatures(objects));
        }
        // The subject of the sentence, not its object.
        if objects == Objects::Those {
            return "they are goaded".to_owned();
        }
        let plural = self.is_plural(objects);
        let subject = self.objects(objects);
        if subject == "it" {
            return "it's goaded".to_owned();
        }
        let verb = if plural { "are" } else { "is" };
        format!("{subject} {verb} goaded")
    }

    /// "You choose how those creatures block".
    pub(super) fn chooses_blocks(&mut self, chooser: Players) -> String {
        let verb = self.chooser_verb(chooser);
        format!("{verb} how those creatures block")
    }

    /// "You choose which creatures attack" or, for `does` "block", which block.
    pub(super) fn chooses_which(&mut self, chooser: Players, does: &str) -> String {
        let verb = self.chooser_verb(chooser);
        format!("{verb} which creatures {does}")
    }

    fn chooser_verb(&mut self, chooser: Players) -> String {
        let who = self.player(chooser);
        let verb = if chooser == Players::You {
            "choose"
        } else {
            "chooses"
        };
        format!("{who} {verb}")
    }

    /// "You choose which creatures attack this turn" and "you choose which creatures block this turn
    /// and how those creatures block", of every player's creatures. `None` for any other rule, and
    /// for a choice of only some players' blocks, which goes with what makes those creatures block
    /// ([`Self::blocks_as_chosen`]).
    pub(in crate::render) fn chosen_combat_this_turn(
        &mut self,
        rule: &RuleChange,
    ) -> Option<String> {
        match rule.what {
            Governed::ChooseAttackers(chooser) => Some(format!(
                "{} this turn",
                self.chooses_which(chooser, "attack")
            )),
            Governed::BlocksByRandomPiles => Some(format!("this turn, {RANDOM_PILES}")),
            Governed::ChooseBlocks(chooser) if rule.players == Players::EachPlayer => {
                Some(format!(
                    "{} this turn and how those creatures block",
                    self.chooses_which(chooser, "block")
                ))
            }
            _ => None,
        }
    }

    /// "Creatures your opponents control block this turn if able, and you choose how those
    /// creatures block": the requirement and who declares the blocks are one sentence.
    pub(super) fn blocks_as_chosen(&mut self, effects: &[Effect]) -> Option<String> {
        let [
            Effect::ChangeRule {
                rule:
                    RuleChange {
                        what: Governed::BlocksAnyIfAble(blockers),
                        ..
                    },
                duration: Duration::EndOfTurn,
            },
            Effect::ChangeRule {
                rule:
                    RuleChange {
                        what: Governed::ChooseBlocks(chooser),
                        ..
                    },
                duration: Duration::EndOfTurn,
            },
        ] = effects
        else {
            return None;
        };
        let required = self.blocks_any_if_able(*blockers, "this turn");
        let chosen = self.chooses_blocks(*chooser);
        Some(format!("{required}, and {chosen}"))
    }

    /// "This creature attacks each combat if able" or "Those tokens attack that player if able",
    /// where `what` is "each combat" or the player.
    pub(in crate::render) fn attacks_if_able(&mut self, objects: Objects, what: &str) -> String {
        // "Goblin creatures attack each combat if able.", with "all" or "each" only of every
        // creature there is.
        if (Governed::MustAttack(objects).group())
            .is_some_and(|group| group.other || group.filter != Filter::Types(Types::CREATURE))
        {
            let creatures = self.banned_creatures(objects);
            return format!("{creatures} attack {what} if able");
        }
        if self.dealt_damage_this_way && objects == Objects::Those {
            return format!("each creature dealt damage this way attacks {what} if able");
        }
        let verb = if self.is_plural(objects) {
            "attack"
        } else {
            "attacks"
        };
        format!("{} {verb} {what} if able", self.objects(objects))
    }

    /// "Target creature attacks during its controller's next combat phase if able", "target creature
    /// attacks this planeswalker during its controller's next turn if able", and either "this turn":
    /// a requirement that a resolving effect starts for `duration`.
    pub(in crate::render) fn attacks_during(
        &mut self,
        what: Governed,
        duration: Duration,
    ) -> Option<String> {
        let when = if duration == Duration::ControllersNextCombat {
            "during its controller's next combat phase"
        } else if duration == Duration::DuringTheirNextTurn {
            "during its controller's next turn"
        } else if duration == Duration::EndOfTurn {
            "this turn"
        } else if duration == Duration::ThatCombat {
            "that combat"
        } else {
            return None;
        };
        if let Governed::MustAttack(objects) = what {
            Some(self.attacks_if_able(objects, when))
        } else if let Governed::Attack(objects) = what
            && duration == Duration::DuringTheirNextTurn
        {
            Some(format!("{} can't attack {when}", self.objects(objects)))
        } else if let Governed::AttacksPermanentIfAble(objects, attacked) = what {
            let attacked = self.objects(attacked);
            Some(self.attacks_if_able(objects, &format!("{attacked} {when}")))
        } else {
            None
        }
    }

    /// "This creature attacks that player this combat if able.", of the player just chosen or of the
    /// players that the rule names.
    pub(in crate::render) fn attacks_player_this_combat(
        &mut self,
        rule: &RuleChange,
        duration: Duration,
    ) -> Option<String> {
        let (Governed::AttacksPlayerIfAble(objects), Duration::EndOfCombat) = (rule.what, duration)
        else {
            return None;
        };
        let who = if rule.players == Players::Chosen {
            "that player".to_owned()
        } else {
            self.player(rule.players)
        };
        Some(self.attacks_if_able(objects, &format!("{who} this combat")))
    }

    /// "This creature attacks a player each combat if able", "those tokens attack each opponent if
    /// able", or "all creatures attack enchanted creature's controller each combat if able": a
    /// requirement to attack the players `who`.
    pub(in crate::render) fn attacks_players(&mut self, objects: Objects, who: &str) -> String {
        if who == "each player" {
            return self.attacks_if_able(objects, "a player each combat");
        }
        let every_creature = Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::Types(Types::CREATURE),
        };
        if objects == every_creature {
            return format!("all creatures attack {who} each combat if able");
        }
        if matches!(objects, Objects::All { .. }) {
            let creatures = self.banned_creatures(objects);
            return format!("{creatures} attack {who} each combat if able");
        }
        self.attacks_if_able(objects, who)
    }

    /// The text of an equip planeswalker ability's effect (see CR 702.6e).
    pub(in crate::render) fn equips_planeswalker(&mut self, to: Objects) -> String {
        let (this, host) = (self.objects(Objects::This), self.objects(to));
        format!("attach {this} to {host} as though it were a creature")
    }

    /// "This creature blocks each combat if able" or "Target creature blocks this turn if able",
    /// where `when` is "each combat" or "this turn".
    pub(in super::super) fn blocks_any_if_able(&mut self, objects: Objects, when: &str) -> String {
        if Governed::BlocksAnyIfAble(objects).group().is_some() {
            let creatures = self.banned_creatures(objects);
            return format!("{creatures} block {when} if able");
        }
        let verb = if self.is_plural(objects) {
            "block"
        } else {
            "blocks"
        };
        let who = self.objects(objects);
        // Creatures chosen before are the subject here, not the object: "They block".
        let who = if crate::render::named::unmarked(&who) == "them" {
            who.replace("them", "they")
        } else {
            who
        };
        format!("{who} {verb} {when} if able")
    }

    /// "Target creature attacks or blocks this turn if able": the two requirements, each of which
    /// applies on the turns when the creature could obey it.
    pub(in super::super) fn attacks_or_blocks(&mut self, effects: &[Effect]) -> Option<String> {
        let [
            Effect::ChangeRule {
                rule:
                    RuleChange {
                        what: Governed::MustAttack(attacker),
                        ..
                    },
                duration: Duration::EndOfTurn,
            },
            Effect::ChangeRule {
                rule:
                    RuleChange {
                        what: Governed::BlocksAnyIfAble(blocker),
                        ..
                    },
                duration: Duration::EndOfTurn,
            },
        ] = effects
        else {
            return None;
        };
        if attacker != blocker {
            return None;
        }
        let verbs = if self.is_plural(*attacker) {
            "attack or block"
        } else {
            "attacks or blocks"
        };
        Some(format!(
            "{} {verbs} this turn if able",
            self.objects(*attacker)
        ))
    }

    /// "Each creature attacks each combat if able and attacks a player other than you if able",
    /// where `who` is "you".
    pub(super) fn attacks_others(&mut self, objects: Objects, who: &str) -> String {
        let creatures = if let Objects::All { zone, filter } = objects {
            let kind = Kind::of_zone(zone);
            format!("each {}", self.noun(filter, kind).singular(kind))
        } else {
            self.objects(objects)
        };
        format!(
            "{creatures} attacks each combat if able and attacks a player other than {who} if able"
        )
    }

    /// "Target creature blocks it if able", said with its duration where an effect starts it
    /// (`change_rule`).
    pub(super) fn blocks_if_able(&mut self, what: Governed) -> String {
        let Governed::BlocksIfAble {
            blockers,
            attackers,
        } = what
        else {
            return String::new();
        };
        let verb = if self.is_plural(blockers) {
            "block"
        } else {
            "blocks"
        };
        let blockers = self.objects(blockers);
        format!("{blockers} {verb} {} if able", self.objects(attackers))
    }

    /// "Target creature defending player controls blocks it this combat if able." of a trigger in
    /// combat, and "Target creature blocks target creature this turn if able." of a spell or
    /// activated ability.
    pub(in super::super) fn blocks_one_this_turn(&mut self, what: Governed) -> String {
        let Governed::BlocksIfAble {
            blockers,
            attackers,
        } = what
        else {
            return String::new();
        };
        let verb = if self.is_plural(blockers) {
            "block"
        } else {
            "blocks"
        };
        let blockers = self.objects(blockers);
        let (attackers, when) = if what.blocks_every_attacker() {
            ("each attacking creature".to_owned(), "this turn")
        } else if self.trigger.is_none() {
            (self.objects(attackers), "this turn")
        } else if attackers == Objects::This {
            ("it".to_owned(), "this combat")
        } else {
            (self.objects(attackers), "this combat")
        };
        format!("{blockers} {verb} {attackers} {when} if able")
    }

    /// "Each creature attacks this turn if able", of every creature there is, "those creatures
    /// attack this turn if able", "creatures target opponent controls attack this turn if able",
    /// and "target creature can block an additional creature this turn".
    pub(in crate::render) fn combat_change_this_turn(
        &mut self,
        rule: &RuleChange,
    ) -> Option<String> {
        if let Some(chosen) = self.chosen_combat_this_turn(rule) {
            return Some(chosen);
        }
        let what = rule.what;
        if let Governed::BlockCostBy(_) = what {
            return Some(format!("this turn, {}", self.rule_change(rule)));
        }
        if let Some(blocks) = self.all_block_this_turn(what) {
            return Some(blocks);
        }
        if let Governed::BlockAdditional(blockers, more) = what {
            let text = self.blocks_more(blockers, Some(more));
            return Some(text.replace("each combat", "this turn"));
        }
        let Governed::MustAttack(objects) = what else {
            return None;
        };
        // The filter's "you" is the player the effect is for.
        if let Players::Target(_) = rule.players {
            let theirs = format!("{} controls", self.player(rule.players));
            let text = self.attacks_if_able(objects, "this turn");
            return Some(text.replacen("you control", &theirs, 1));
        }
        let every = |group: Group| group.filter == Filter::Types(Types::CREATURE);
        if what.group().is_some_and(every) {
            return Some("each creature attacks this turn if able".to_owned());
        }
        (objects == Objects::Those && self.is_plural(objects))
            .then(|| "those creatures attack this turn if able".to_owned())
    }

    /// "This creature can block an additional creature each combat.", or with no number "This
    /// creature can block any number of creatures."
    pub(super) fn blocks_more(&mut self, blockers: Objects, more: Option<u8>) -> String {
        // "Each creature you control can block an additional creature each combat."
        let blockers = if let Objects::All { zone, filter } = blockers {
            let kind = Kind::of_zone(zone);
            format!("each {}", self.noun(filter, kind).singular(kind))
        } else {
            self.objects(blockers)
        };
        match more {
            None => format!("{blockers} can block any number of creatures"),
            Some(1) => format!("{blockers} can block an additional creature each combat"),
            Some(more) => {
                let more = number(more);
                format!("{blockers} can block an additional {more} creatures each combat")
            }
        }
    }

    /// "This creature can block an additional creature each combat for each Equipment attached to
    /// this creature."
    pub(super) fn blocks_counted(&mut self, blockers: Objects, more: Amount) -> String {
        if let Amount::Count(counted) = more {
            let one = self.blocks_more(blockers, Some(1));
            return format!("{one} for each {}", self.one_of_counted(*counted));
        }
        let some = self.blocks_more(blockers, Some(1));
        let some = some.replace("an additional creature", "an additional X creatures");
        format!("{some}, where X is {}", self.amount(more))
    }

    /// "This creature can't block this combat.", "this creature can't attack those players or
    /// planeswalkers they control this combat."
    pub(in crate::render) fn block_ban_this_combat(
        &mut self,
        rule: &RuleChange,
        duration: Duration,
    ) -> Option<String> {
        let bans = matches!(
            (rule.what, rule.when, duration),
            (
                Governed::Block(_) | Governed::AttackPlayersOrPlaneswalkers(..),
                When::Never,
                Duration::EndOfCombat
            ) | (
                Governed::CombatLimit { .. },
                When::AsUsual,
                Duration::EndOfCombat
            )
        );
        bans.then(|| format!("{} this combat", self.rule_change(rule)))
    }

    /// "Count the number of +1/+1 counters on creatures you control. Creatures your opponents
    /// control with power less than or equal to that number can't block this turn.": the number is
    /// counted once, as the effect begins, which its own sentence says.
    pub(in crate::render) fn counted_block_ban(
        &mut self,
        rule: &RuleChange,
    ) -> Option<Vec<String>> {
        let (Governed::Block(_), When::Never) = (rule.what, rule.when) else {
            return None;
        };
        let amount = *rule.what.started_group()?.reads_amount()?;
        let number = self.amount(amount);
        let ban = self.block_ban_this_turn(rule)?;
        Some(vec![
            format!("count {number}"),
            ban.replacen(&number, "that number", 1),
        ])
    }

    /// "Other creatures that player controls", of a ban on the creatures of a target's controller
    /// that leaves the target out ([`Governed::spared_target`]), or "other creatures they
    /// control", of one on a target player's that leaves out the one chosen.
    fn others_that_player_controls(&mut self, rule: &RuleChange) -> Option<String> {
        let whose = match (rule.players, rule.what.spared_target()?) {
            (Players::ControllerOf(Objects::Target(_)), _) => "that player controls",
            (Players::Target(_), Objects::Those) => "they control",
            _ => return None,
        };
        let others = self.all_but_the_target(rule)?;
        Some(format!("other {others} {whose}"))
    }

    /// The plural of what a ban that leaves a target out ([`Governed::spared_target`]) says of the
    /// others, if it is one thing: "creatures".
    fn all_but_the_target(&mut self, rule: &RuleChange) -> Option<String> {
        rule.what.spared_target()?;
        let Filter::All(parts) = rule.what.started_group()? else {
            return None;
        };
        let mut said = (parts.iter())
            .filter(|part| !part.spares_a_target() && **part != Filter::Whose(&Players::You));
        let (what, None) = (said.next()?, said.next()) else {
            return None;
        };
        Some(self.noun(*what, Kind::Permanent).plural(Kind::Permanent))
    }

    /// "It can't be blocked this turn.", "Target creature can't block this turn." and "Other
    /// creatures can't attack this turn."
    pub(in crate::render) fn block_ban_this_turn(&mut self, rule: &RuleChange) -> Option<String> {
        if let Governed::BeBlocked(attackers) = rule.what {
            let attackers = self.banned_creatures(attackers);
            return Some(format!("{attackers} can't be blocked this turn"));
        }
        if let (Governed::Block(blockers), When::Never) = (rule.what, rule.when) {
            if let Some(others) = self.others_that_player_controls(rule) {
                return Some(format!("{others} can't block this turn"));
            }
            // "Each creature with toughness greater than its power" compares each with itself.
            if let Some(group) = rule.what.group() {
                let creature = self.noun(group.filter, Kind::Permanent);
                let one = creature.singular(Kind::Permanent);
                if one.contains(" its ") {
                    return Some(format!("each {one} can't block this turn"));
                }
            }
            let mut blockers = self.banned_creatures(blockers);
            // "Creatures that player controls", of a change that is for that player, whose
            // filter reads them as "yours".
            if rule.players == Players::ThatPlayer {
                blockers = blockers.replace("you control", "that player controls");
            }
            return Some(format!("{blockers} can't block this turn"));
        }
        // "Other creatures can't attack this turn", of all but the target.
        if let (Governed::Attack(_), When::Never, Players::You) =
            (rule.what, rule.when, rule.players)
        {
            let others = self.all_but_the_target(rule)?;
            return Some(format!("other {others} can't attack this turn"));
        }
        None
    }
}

/// "Each opponent must attack you or a planeswalker you control with at least one creature each
/// combat if able" ([`Governed::MustAttackYouOrPlaneswalkers`]).
pub(super) fn must_attack_you(who: &str) -> String {
    format!(
        "{who} must attack you or a planeswalker you control with at least one creature each \
         combat if able"
    )
}

/// "Each opponent must attack with at least one creature each combat if able"
/// ([`Governed::AtLeastOneAttacker`]).
pub(super) fn must_attack_with_one(who: &str) -> String {
    format!("{who} must attack with at least one creature each combat if able")
}
