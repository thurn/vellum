//! Passages that exchange, compare or choose among permanents and cards, where Oracle text
//! says in one sentence what the definition does in several instructions.

use crate::effect::build::target_player;
use crate::effect::{
    Amount, ChoiceEffect, Comparison, Effect, Found, Objects, Players, Recipients, Regeneration,
};
use crate::filter::{Filter, StatValue};
use crate::ids::Zone;
use crate::{ChosenKind, Condition, Duration, Modification, Stat};

use crate::target::TargetSpec;

use super::Ctx;
use super::filters::Kind;
use super::words::{duration_suffix, list, number};

/// The type and stat of "[you choose your] creature with the greatest mana value": a choice of
/// one among `player`'s permanents tied for it.
fn greatest_of_own(effect: &Effect, player: Players) -> Option<(Filter, Stat)> {
    let Effect::Choose {
        player: chooser,
        among:
            Objects::InZoneOf {
                zone: Zone::Battlefield,
                players,
                filter: Filter::All([kind_of, Filter::GreatestOfController(stat, among)]),
            },
        prompt,
        optional: false,
        hidden: false,
    } = *effect
    else {
        return None;
    };
    (chooser == player
        && *players == player
        && *kind_of == Filter::Types(*among)
        && prompt.most == 1)
        .then_some((*kind_of, *stat))
}

/// The type and stat of "you and target player exchange control of the [type] you each control
/// with the greatest [stat]": yours chosen, then theirs, then the two exchanged.
fn exchanged_greatest(pick: &Effect, exchange: &Effect) -> Option<(Filter, Stat)> {
    let mine = greatest_of_own(pick, Players::You)?;
    let Effect::ForEachObject {
        objects: Objects::Those,
        effect:
            Effect::Sequence(
                [
                    theirs,
                    Effect::ExchangeControl(Objects::Each, Objects::Those),
                ],
            ),
    } = exchange
    else {
        return None;
    };
    (greatest_of_own(theirs, target_player())? == mine).then_some(mine)
}

/// How many of `among` each of `players` must control: "who controls six or more lands".
fn land_threshold(players: Players, among: Filter) -> Option<(Comparison, u8)> {
    let Players::Who(
        Players::EachPlayer,
        Condition::Compare(
            Amount::Count(Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All([counted, Filter::Whose(Players::You)]),
            }),
            comparison,
            Amount::Fixed(n),
        ),
    ) = players
    else {
        return None;
    };
    (*counted == among).then_some((*comparison, *n))
}

impl Ctx {
    /// "You and target player exchange control of the creature you each control with the
    /// greatest mana value. Then exchange control of artifacts the same way. If two or more
    /// permanents a player controls are tied for greatest, their controller chooses one of
    /// them."
    pub(super) fn greatest_exchanged(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [first, exchange, second, again] = effects else {
            return None;
        };
        let (kind_of, stat) = exchanged_greatest(first, exchange)?;
        let (then_of, then_stat) = exchanged_greatest(second, again)?;
        if stat != then_stat {
            return None;
        }
        let kind = Kind::Permanent;
        let one = self.noun(kind_of, kind).singular(kind);
        let many = self.noun(then_of, kind).plural(kind);
        let them = self.player(target_player());
        Some(vec![
            format!(
                "you and {them} exchange control of the {one} you each control with the \
                 greatest {}",
                stat.name()
            ),
            format!("then exchange control of {many} the same way"),
            "if two or more permanents a player controls are tied for greatest, their \
             controller chooses one of them"
                .to_owned(),
        ])
    }

    /// "Destroy the creature with the least power. It can't be regenerated. If two or more
    /// creatures are tied for least power, you choose one of them": a choice of one among
    /// those with the least, which asks nothing where there is only one. Also "~ deals 2
    /// damage to the creature with the least toughness."
    pub(super) fn least_one_chosen(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::Choose {
                player: Players::You,
                among:
                    Objects::All {
                        zone: Zone::Battlefield,
                        filter:
                            Filter::All(
                                [
                                    kind_of,
                                    Filter::Stat {
                                        stat,
                                        cmp: Comparison::AtMost,
                                        value:
                                            StatValue::Amount(Amount::Least(
                                                least,
                                                Objects::All {
                                                    zone: Zone::Battlefield,
                                                    filter: among,
                                                },
                                            )),
                                    },
                                ],
                            ),
                    },
                prompt,
                optional: false,
                hidden: false,
            },
            then,
        ] = effects
        else {
            return None;
        };
        if *stat != *least || *kind_of != *among || prompt.most != 1 {
            return None;
        }
        let kind = Kind::Permanent;
        let noun = self.noun(*kind_of, kind);
        let (one, many, stat) = (noun.singular(kind), noun.plural(kind), stat.name());
        let mut clauses = match *then {
            Effect::Destroy {
                objects: Objects::Those,
                regeneration: Regeneration::Forbidden,
            } => vec![
                format!("destroy the {one} with the least {stat}"),
                "it can't be regenerated".to_owned(),
            ],
            Effect::DealDamage {
                to: Recipients::Permanents(Objects::Those),
                amount: Amount::Fixed(damage),
            } => vec![format!(
                "{} deals {damage} damage to the {one} with the least {stat}",
                self.this
            )],
            _ => return None,
        };
        clauses.push(format!(
            "if two or more {many} are tied for least {stat}, you choose one of them"
        ));
        Some(clauses)
    }

    /// "Each player who controls six or more lands chooses five lands they control and
    /// sacrifices the rest. Each player who controls four or fewer lands may search their
    /// library for up to X basic land cards and put them onto the battlefield, where X is five
    /// minus the number of lands they control. Then each player who searched their library this
    /// way shuffles."
    pub(super) fn lands_balanced(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::Choice(ChoiceEffect::KeepAmountSacrificeRest {
                players: players @ Players::Who(..),
                among,
                count: Amount::Fixed(kept),
            }),
            Effect::ForEachPlayer {
                players: short,
                starting_with_you: _,
                effect:
                    Effect::May {
                        player: Players::ThatPlayer,
                        effect:
                            Effect::Search {
                                player: Players::ThatPlayer,
                                filter,
                                count:
                                    Amount::Difference(
                                        Amount::Fixed(most),
                                        Amount::Count(Objects::InZoneOf {
                                            zone: Zone::Battlefield,
                                            players: Players::ThatPlayer,
                                            filter: counted,
                                        }),
                                    ),
                                found: Found::OntoBattlefield,
                            },
                    },
            },
        ] = effects
        else {
            return None;
        };
        if most != kept || counted != among {
            return None;
        }
        let kind = Kind::Permanent;
        let lands = self.noun(*among, kind).plural(kind);
        let cards = self
            .noun(*filter, Kind::Card(None))
            .plural(Kind::Card(None));
        if land_threshold(*players, *among) != Some((Comparison::AtLeast, kept.checked_add(1)?))
            || land_threshold(*short, *among) != Some((Comparison::AtMost, kept.checked_sub(1)?))
        {
            return None;
        }
        let each = self.player(Players::EachPlayer);
        let who = format!("{each} who controls {} or more {lands}", number(kept + 1));
        let short = format!("{each} who controls {} or fewer {lands}", number(kept - 1));
        let kept = number(*kept);
        Some(vec![
            format!("{who} chooses {kept} {lands} they control and sacrifices the rest"),
            format!(
                "{short} may search their library for up to X {cards} and put them onto the \
                 battlefield, where X is {kept} minus the number of {lands} they control"
            ),
            "then each player who searched their library this way shuffles".to_owned(),
        ])
    }

    /// "The difference between your life total and target player's life total is 5 or less":
    /// a difference is never less than zero, so the definition reads it both ways round.
    pub(super) fn lives_within(&mut self, conditions: &[Condition]) -> Option<String> {
        let [
            Condition::Compare(
                Amount::Difference(Amount::Life(Players::You), Amount::Life(them)),
                Comparison::AtMost,
                Amount::Fixed(most),
            ),
            Condition::Compare(
                Amount::Difference(Amount::Life(again), Amount::Life(Players::You)),
                Comparison::AtMost,
                Amount::Fixed(same),
            ),
        ] = conditions
        else {
            return None;
        };
        if them != again || most != same {
            return None;
        }
        let them = self.player(*them);
        Some(format!(
            "the difference between your life total and {them}'s life total is {most} or less"
        ))
    }

    /// "Choose a number greater than 0 and a color. Target opponent reveals their hand. If that
    /// opponent reveals exactly the chosen number of cards of the chosen color, you draw a
    /// card."
    pub(super) fn number_and_color_guessed(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::ChooseValue {
                player: Players::You,
                kind: ChosenKind::Number { min, max: u8::MAX },
                among: None,
            },
            Effect::ChooseValue {
                player: Players::You,
                kind: ChosenKind::Color,
                among: None,
            },
            reveal @ Effect::Reveal(Objects::InZoneOf {
                zone: Zone::Hand,
                players: shown,
                filter: Filter::Any,
            }),
            Effect::If {
                condition:
                    Condition::Compare(
                        Amount::Count(Objects::InZoneOf {
                            zone: Zone::Hand,
                            players: counted,
                            filter: Filter::Chosen(ChosenKind::Color),
                        }),
                        Comparison::Equal,
                        Amount::ChosenNumber,
                    ),
                then,
                otherwise: None,
            },
        ] = effects
        else {
            return None;
        };
        if shown != counted {
            return None;
        }
        let number = format!("a number greater than {}", min.checked_sub(1)?);
        let revealed = self.effect(reveal);
        // "That opponent" of a targeted opponent alone, and "you" only of what you do.
        let Players::Target(spec) = **shown else {
            return None;
        };
        if self.targets.get(spec.index()) != Some(&TargetSpec::opponent())
            || !matches!(
                **then,
                Effect::Draw {
                    player: Players::You,
                    ..
                }
            )
        {
            return None;
        }
        let then = list(&self.effect(then), "and");
        let mut clauses = vec![format!("choose {number} and a color")];
        clauses.extend(revealed);
        clauses.push(format!(
            "if that opponent reveals exactly the chosen number of cards of the chosen color, you {then}"
        ));
        Some(clauses)
    }

    /// "Target creature loses your choice of flying, first strike, or trample until end of
    /// turn": one of three or more instructions that differ only in the keyword lost.
    pub(super) fn keyword_lost_by_choice(&mut self, options: &[Effect]) -> Option<Vec<String>> {
        let mut shared: Option<(Objects, Duration)> = None;
        let mut lost = Vec::new();
        for option in options {
            let Effect::Modify {
                objects,
                modifications: [Modification::LoseKeywords(set)],
                duration,
            } = *option
            else {
                return None;
            };
            if shared.is_some_and(|before| before != (objects, duration)) {
                return None;
            }
            shared = Some((objects, duration));
            lost.push(Modification::AddKeywords(*set));
        }
        let (objects, duration) = shared.filter(|_| options.len() > 2)?;
        let verb = if self.is_plural(objects) {
            "lose"
        } else {
            "loses"
        };
        let objects = self.objects(objects);
        let choices = self.offered_keywords(&lost);
        let after = duration_suffix(duration, &self.this);
        Some(vec![format!(
            "{objects} {verb} your choice of {choices}{after}"
        )])
    }
}
