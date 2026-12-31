//! Instructions that every player carries out in turn, one step at a time: "each player
//! exiles all creature cards from their graveyard, then sacrifices all creatures they
//! control, then puts all cards they exiled this way onto the battlefield".

use super::filters::Kind;
use super::process::reveal_and_offer;
use super::{Ctx, words};
use crate::ChosenKind;
use crate::Duration;
use crate::continuous::{Modification, PtSigns};
use crate::effect::{
    Amount, Comparison, Condition, Effect, FaceDownEffect, Found, KeywordEffect, Objects,
    PaidAmount, Players, PutOnto,
};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::{Governed, RuleChange, When};

impl Ctx {
    /// A search whose finds are split between two controllers
    /// ([`Found::OntoBattlefieldTappedOneUnderYou`]), offered to each of `players`.
    fn split_search(&mut self, players: Players, effect: &Effect) -> Option<Vec<String>> {
        let Effect::May {
            player: Players::ThatPlayer,
            effect:
                &Effect::Search {
                    player: Players::ThatPlayer,
                    filter,
                    count: Amount::Fixed(count),
                    found: Found::OntoBattlefieldTappedOneUnderYou,
                },
        } = *effect
        else {
            return None;
        };
        let who = self.player(players);
        let cards = self.noun(filter, Kind::Card(None)).plural(Kind::Card(None));
        let number = words::number(count);
        Some(vec![format!(
            "{who} may search their library for up to {number} {cards}. They each put one of \
             those cards onto the battlefield tapped under your control and the rest onto the \
             battlefield tapped under their control. Then each player who searched their \
             library this way shuffles"
        )])
    }

    /// An [`Effect::ForEachPlayer`], after "starting with you" where the card gives that order.
    pub(super) fn each_player(&mut self, effect: &Effect) -> Vec<String> {
        let Effect::ForEachPlayer {
            players,
            starting_with_you,
            effect,
        } = *effect
        else {
            unreachable!("only an instruction for each player is written here")
        };
        if let Some(clauses) = self.tokens_of_each_with(&Effect::ForEachPlayer {
            players,
            starting_with_you,
            effect,
        }) {
            return clauses;
        }
        // "Target creature attacks target opponent this turn if able": a rule change that names
        // the player as "that player" is written as a loop over the one target.
        if let Players::Target(_) = players
            && !starting_with_you
            && let Effect::ChangeRule { rule, duration } = *effect
            && rule.players == Players::ThatPlayer
            && matches!(rule.what, Governed::AttacksPlayerIfAble(_))
        {
            return self.change_rule(&RuleChange { players, ..*rule }, duration);
        }
        if players == Players::EachOpponent
            && !starting_with_you
            && let Effect::If {
                condition:
                    Condition::Not(Condition::Compare(
                        Amount::Count(Objects::InZoneOf {
                            zone: Zone::Battlefield,
                            players: Players::ThatPlayer,
                            filter,
                        }),
                        Comparison::AtLeast,
                        Amount::Fixed(1),
                    )),
                then,
                otherwise: None,
            } = effect
            && let Some(loses) = match **then {
                Effect::LoseGame(Players::ThatPlayer) => Some("the game".to_owned()),
                Effect::LoseLife {
                    player: Players::ThatPlayer,
                    amount: Amount::Fixed(life),
                } => Some(format!("{life} life")),
                _ => None,
            }
        {
            let kind = Kind::Permanent;
            let object = words::with_article(&self.noun(*filter, kind).singular(kind));
            return vec![format!(
                "each opponent who doesn't control {object} loses {loses}"
            )];
        }
        if let Some(clauses) = self.split_search(players, effect) {
            return clauses;
        }
        if let Some(clauses) = reveal_and_offer(players, effect) {
            return clauses;
        }
        if let Some(clauses) = self.any_player_may(players, starting_with_you, effect) {
            return clauses;
        }
        if let Some(clause) = may_draw_up_to(players, starting_with_you, effect) {
            return vec![clause];
        }
        if let Some(clauses) = self.cast_from_each_graveyard(players, effect) {
            return clauses;
        }
        if let Some(clause) = cast_one_milled_by_each(players, effect) {
            return vec![clause];
        }
        if let Some(clause) = investigate_for_fuller_hands(players, effect) {
            return vec![clause];
        }
        if let Some(clause) = self.wheel_for_counters_paid(players, effect) {
            return vec![clause];
        }
        if let Some(clauses) = self.each_who_controls_the_most(players, effect) {
            return clauses;
        }
        if let Some(clauses) = self.each_who_discarded(players, effect) {
            return clauses;
        }
        if let Some(clause) = self.shrunk_by_their_counters(players, effect) {
            return vec![clause];
        }
        let mut clauses = match all_but_bottom(players, effect) {
            Some(clause) => vec![clause],
            None => self.for_each_player(players, effect),
        };
        if starting_with_you {
            super::clauses::prefix(&mut clauses, "starting with you, ");
        }
        clauses
    }

    /// "Each creature your opponents control gets -1/-1 until end of turn for each poison counter
    /// its controller has": a change of the creatures of each opponent in turn, by that player's
    /// counters.
    fn shrunk_by_their_counters(&mut self, players: Players, effect: &Effect) -> Option<String> {
        let (
            Players::EachOpponent,
            Effect::Modify {
                objects:
                    Objects::InZoneOf {
                        zone: Zone::Battlefield,
                        players: Players::ThatPlayer,
                        filter,
                    },
                modifications:
                    [
                        Modification::ModifyPtBy {
                            power: Amount::PlayerCounters(Players::ThatPlayer, kind),
                            toughness: Amount::PlayerCounters(Players::ThatPlayer, other),
                            signs: PtSigns::Minus,
                        },
                    ],
                duration: Duration::EndOfTurn,
            },
        ) = (players, effect)
        else {
            return None;
        };
        if kind != other {
            return None;
        }
        let named = self
            .noun(*filter, Kind::Permanent)
            .singular(Kind::Permanent);
        Some(format!(
            "each {named} your opponents control gets -1/-1 until end of turn for each {} counter \
             its controller has",
            kind.name()
        ))
    }

    /// "Each player who controls the most creatures investigates": a step for each player,
    /// taken by one who has as many as the most any of them has, so that every player who
    /// is tied takes it.
    fn each_who_controls_the_most(
        &mut self,
        players: Players,
        effect: &Effect,
    ) -> Option<Vec<String>> {
        let &Effect::If {
            condition:
                Condition::Compare(
                    Amount::Count(&Objects::InZoneOf {
                        zone: Zone::Battlefield,
                        players: &Players::ThatPlayer,
                        filter: theirs,
                    }),
                    Comparison::AtLeast,
                    Amount::Most(
                        Players::EachPlayer,
                        &Amount::Count(&Objects::InZoneOf {
                            zone: Zone::Battlefield,
                            players: &Players::You,
                            filter: yours,
                        }),
                    ),
                ),
            then,
            otherwise: None,
        } = effect
        else {
            return None;
        };
        if players != Players::EachPlayer || theirs != yours {
            return None;
        }
        let kind = Kind::Permanent;
        let things = self.noun(theirs, kind).plural(kind);
        let mut clauses = self.effect(then);
        let rest = clauses.first()?.strip_prefix("that player ")?.to_owned();
        clauses[0] = format!("each player who controls the most {things} {rest}");
        Some(clauses)
    }

    /// "Each opponent who discarded a card that shares a card type with the card you discarded
    /// loses 3 life": a step for each player, taken by one who discarded a card like that.
    fn each_who_discarded(&mut self, players: Players, effect: &Effect) -> Option<Vec<String>> {
        let &Effect::If {
            condition:
                Condition::Compare(
                    Amount::Count(&Objects::Matching(
                        &Objects::DiscardedBy(&Players::ThatPlayer),
                        filter,
                    )),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
            then,
            otherwise: None,
        } = effect
        else {
            return None;
        };
        let who = self.player(players);
        let kind = Kind::Card(None);
        let card = self.noun(filter, kind).indefinite(kind);
        let mut clauses = self.effect(then);
        let rest = clauses.first()?.strip_prefix("that player ")?.to_owned();
        clauses[0] = format!("{who} who discarded {card} {rest}");
        Some(clauses)
    }

    /// "You may cast a spell from each opponent's graveyard without paying its mana cost. If a
    /// spell cast this way would be put into a graveyard, exile it instead": one offer of a
    /// card from each opponent's graveyard in turn.
    fn cast_from_each_graveyard(
        &mut self,
        players: Players,
        effect: &Effect,
    ) -> Option<Vec<String>> {
        let Effect::MayCast {
            player: Players::You,
            card:
                Objects::InZoneOf {
                    zone: Zone::Graveyard,
                    players: Players::ThatPlayer,
                    filter: Filter::Any,
                },
            ..
        } = effect
        else {
            return None;
        };
        if players != Players::EachOpponent {
            return None;
        }
        let clauses = self.effect(effect);
        Some(
            clauses
                .into_iter()
                .map(|clause| {
                    clause
                        .replace("that player's graveyard", "each opponent's graveyard")
                        .replace(
                            "that spell would be put",
                            "a spell cast this way would be put",
                        )
                })
                .collect(),
        )
    }

    /// "Each player may exile their hand and draw a number of cards equal to the amount of {E}
    /// paid this way", and what its controller may do with the cards of theirs exiled so, which
    /// the definition grants before each draw while "those" are still the cards exiled.
    fn wheel_for_counters_paid(&mut self, players: Players, effect: &Effect) -> Option<String> {
        let Effect::May {
            player: Players::ThatPlayer,
            effect:
                &Effect::Sequence(
                    &[
                        Effect::Exile(Objects::InZoneOf {
                            zone: Zone::Hand,
                            players: &Players::ThatPlayer,
                            filter: Filter::Any,
                        }),
                        Effect::If {
                            condition,
                            then:
                                &Effect::PermitCast {
                                    player: Players::You,
                                    cards:
                                        Objects::Matching(&Objects::Those, Filter::Owned(&Players::You)),
                                    duration: Duration::EndOfYourNextTurn,
                                    ..
                                },
                            otherwise: None,
                        },
                        Effect::Draw {
                            player: Players::ThatPlayer,
                            count: Amount::Paid(PaidAmount::CountersPaid),
                        },
                    ],
                ),
        } = *effect
        else {
            return None;
        };
        if players != Players::EachPlayer {
            return None;
        }
        let cards = self.count_of(Amount::Paid(PaidAmount::CountersPaid), "card", "cards");
        let condition = self.condition(condition);
        Some(format!(
            "each player may exile their hand and draw {cards}. If {condition}, you may play \
             cards you own exiled this way until the end of your next turn"
        ))
    }

    /// "Each player exiles the top seven cards of their library. Until your next turn, players may
    /// play cards they exiled this way, and they can't play cards from their hand": each player's
    /// exile with the permission for it, and a rule change for every player as long as that.
    fn each_exiles_to_play(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::ForEachPlayer {
                players: Players::EachPlayer,
                starting_with_you: false,
                effect:
                    Effect::Sequence(
                        [
                            Effect::Exile(Objects::LibraryTop {
                                players: Players::ThatPlayer,
                                count: Amount::Fixed(n),
                            }),
                            Effect::PermitCast {
                                player: Players::ThatPlayer,
                                cards: Objects::Those,
                                duration,
                                terms,
                            },
                        ],
                    ),
            },
            Effect::ChangeRule {
                rule:
                    rule @ RuleChange {
                        players: Players::EachPlayer,
                        what: Governed::PlayFromZone { .. },
                        when: When::Never,
                    },
                duration: barred,
            },
        ] = effects
        else {
            return None;
        };
        if duration != barred || *terms != crate::CastTerms::PLAIN.played() {
            return None;
        }
        let until = self.duration_prefix(*duration);
        let barred = self.rule_change(rule);
        let barred = barred.strip_prefix("players ").unwrap_or(&barred);
        Some(vec![
            format!(
                "each player exiles the top {} cards of their library",
                words::number(*n)
            ),
            format!("{until}players may play cards they exiled this way, and they {barred}"),
        ])
    }

    /// "Each player may put two +1/+1 counters on a creature they control. If a player does,
    /// creatures that player controls can't attack you or planeswalkers you control until your next
    /// turn": every player's choice, then the counters at once, then a ban on the creatures of
    /// whoever controls one that got counters.
    fn each_may_put_counters_for_peace(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let &[
            Effect::ForEachPlayer {
                players,
                starting_with_you: false,
                effect:
                    &Effect::Choose {
                        player: Players::ThatPlayer,
                        among:
                            Objects::InZoneOf {
                                zone: Zone::Battlefield,
                                players: &Players::ThatPlayer,
                                filter: chosen,
                            },
                        optional: true,
                        hidden: false,
                        ..
                    },
            },
            Effect::AddCounters {
                objects: Objects::Those,
                kind,
                count: Amount::Fixed(count),
            },
            Effect::ChangeRule {
                rule:
                    &RuleChange {
                        players: Players::ControllerOf(Objects::Those),
                        what:
                            Governed::AttackYouOrYourPlaneswalkers(Objects::All {
                                zone: Zone::Battlefield,
                                filter: barred,
                            }),
                        when: When::Never,
                    },
                duration,
            },
        ] = effects
        else {
            return None;
        };
        let who = self.player(players);
        let on = Kind::Permanent;
        let chosen = self.noun(chosen, on).indefinite(on);
        let barred = self.noun(barred, on).plural(on);
        let counters = words::number(count);
        let until = words::duration_suffix(duration, "this");
        Some(vec![format!(
            "{who} may put {counters} {} counters on {chosen} they control. If a player does, \
             {barred} that player controls can't attack you or planeswalkers you control{until}",
            kind.name()
        )])
    }

    /// "Each player may put two +1/+1 counters on a creature they control. For each opponent who
    /// does, you gain protection from that player until your next turn": every player's choice, then
    /// the counters at once, then your protection from each opponent whose creature got some.
    fn each_may_put_counters_for_protection(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let &[
            Effect::ForEachPlayer {
                players,
                starting_with_you: false,
                effect:
                    &Effect::Choose {
                        player: Players::ThatPlayer,
                        among:
                            Objects::InZoneOf {
                                zone: Zone::Battlefield,
                                players: &Players::ThatPlayer,
                                filter: chosen,
                            },
                        optional: true,
                        hidden: false,
                        ..
                    },
            },
            Effect::AddCounters {
                objects: Objects::Those,
                kind,
                count: Amount::Fixed(count),
            },
            Effect::ForEachPlayer {
                players: Players::EachOpponent,
                starting_with_you: false,
                effect:
                    &Effect::If {
                        condition:
                            Condition::AnyWasControlledBy(Objects::GotCounters, &Players::ThatPlayer),
                        then: gained @ &Effect::ChangeRule { .. },
                        otherwise: None,
                    },
            },
        ] = effects
        else {
            return None;
        };
        let who = self.player(players);
        let on = Kind::Permanent;
        let chosen = self.noun(chosen, on).indefinite(on);
        let counters = words::number(count);
        let gained = self.effect(gained).join(". ");
        Some(vec![format!(
            "{who} may put {counters} {} counters on {chosen} they control. For each opponent who \
             does, {gained}",
            kind.name()
        )])
    }

    /// Three steps that each finish for every player before the next starts
    /// ([`Effect::ForEachPlayer`] of an exile, then of a sacrifice, and a put of what was
    /// exiled), written as one sentence with the players as its subject.
    #[allow(clippy::too_many_lines, reason = "one pattern per Players variant")]
    pub(super) fn each_player_steps(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        if let Some(clauses) = (self.each_exiles_to_play(effects))
            .or_else(|| self.each_may_put_counters_for_peace(effects))
            .or_else(|| self.each_may_put_counters_for_protection(effects))
        {
            return Some(clauses);
        }
        let [
            Effect::ForEachPlayer {
                players,
                starting_with_you: false,
                effect:
                    Effect::ExileLinked(Objects::InZoneOf {
                        zone: Zone::Graveyard,
                        players: Players::ThatPlayer,
                        filter: exiled,
                    }),
            },
            Effect::ForEachPlayer {
                players: same,
                starting_with_you: false,
                effect:
                    Effect::Sacrifice(Objects::InZoneOf {
                        zone: Zone::Battlefield,
                        players: Players::ThatPlayer,
                        filter: sacrificed,
                    }),
            },
            Effect::PutOntoBattlefield(PutOnto {
                objects: Objects::ExiledWithThis,
                ..
            }),
        ] = effects
        else {
            return None;
        };
        if players != same {
            return None;
        }
        let who = match players {
            Players::EachPlayer => "each player",
            Players::EachOpponent => "each opponent",
            Players::You
            | Players::Target(_)
            | Players::YouAndTarget(_)
            | Players::ControllerOf(_)
            | Players::OpponentsOfController(_)
            | Players::OwnerOf(_)
            | Players::ThatPlayer
            | Players::SubgameNonwinners
            | Players::ClashOpponent
            | Players::RightOfController
            | Players::NextSeated(..)
            | Players::OneOfChosen
            | Players::OtherChosen
            | Players::WhoChose(_)
            | Players::ChosenForCost
            | Players::YouAndChosen
            | Players::YouAndThatPlayer
            | Players::YouAndDefendingPlayer
            | Players::YouAndAttacked
            | Players::Unable
            | Players::OpponentsUnable
            | Players::SacrificedThisWay
            | Players::AttackedThisTurn
            | Players::ControllerWhenBlockedBy { .. }
            | Players::LostLifeThisTurn
            | Players::TargetOrController(_)
            | Players::DamagedOpponents
            | Players::VotingWithYou(_)
            | Players::YouAnd(_)
            | Players::DamagedThisWay
            | Players::Unpaid
            | Players::HighestRollers
            | Players::WithNumber(_)
            | Players::DidntDiscard(_)
            | Players::DidntDiscardCount { .. }
            | Players::DealtCombatDamageByThisThisTurn
            | Players::AttackedByThisTurn(_)
            | Players::OpponentsWhoAttackedYou
            | Players::OpponentsWho(_)
            | Players::OpponentsControllingMore(_)
            | Players::ControllingMostPermanents
            | Players::EachOther(_)
            | Players::Enchanted
            | Players::DefendingPlayer
            | Players::ModeChooser
            | Players::GiftRecipient
            | Players::Chosen
            | Players::MostLife
            | Players::NotedInDraft(_)
            | Players::LeastLife
            | Players::Who(..) => return None,
        };
        let card = Kind::Card(Some(Zone::Graveyard));
        let cards = self.noun(*exiled, card).plural(card);
        let permanent = Kind::Permanent;
        let permanents = self.noun(*sacrificed, permanent).plural(permanent);
        Some(vec![format!(
            "{who} exiles all {cards} from their graveyard, then sacrifices all {permanents} \
             they control, then puts all cards they exiled this way onto the battlefield"
        )])
    }
}

/// "Each player exiles all but the bottom six cards of their library face down": each
/// player's library less six, counted from the top.
fn all_but_bottom(players: Players, effect: &Effect) -> Option<String> {
    let (
        Players::EachPlayer,
        &Effect::Keyword(&KeywordEffect::FaceDown(FaceDownEffect::ExileFaceDown(
            Objects::LibraryTop {
                players: &Players::ThatPlayer,
                count:
                    &Amount::Difference(
                        &Amount::Count(&Objects::InZoneOf {
                            zone: Zone::Library,
                            players: &Players::ThatPlayer,
                            filter: Filter::Any,
                        }),
                        &Amount::Fixed(bottom),
                    ),
            },
        ))),
    ) = (players, effect)
    else {
        return None;
    };
    Some(format!(
        "each player exiles all but the bottom {} cards of their library face down",
        words::number(bottom)
    ))
}

/// "Investigate once for each opponent who has more cards in hand than you", which names the
/// players by the comparison rather than as "for each opponent, if ...".
fn investigate_for_fuller_hands(players: Players, effect: &Effect) -> Option<String> {
    let Effect::If {
        condition:
            Condition::Compare(
                Amount::Count(&Objects::InZoneOf {
                    zone: Zone::Hand,
                    players: &Players::ThatPlayer,
                    filter: Filter::Any,
                }),
                Comparison::MoreThan,
                Amount::Count(&Objects::InZoneOf {
                    zone: Zone::Hand,
                    players: &Players::You,
                    filter: Filter::Any,
                }),
            ),
        then:
            &Effect::Keyword(&KeywordEffect::Investigate {
                player: Players::You,
                count: 1,
                ..
            }),
        otherwise: None,
    } = *effect
    else {
        return None;
    };
    (players == Players::EachOpponent).then(|| {
        "investigate once for each opponent who has more cards in hand than you".to_owned()
    })
}

/// "Each opponent may draw up to three cards": each in turn chooses a number from zero, then
/// draws that many.
fn may_draw_up_to(players: Players, starting_with_you: bool, effect: &Effect) -> Option<String> {
    let Effect::Sequence(
        [
            Effect::ChooseValue {
                player: Players::ThatPlayer,
                kind: ChosenKind::Number { min: 0, max },
                among: None,
            },
            Effect::Draw {
                player: Players::ThatPlayer,
                count: Amount::ChosenNumber,
            },
        ],
    ) = *effect
    else {
        return None;
    };
    let who = match players {
        Players::EachOpponent => "each opponent",
        Players::EachPlayer => "each player",
        _ => return None,
    };
    (!starting_with_you).then(|| format!("{who} may draw up to {} cards", words::number(*max)))
}

/// "For each player, you may cast a card that player milled this way without paying its mana
/// cost": one offer for each player, of the milled cards that player owns.
fn cast_one_milled_by_each(players: Players, effect: &Effect) -> Option<String> {
    let Effect::MayCast {
        player: Players::You,
        card: Objects::Matching(Objects::Milled, Filter::Owned(Players::ThatPlayer)),
        terms,
        free_below: None,
        copy: false,
        any_number: false,
        ..
    } = *effect
    else {
        return None;
    };
    (players == Players::EachPlayer && *terms == crate::CastTerms::FREE).then(|| {
        "for each player, you may cast a card that player milled this way without paying its mana \
         cost"
            .to_owned()
    })
}
