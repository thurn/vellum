//! Clauses that more than one rule change's template uses: whose activated abilities, how many
//! creatures can attack or block, which can't attack, and a list of zones.

use crate::ability::Behavior;
use crate::characteristics::Types;
use crate::continuous::{Duration, Governed, Named, RuleChange, When};
use crate::effect::{Effect, Objects, Players};
use crate::filter::Filter;
use crate::render::Ctx;
use crate::render::filters::Kind;
use crate::render::words::number;
use crate::trigger::TriggerEvent;

/// "This creature can't block" and "creatures can't attack you": of the creatures, which can't do
/// `what`, or can at a changed time.
pub(super) fn banned(creatures: &str, what: &str, when: When) -> String {
    match when {
        When::Never => format!("{creatures} can't {what}"),
        When::OnlyAsSorcery
        | When::OnlyOnOwnTurn
        | When::AsInstant
        | When::AsUsual
        | When::Optionally => format!("{creatures} can {what} only at a changed time"),
    }
}

impl Ctx {
    /// "Your opponents can't cast spells with the same mana value as that spell until your next
    /// turn", and "that creature's owner can't cast spells with the same name as that creature
    /// until your next turn".
    pub(in crate::render) fn stops_that_mana_value(
        &mut self,
        rule: &RuleChange,
        duration: Duration,
    ) -> Option<String> {
        let stops = matches!(rule.what, Governed::CastNamed(Named::FirstTarget))
            || matches!(rule.what, Governed::CastSpells(filter) if filter.is_mana_value_of_that_spell());
        if !stops || duration != Duration::UntilYourNextTurn {
            return None;
        }
        let clause = self
            .rule_change(rule)
            .replacen("each opponent", "your opponents", 1);
        Some(format!("{clause} until your next turn"))
    }

    /// "A nontoken permanent": one of the permanents `filter` accepts, whose names can't be used.
    pub(super) fn a_permanent(&mut self, filter: crate::Filter) -> String {
        self.noun(filter, Kind::Permanent)
            .indefinite(Kind::Permanent)
    }

    /// The cards exiled with this object, whose names it stops being cast: "the exiled card" of one
    /// that exiles a card as it enters, and "a card exiled with this" of one whose ability can
    /// trigger again and exile more.
    pub(super) fn exiled_namesake(&self) -> String {
        let again = (self.face.into_iter().flat_map(|face| face.abilities)).any(|ability| {
            ability
                .trigger()
                .is_some_and(|trigger| trigger.event != TriggerEvent::Enters)
                && matches!(ability.body(), Behavior::Data(effect)
                    if effect.any(&|part| matches!(part, Effect::ExileLinked(_))))
        });
        if again {
            format!("a card exiled with {}", self.this)
        } else {
            "the exiled card".to_owned()
        }
    }
}

/// "Any player may cast Sliver spells as though they had flash": of `who`, and what they may do.
pub(super) fn with_flash(who: &str, what: &str) -> String {
    let who = if who == "each player" {
        "any player"
    } else {
        who
    };
    format!("{who} may {what} as though they had flash")
}

/// "Players can cast spells only during their own turns" ([`When::OnlyOnOwnTurn`]), of `players`, whom
/// `who` names otherwise, and what they do.
pub(super) fn only_on_own_turn(players: Players, who: &str, what: &str) -> String {
    let (who, whose) = if players == Players::You {
        ("you", "your turn")
    } else if players == Players::EachPlayer {
        ("players", "their own turns")
    } else {
        (who, "their own turns")
    };
    format!("{who} can {what} only during {whose}")
}

/// "You can cast only one more spell this turn" ([`Governed::MoreSpellsThisTurn`]), of `who`.
pub(super) fn only_more_spells(who: &str, more: u8) -> String {
    let spells = if more == 1 { "spell" } else { "spells" };
    format!(
        "{who} can cast only {} more {spells} this turn",
        number(more)
    )
}

/// "Spells with the chosen name can't be cast": of the spells, not of who would cast them. Of a name
/// chosen as an effect resolves, "opponents can't cast spells with the chosen name", of `who` for a
/// while, and of every player as of a static ability's. Of an exiled card's name, "your opponents can't cast spells with the same name as the
/// exiled card", which is `exiled`. So it is of the permanents a filter accepts, "players can't cast
/// spells with the same name as a nontoken permanent". Of the names of the creature the effect returned, "that
/// creature's owner can't cast spells with the same name as that creature".
pub(super) fn cast_named(named: Named, rule: &RuleChange, who: &str, exiled: &str) -> String {
    let spells = "spells with the chosen name";
    match (named, rule.when) {
        (Named::SpellChosen, _) if rule.players == Players::EachPlayer => {
            format!("{spells} can't be cast")
        }
        (Named::SpellChosen, _) => {
            let who = if rule.players == Players::EachOpponent {
                "opponents"
            } else {
                who
            };
            format!("{who} can't cast {spells}")
        }
        (Named::FirstTarget, _) => {
            format!("{who} can't cast spells with the same name as that creature")
        }
        (Named::ExiledWithThis, _) => {
            let who = if rule.players == Players::EachOpponent {
                "your opponents"
            } else {
                who
            };
            format!("{who} can't cast spells with the same name as {exiled}")
        }
        (Named::OfPermanent(_) | Named::NonbasicOfPermanent(_), _) => {
            format!(
                "{} can't cast spells with the same name as {exiled}",
                every_player(who)
            )
        }
        // "Your opponents can't cast spells with the chosen name" says who.
        (Named::Chosen, When::Never) if rule.players == Players::EachOpponent => {
            format!("your opponents can't cast {spells}")
        }
        (Named::Chosen, When::Never) => format!("{spells} can't be cast"),
        (
            Named::Chosen,
            When::OnlyAsSorcery
            | When::OnlyOnOwnTurn
            | When::AsInstant
            | When::AsUsual
            | When::Optionally,
        ) => format!("{spells} can be cast only at a changed time"),
    }
}

/// "Players" for "each player" at the start of a clause that says what they can't do.
fn every_player(who: &str) -> &str {
    if who == "each player" { "players" } else { who }
}

/// "Players can't play nonbasic lands with the same name as a nontoken permanent", of the `lands`
/// whose names `named` says.
pub(super) fn play_lands_named(who: &str, lands: &str, named: &str) -> String {
    format!(
        "{} can't play {lands} with the same name as {named}",
        every_player(who)
    )
}

/// "Players can't get counters" and "enchanted player can't activate abilities that aren't mana
/// abilities or loyalty abilities", which the check accepts of every source alone.
pub(super) fn outright_ban(rule: &RuleChange, who: &str) -> String {
    let who = if rule.players == Players::EachPlayer {
        "players"
    } else {
        who
    };
    let what = if matches!(rule.what, Governed::GetAnyCounters) {
        "get counters"
    } else {
        "activate abilities that aren't mana abilities or loyalty abilities"
    };
    format!("{who} can't {what}")
}

/// "Activated abilities of sources with the chosen name can't be activated unless they're mana
/// abilities", "activated abilities of artifacts can't be activated": of the abilities, not of
/// who would activate them. `sources` says whose abilities they are.
pub(super) fn abilities_of(sources: &str, when: When, mana_abilities: bool) -> String {
    match (when, mana_abilities) {
        (When::Never, false) => {
            format!("{sources} can't be activated unless they're mana abilities")
        }
        (When::Never, true) => format!("{sources} can't be activated"),
        (
            When::OnlyAsSorcery
            | When::OnlyOnOwnTurn
            | When::AsInstant
            | When::AsUsual
            | When::Optionally,
            _,
        ) => {
            format!("{sources} can be activated only at a changed time")
        }
    }
}

/// "One creature", "two creatures".
pub(super) fn creatures_numbering(n: u8) -> String {
    let creatures = if n == 1 { "creature" } else { "creatures" };
    format!("{} {creatures}", number(n))
}

/// "Each opponent can't block with more than one creature": [`combat_limit`] of the creatures of the
/// players `who`, each apart from the others.
pub(super) fn limit_of(who: &str, attackers: Option<u8>, blockers: Option<u8>) -> String {
    let limits: Vec<String> = [(attackers, "attack"), (blockers, "block")]
        .into_iter()
        .filter_map(|(n, verb)| {
            n.map(|n| format!("{verb} with more than {}", creatures_numbering(n)))
        })
        .collect();
    format!("{who} can't {}", limits.join(" or "))
}

/// "No more than one creature can attack each combat", "no more than two creatures can block
/// each combat" ([CR 508.1c](https://yawgatog.com/resources/magic-rules/#R5081c)).
pub(super) fn combat_limit(attackers: Option<u8>, blockers: Option<u8>) -> String {
    let limit = |n: u8, verb: &str| {
        let creatures = creatures_numbering(n);
        format!("no more than {creatures} can {verb} each combat")
    };
    let limits: Vec<String> = [(attackers, "attack"), (blockers, "block")]
        .into_iter()
        .filter_map(|(n, verb)| n.map(|n| limit(n, verb)))
        .collect();
    if limits.is_empty() {
        "creatures attack and block as usual".to_owned()
    } else {
        limits.join(" and ")
    }
}

pub(super) fn zone_list(zones: crate::ZoneSet, conjunction: &str) -> String {
    use crate::Zone;

    let names: Vec<_> = [Zone::Graveyard, Zone::Library]
        .into_iter()
        .chain(
            zones
                .iter()
                .filter(|zone| !matches!(zone, Zone::Graveyard | Zone::Library)),
        )
        .filter(|&zone| zones.contains(zone))
        .map(|zone| match zone {
            Zone::Graveyard => "graveyards".to_owned(),
            Zone::Library => "libraries".to_owned(),
            Zone::Hand => "hands".to_owned(),
            Zone::Battlefield
            | Zone::Exile
            | Zone::Stack
            | Zone::Nowhere
            | Zone::Merged
            | Zone::Outside
            | Zone::Ante
            | Zone::Command => crate::render::words::zone_name(zone).to_owned(),
        })
        .collect();
    crate::render::words::list(&names, conjunction)
}

impl Ctx {
    /// "All permanents you control phase out" ([CR 702.26b]): the permanents are the subject.
    ///
    /// [CR 702.26b]: https://yawgatog.com/resources/magic-rules/#R70226b
    pub(in crate::render) fn phase_out(&mut self, objects: Objects) -> String {
        let phase = if self.is_plural(objects) {
            "phase"
        } else {
            "phases"
        };
        format!("{} {phase} out", self.objects(objects))
    }

    /// "Target creature phases out until this enchantment leaves the battlefield", and with `tapped`
    /// the sentence "Tap that creature as it phases in this way."
    pub(in crate::render) fn phase_out_until_this_leaves(
        &mut self,
        objects: Objects,
        tapped: bool,
    ) -> Vec<String> {
        let clause = self.phase_out(objects);
        let mut text = format!("{clause} until {} leaves the battlefield", self.this);
        if tapped {
            let (what, does) = if self.is_plural(objects) {
                ("those creatures", "they phase")
            } else {
                ("that creature", "it phases")
            };
            text = format!("{text}. Tap {what} as {does} in this way");
        }
        vec![text]
    }

    /// "That permanent phases in" ([`vellum_card::KeywordEffect::PhaseIn`]).
    pub(in crate::render) fn phase_in(&mut self, objects: Objects) -> String {
        let phase = if self.is_plural(objects) {
            "phase"
        } else {
            "phases"
        };
        format!("{} {phase} in", self.objects(objects))
    }

    /// "Simultaneously, all phased-out creatures phase in and all creatures with phasing phase out"
    /// ([`vellum_card::KeywordEffect::PhaseSwap`]).
    pub(in crate::render) fn phase_swap(&mut self, filter: Filter) -> String {
        let those = self.noun(filter, Kind::Permanent).plural(Kind::Permanent);
        format!(
            "simultaneously, all phased-out {those} phase in and all {those} with phasing phase out"
        )
    }

    /// "Creatures you control can't attack", "creatures without flying can't block this turn": a
    /// rule about a set names it without "all".
    pub(in crate::render) fn banned_creatures(&mut self, creatures: Objects) -> String {
        match creatures {
            Objects::All { filter, .. } => {
                self.noun(filter, Kind::Permanent).plural(Kind::Permanent)
            }
            Objects::Other(&Objects::All { filter, .. }) => {
                let others = self.noun(filter, Kind::Permanent).plural(Kind::Permanent);
                format!("other {others}")
            }
            _ => self.objects(creatures),
        }
    }

    /// [`Self::banned_creatures`] of the player an effect targets: "creatures that player controls".
    pub(in crate::render) fn banned_creatures_of(
        &mut self,
        players: Players,
        creatures: Objects,
    ) -> String {
        let banned = self.banned_creatures(creatures);
        if let Players::Target(_) = players {
            format!("{banned} {} controls", self.player(players))
        } else {
            banned
        }
    }

    /// "This creature can't attack" or "each opponent who cast a spell this turn can't attack
    /// with creatures" ([CR 508.1c](https://yawgatog.com/resources/magic-rules/#R5081c)).
    pub(super) fn attack_restriction(
        &mut self,
        players: Players,
        attackers: Objects,
        when: When,
    ) -> String {
        // "Except for creatures named Akron Legionnaire and artifact creatures, creatures you
        // control can't attack."
        if let Objects::All {
            filter:
                Filter::All(
                    &[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::Not(&Filter::Named(name)),
                        Filter::Not(&Filter::Types(Types::ARTIFACT)),
                    ],
                ),
            ..
        } = attackers
            && players == Players::You
            && when == When::Never
        {
            return format!(
                "except for creatures named {name} and artifact creatures, creatures you \
                 control can't attack"
            );
        }
        let creatures = self.banned_creatures(attackers);
        if players != Players::You && when == When::Never {
            let who = self.player(players);
            return format!("{who} can't attack with {creatures}");
        }
        match when {
            When::Never => format!("{creatures} can't attack"),
            When::OnlyAsSorcery
            | When::OnlyOnOwnTurn
            | When::AsInstant
            | When::AsUsual
            | When::Optionally => {
                format!("{creatures} can attack only at a changed time")
            }
        }
    }

    /// "They can't attack you or planeswalkers you control", of an ability that triggers on
    /// something an opponent does ([`crate::Governed::BeAttackedWithPlaneswalkers`]).
    pub(super) fn protected_from_attack(&self, who: &str) -> String {
        let theirs = self
            .trigger
            .is_some_and(|trigger| trigger.whose == Players::EachOpponent);
        let attackers = if theirs { "they" } else { "creatures" };
        format!("{attackers} can't attack {who} or planeswalkers {who} control")
    }

    /// "Creatures they control can't attack Jaces you control"
    /// ([`crate::Governed::CantAttackMatchingPlaneswalkers`]).
    pub(super) fn planeswalkers_protected(&mut self, what: Governed, who: &str) -> String {
        let Governed::CantAttackMatchingPlaneswalkers { attackers, subtype } = what else {
            unreachable!("a rule about attacking some planeswalkers");
        };
        let theirs = if attackers == Players::ThatPlayer {
            "they".to_owned()
        } else {
            self.player(attackers)
        };
        let kind = Kind::Permanent;
        let walkers = self
            .noun(crate::Filter::Subtype(subtype), kind)
            .plural(kind);
        format!("creatures {theirs} control can't attack {walkers} {who} control")
    }

    /// "If one or more opponents had the highest result, this creature can't attack those players or
    /// planeswalkers they control", of an effect that names the players it bars.
    pub(super) fn cant_attack_players(&mut self, attackers: Objects, attacked: Players) -> String {
        let creatures = self.objects(attackers);
        if attacked == Players::HighestRollers {
            return format!(
                "if one or more opponents had the highest result, {creatures} can't attack those \
                 players or planeswalkers they control"
            );
        }
        let who = self.player(attacked);
        format!("{creatures} can't attack {who} or planeswalkers they control")
    }

    /// "Each creature that's enchanted by an Aura you control can't attack you or planeswalkers
    /// you control.": of the creatures, and of `who` as what they may not attack.
    pub(super) fn attack_you_restriction(
        &mut self,
        attackers: Objects,
        (who, theirs): (&str, &str),
        when: When,
    ) -> String {
        let creatures = if let Objects::All { filter, .. } = attackers {
            let each = self.noun(filter, Kind::Permanent).each_one(Kind::Permanent);
            format!("each {each}")
        } else if attackers == Objects::Those {
            "each of those creatures".to_owned()
        } else {
            self.objects(attackers)
        };
        let attacked = format!("{who} or {theirs} {who} control");
        match when {
            When::Never => format!("{creatures} can't attack {attacked}"),
            When::OnlyAsSorcery
            | When::OnlyOnOwnTurn
            | When::AsInstant
            | When::AsUsual
            | When::Optionally => {
                format!("{creatures} can attack {attacked} only at a changed time")
            }
        }
    }
}
