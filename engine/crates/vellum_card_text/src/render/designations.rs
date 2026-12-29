//! Ability words, Class level bars, Case keywords, Saga chapter numerals and dungeon rooms.

use super::Ctx;
use super::abilities::sentences;
use super::words::{capitalized, keywords};
use crate::{
    Ability, Amount, Behavior, CastFace, CastTerms, Comparison, Condition, Designation, Duration,
    Effect, Filter, Modification, Objects, Players, Regeneration, Room, Stat, StatValue,
};

impl Ctx {
    /// "Lieutenant — As long as you control your commander, this creature gets +2/+2 and other
    /// creatures you control get +2/+2 and have trample.": a lieutenant's bonus and what it
    /// gives others, two static abilities of one paragraph under one condition, which is said
    /// once.
    pub(super) fn lieutenant_bonus(
        &mut self,
        before: &Ability,
        ability: &Ability,
    ) -> Option<String> {
        if before.designation() != Designation::Lieutenant || !ability.shares_paragraph() {
            return None;
        }
        let (bonus, shared) = before.layer().zip(ability.layer())?;
        let condition = bonus.condition?;
        if shared.condition != Some(condition) {
            return None;
        }
        self.begin(&[], None);
        let first = self.layered(bonus);
        let second = self.layered(shared);
        let condition = self.condition(condition);
        let text = super::words::sentence(&format!("as long as {condition}, {first} and {second}"));
        Some(self.apply_designation(before, text))
    }

    pub(super) fn apply_designation(&mut self, ability: &Ability, text: String) -> String {
        match ability.designation() {
            Designation::Solved => format!("Solved — {text}"),
            Designation::Infinity => format!("∞ — {text}"),
            Designation::Imprint => format!("Imprint — {text}"),
            Designation::Landfall => format!("Landfall — {text}"),
            Designation::Enrage => format!("Enrage — {text}"),
            Designation::Inspired => format!("Inspired — {text}"),
            Designation::Coven => format!("Coven — {text}"),
            Designation::Corrupted => format!("Corrupted — {text}"),
            Designation::Undergrowth => format!("Undergrowth — {text}"),
            Designation::Magecraft => format!("Magecraft — {text}"),
            Designation::Valiant => format!("Valiant — {text}"),
            Designation::Battalion => format!("Battalion — {text}"),
            Designation::Heroic => format!("Heroic — {text}"),
            Designation::Lieutenant => format!("Lieutenant — {text}"),
            Designation::Eminence => format!("Eminence — {text}"),
            Designation::Domain => format!("Domain — {text}"),
            Designation::Strive => format!("Strive — {text}"),
            Designation::MaxSpeed => format!("Max speed — {text}"),
            Designation::Revolt => self
                .revolt_alternative(ability)
                .unwrap_or_else(|| format!("Revolt — {text}")),
            // Pack tactics is no designation: its condition alone tells such an ability.
            Designation::None
                if matches!(
                    ability.condition(),
                    Some(Condition::AttackedWithTotalPower(..))
                ) && !ability.condition_at_trigger_only() =>
            {
                format!("Pack tactics — {text}")
            }
            // Void is no designation: its condition alone tells a void ability
            // ([`Condition::VOID`]).
            Designation::None
                if ability.condition() == Some(&Condition::VOID) || unless_void(ability) =>
            {
                format!("Void — {text}")
            }
            // Nor is secret council. A Saga's chapters have no ability word, whatever they do.
            Designation::None
                if ability.votes_in_secret() && ability.chapter_numbers().is_none() =>
            {
                format!("Secret council — {text}")
            }
            // Nor is council's dilemma: each vote of its ability adds to what is done.
            Designation::None
                if ability.vote_options().is_some() && ability.chapter_numbers().is_none() =>
            {
                format!("Council's dilemma — {text}")
            }
            // Nor is will of the council: its votes go to what the most of them name.
            Designation::None if ability.votes_for_objects() => {
                format!("Will of the council — {text}")
            }
            // The anchor word is printed with the face's text alone: the stack shows the ability
            // without it ([`super::card`]).
            Designation::None
            | Designation::LevelUp(_)
            | Designation::AtLevel(_)
            | Designation::Anchor(_)
            | Designation::ToSolve
            | Designation::Siege => text,
        }
    }

    /// A resolution threshold that revolt replaces uses a second sentence with "instead".
    fn revolt_alternative(&mut self, ability: &Ability) -> Option<String> {
        let Behavior::Data(Effect::If {
            condition:
                revolt @ Condition::Compare(
                    Amount::Tally(_, crate::Tally::PermanentsLeft, crate::Span::ThisTurn),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
            then:
                Effect::If {
                    condition:
                        Condition::Is(
                            revolt_target,
                            Filter::Stat {
                                stat: Stat::ManaValue,
                                cmp: Comparison::AtMost,
                                value: StatValue::Number(revolt_limit),
                            },
                        ),
                    then:
                        Effect::Destroy {
                            objects: revolt_object,
                            regeneration: Regeneration::Allowed,
                        },
                    otherwise: None,
                },
            otherwise:
                Some(Effect::If {
                    condition:
                        Condition::Is(
                            base_target,
                            Filter::Stat {
                                stat: Stat::ManaValue,
                                cmp: Comparison::AtMost,
                                value: StatValue::Number(base_limit),
                            },
                        ),
                    then:
                        base_effect @ Effect::Destroy {
                            objects: base_object,
                            regeneration: Regeneration::Allowed,
                        },
                    otherwise: None,
                }),
        }) = ability.body()
        else {
            return None;
        };
        if revolt_target != base_target
            || base_object != base_target
            || revolt_object != revolt_target
        {
            return None;
        }
        self.begin(ability.targets(), ability.trigger());
        let clause = self.effect(base_effect).pop()?;
        let (verb, noun) = clause.split_once(" target ")?;
        let revolt = self.condition(*revolt);
        Some(format!(
            "{} if it has mana value {base_limit} or less. Revolt — {} that {noun} if it has mana value {revolt_limit} or less instead if {revolt}.",
            capitalized(&clause),
            capitalized(verb),
        ))
    }

    pub(super) fn designation_paragraph(&mut self, ability: &Ability) -> Option<String> {
        match ability.designation() {
            Designation::LevelUp(level) => {
                Some(format!("{}: Level {level}", self.cost_text(ability.cost())))
            }
            Designation::ToSolve => {
                let condition = ability
                    .condition()
                    .expect("a Case solves under a condition");
                Some(format!(
                    "To solve — {}.",
                    capitalized(&self.condition(*condition))
                ))
            }
            Designation::None
            | Designation::AtLevel(_)
            | Designation::Anchor(_)
            | Designation::Solved
            | Designation::Infinity
            | Designation::Imprint
            | Designation::Revolt
            | Designation::Landfall
            | Designation::Enrage
            | Designation::Inspired
            | Designation::Coven
            | Designation::Corrupted
            | Designation::Undergrowth
            | Designation::Magecraft
            | Designation::Valiant
            | Designation::Battalion
            | Designation::Heroic
            | Designation::Lieutenant
            | Designation::Eminence
            | Designation::Domain
            | Designation::Strive
            | Designation::MaxSpeed
            | Designation::Siege => None,
        }
    }

    pub(super) fn completed_dungeon(
        &mut self,
        players: Players,
        name: &str,
        negated: bool,
    ) -> String {
        let have = match (players == Players::You, negated) {
            (true, false) => "'ve",
            (false, false) => " has",
            (true, true) => " haven't",
            (false, true) => " hasn't",
        };
        format!("{}{have} completed {name}", self.player(players))
    }

    /// What is kept of players themselves: "your speed", "the number of differently named dungeons
    /// you've completed".
    pub(super) fn marked(&mut self, amount: Amount) -> String {
        if let Amount::CompletedDungeonsDistinct(players) = amount {
            let who = self.has_completed(players);
            return format!("the number of differently named dungeons {who}");
        }
        let Amount::Speed(players) = amount else {
            unreachable!("an amount kept of players themselves");
        };
        format!("{} speed", self.possessive(players))
    }

    /// Who has cast the commanders an amount counts ([`crate::Amount::CommanderCasts`]): "you've cast
    /// your commander from the command zone this game", "they've cast a commander from ...".
    pub(super) fn has_cast_commander(&mut self, players: Players) -> String {
        let who = if players == Players::You {
            "you've cast your".to_owned()
        } else if matches!(players, Players::Target(_)) {
            "they've cast a".to_owned()
        } else {
            format!("{} has cast a", self.player(players))
        };
        format!("{who} commander from the command zone this game")
    }

    /// Who completed the dungeons an amount counts: "you've completed", "that player has
    /// completed" ([`crate::Amount::CompletedDungeonsDistinct`]).
    pub(super) fn has_completed(&mut self, players: Players) -> String {
        let have = if players == Players::You {
            "'ve"
        } else {
            " has"
        };
        format!("{}{have} completed", self.player(players))
    }

    /// A room of a dungeon: its name, its effect, and the rooms it leads to, as its card
    /// prints them: "Forge — Put two +1/+1 counters on target creature. (Leads to: Trap!,
    /// Arena)". The trigger every room has is not printed (see CR 309.4c).
    pub(super) fn room(&mut self, room: &Room, ability: &Ability) -> String {
        let clauses = self.room_clauses(ability.body());
        let text = format!("{} — {}", room.name, sentences(&clauses));
        if room.is_bottommost() {
            return text;
        }
        format!("{text} (Leads to: {})", room.leads_to.join(", "))
    }

    /// A room prints closely related actions together, with its earlier cards named by pronoun.
    fn room_clauses(&mut self, body: Behavior) -> Vec<String> {
        let Behavior::Data(Effect::Sequence(effects)) = body else {
            return self.body(body);
        };
        match *effects {
            [
                exile @ Effect::Exile(Objects::LibraryTop { count, .. }),
                Effect::PermitCast {
                    player: Players::You,
                    cards: Objects::Those,
                    duration: Duration::Indefinite,
                    terms,
                },
            ] if !matches!(count, Amount::Fixed(0 | 1)) && *terms == CastTerms::PLAIN.played() => {
                let mut clauses = self.effect(exile);
                clauses.push("you may play them".to_owned());
                return clauses;
            }
            [
                draw @ Effect::Draw {
                    player: Players::You,
                    count: Amount::Fixed(count),
                },
                Effect::Reveal(Objects::Those),
                Effect::MayCast {
                    player: Players::You,
                    card: Objects::Those,
                    terms: CastTerms { free: true, .. },
                    free_below: None,
                    copy: false,
                    face: CastFace::Up,
                    within_x: false,
                    any_number: false,
                    instead: None,
                },
            ] if *count > 1 => {
                let mut clauses = self.effect(draw);
                clauses[0].push_str(" and reveal them");
                clauses.push("you may cast one of them without paying its mana cost".to_owned());
                return clauses;
            }
            [
                discard @ Effect::Discard {
                    player: Players::You,
                    ..
                },
                sacrifice @ Effect::SacrificeChosen {
                    player: Players::You,
                    distinct_types,
                    ..
                },
            ] if !distinct_types.is_empty() => {
                let mut clauses = self.effect(discard);
                let sacrifice = self.effect(sacrifice);
                clauses[0].push_str(" and ");
                clauses[0].push_str(&sacrifice[0]);
                return clauses;
            }
            _ => {}
        }
        self.body(body)
    }

    /// A leveler's level symbol and what it gives, a line each (see CR 711.2a): the symbol
    /// as LEVEL 2-6 or LEVEL 7+, then the base power and toughness, then each ability.
    pub(super) fn level_symbol_paragraph(&mut self, ability: &Ability) -> Option<String> {
        let layer = ability.layer()?;
        let (from, to) = layer.level_band()?;
        let mut lines = vec![match to {
            Some(to) => format!("LEVEL {from}-{to}"),
            None => format!("LEVEL {from}+"),
        }];
        for &modification in layer.modifications {
            let line =
                if let Modification::SetBasePt(Amount::Fixed(p), Amount::Fixed(t)) = modification {
                    format!("{p}/{t}")
                } else if let Modification::AddKeywords(set) = modification {
                    capitalized(&keywords(set).join(", "))
                } else if let Modification::AddProtection(from) = modification {
                    capitalized(&self.protection(from, super::protection::SaidBy::Static))
                } else if let Modification::Grant(ix) = modification {
                    // A level symbol's abilities are printed bare, each its own paragraph.
                    match self.face.and_then(|face| face.grants.get(ix.index())) {
                        Some(granted) => self.paragraph(granted),
                        None => "[granted ability]".to_owned(),
                    }
                } else {
                    "[unsupported level symbol part]".to_owned()
                };
            lines.push(line);
        }
        Some(lines.join("\n"))
    }
}

impl Ctx {
    /// A leveler's level symbol or a station card's station symbol and what it gives.
    pub(super) fn symbol_paragraph(&mut self, ability: &Ability) -> Option<String> {
        (self.level_symbol_paragraph(ability)).or_else(|| self.station_symbol_paragraph(ability))
    }

    /// A station symbol and what it gives, as Warmaker Gunship's "6+ | Flying" says: the symbol,
    /// then each keyword and granted ability, a line each (see CR 722.2a). The creature type and P/T it gives are
    /// printed beside the text box, not in it.
    pub(super) fn station_symbol_paragraph(&mut self, ability: &Ability) -> Option<String> {
        let layer = ability.layer()?;
        let n = layer.station_threshold()?;
        let mut lines = Vec::new();
        let mut extra = Vec::new();
        for &modification in layer.modifications {
            if let Modification::AddTypes(_) | Modification::SetBasePt(..) = modification {
                continue;
            }
            if let Modification::ModifyPtBy {
                power,
                toughness,
                signs,
            } = modification
            {
                let change = self.pt_by(*power, *toughness, signs);
                extra.push(format!("{} gets {change}.", capitalized(&self.this)));
                continue;
            }
            let line = if let Modification::AddKeywords(set) = modification {
                capitalized(&keywords(set).join(", "))
            } else if let Modification::Grant(ix) = modification {
                match self.face.and_then(|face| face.grants.get(ix.index())) {
                    Some(granted) => self.paragraph(granted),
                    None => "[granted ability]".to_owned(),
                }
            } else {
                "[unsupported station symbol part]".to_owned()
            };
            lines.push(line);
        }
        let mut paragraph = format!("{n}+ | {}", lines.join("\n"));
        for line in extra {
            paragraph.push('\n');
            paragraph.push_str(&line);
        }
        Some(paragraph)
    }
}

/// Chapter symbols use Roman numerals (see [CR 715.2a]).
///
/// [CR 715.2a]: https://yawgatog.com/resources/magic-rules/#R7152a
pub(super) fn roman(number: u8) -> String {
    let mut number = number;
    let mut text = String::new();
    for (value, symbol) in [
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ] {
        while number >= value {
            text.push_str(symbol);
            number -= value;
        }
    }
    text
}

impl Ctx {
    /// [`Effect::ChangeSpeed`]: "your speed increases by 1", or "reduce that opponent's speed
    /// by 1".
    pub(super) fn speed_change(&mut self, player: Players, by: i8) -> String {
        let speed = self.speed_owner(player);
        if by < 0 {
            // No effect reduces a speed below 1, which Oracle text says after the reduction.
            let whose = if player == Players::You {
                "your"
            } else {
                "their"
            };
            format!(
                "reduce {speed} speed by {}. this effect can't reduce {whose} speed below 1",
                by.unsigned_abs()
            )
        } else {
            format!("{speed} speed increases by {by}")
        }
    }

    /// Whose speed: "your", or "that opponent's" for the controller of a target that only an
    /// opponent can control.
    pub(super) fn speed_owner(&mut self, player: Players) -> String {
        if let Players::ControllerOf(Objects::Target(n)) = player
            && self.opponents_target(n)
        {
            return "that opponent's".to_owned();
        }
        self.possessive(player)
    }
}

/// Whether the ability does something "unless" void is on, which its effect asks: Chorale of
/// the Void's "Void — At the beginning of your end step, sacrifice this Aura unless ...".
fn unless_void(ability: &Ability) -> bool {
    if let crate::Behavior::Data(crate::Effect::If { condition, .. }) = ability.body() {
        return *condition == Condition::Not(&Condition::VOID);
    }
    false
}

/// "Each opponent can't venture into the dungeon more than once each turn."
/// ([`crate::Governed::VentureCap`]), of `who`.
pub(super) fn venture_cap(who: &str, limit: u8) -> String {
    let times = match limit {
        1 => "once".to_owned(),
        2 => "twice".to_owned(),
        n => format!("{} times", super::words::number(n)),
    };
    format!("{who} can't venture into the dungeon more than {times} each turn")
}
