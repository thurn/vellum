//! "Starting with you, each player votes for past or present" ([`crate::ChoiceEffect::Vote`]), and
//! what is done for each vote ([`crate::Amount::Votes`]). And "each player votes for a nonland
//! permanent you don't control" ([`crate::ChoiceEffect::VoteForOne`]).

use super::Ctx;
use super::filters::Kind;
use super::words::{capitalized, list};
use crate::continuous::{Duration, Modification};
use crate::effect::{Amount, ChoiceEffect, Effect, Objects, Players, Recipients};
use crate::filter::Filter;

/// What [`ChoiceEffect::SecretCreaturePair`] says.
pub(super) const SECRET_PAIR: &str = "each player secretly chooses a creature they control and a \
     creature they don't control. Then those choices are revealed";

/// The sentences one after another, each but the first with a capital: the caller writes the first.
fn said_in_turn(mut sentences: Vec<String>) -> String {
    for sentence in &mut sentences[1..] {
        *sentence = capitalized(sentence);
    }
    // A quoted ability brings its own full stop.
    sentences.join(". ").replace(".\". ", ".\" ")
}

impl Ctx {
    /// "Starting with you, each player votes for past or present. [What the votes do]."
    pub(super) fn votes(&mut self, options: &[&str], then: &Effect) -> String {
        let options: Vec<String> = options.iter().map(|&option| option.to_owned()).collect();
        let mut sentences = vec![format!(
            "starting with you, each player votes for {}",
            list(&options, "or")
        )];
        let mut rest = *then;
        if let Effect::Sequence([mill, damage, after @ ..]) = *then
            && let Some(sentence) = self.mills_for_damage(mill, damage)
        {
            sentences.push(sentence);
            rest = Effect::Sequence(after);
        }
        // What the votes exiled is "the exiled cards", since there may be one or none.
        let said = self.effect(&rest).into_iter();
        sentences.extend(said.map(|s| s.replace("play those cards", "play the exiled cards")));
        said_in_turn(sentences)
    }

    /// "For each money vote, choose a permanent owned by the voter and gain control of it."
    pub(super) fn for_each_vote(&mut self, option: u8, then: &Effect) -> String {
        let vote = self.vote_for(option);
        let done = self.effect(then).join(" and ");
        format!(
            "for each {vote}, {}",
            done.replace(" they own", " owned by the voter")
                .replace("that player", "the voter")
        )
    }

    /// "Each player secretly votes for truth or consequences, then those votes are revealed. [What
    /// the votes do]."
    pub(super) fn secret_votes(&mut self, options: &[&str], then: &Effect) -> String {
        let options: Vec<String> = options.iter().map(|&option| option.to_owned()).collect();
        let mut sentences = vec![format!(
            "each player secretly votes for {}, then those votes are revealed",
            list(&options, "or")
        )];
        let mut rest = *then;
        // It names "you", since each player voted.
        if let Effect::Sequence(
            [
                Effect::Draw {
                    player: Players::You,
                    count: Amount::Votes(option),
                },
                after @ ..,
            ],
        ) = *then
        {
            sentences.push(format!(
                "you draw cards equal to the number of {}s",
                self.vote_for(*option)
            ));
            rest = Effect::Sequence(after);
        }
        if let Effect::Sequence([choose, damage]) = rest
            && let Some(said) = self.random_opponent_damaged(choose, damage)
        {
            sentences.extend(said);
        } else if let Some(said) = self.voters_choices_gained(&rest) {
            sentences.extend(said);
        } else {
            sentences.extend(self.effect(&rest));
        }
        said_in_turn(sentences)
    }

    /// "For each fellowship vote, the voter chooses a creature they control. You gain control of each
    /// creature chosen this way, and they gain [abilities]. Then [the rest]."
    fn voters_choices_gained(&mut self, then: &Effect) -> Option<Vec<String>> {
        let &Effect::Sequence(
            [
                chosen @ Effect::Choice(ChoiceEffect::ForEachVote {
                    then:
                        Effect::Choose {
                            player: Players::ThatPlayer,
                            among: Objects::InZoneOf { zone, filter, .. },
                            optional: false,
                            ..
                        },
                    ..
                }),
                Effect::Modify {
                    objects: Objects::Those,
                    modifications: [Modification::Control, gained @ ..],
                    duration: duration @ Duration::Indefinite,
                },
                after @ ..,
            ],
        ) = then
        else {
            return None;
        };
        let kind = Kind::of_zone(*zone);
        let mut sentences = self.effect(chosen);
        let mut gains = format!(
            "you gain control of each {} chosen this way",
            self.noun(*filter, kind).singular(kind)
        );
        if !gained.is_empty() {
            self.plural = true;
            let said = self.effect(&Effect::Modify {
                objects: Objects::Those,
                modifications: gained,
                duration: *duration,
            });
            gains.push_str(", and ");
            gains.push_str(&said.join(" and "));
        }
        sentences.push(gains);
        self.plural = false;
        let mut after = self.effect(&Effect::Sequence(after));
        if let Some(first) = after.first_mut() {
            // "Then for each aid vote, put ..." says what is counted first.
            if let Some((done, votes)) = first.split_once(" for each ") {
                *first = format!("for each {votes}, {done}");
            }
            first.insert_str(0, "then ");
        }
        sentences.extend(after);
        Some(sentences)
    }

    /// "Then choose an opponent at random. [This] deals 3 damage to that player for each
    /// consequences vote."
    fn random_opponent_damaged(&mut self, choose: &Effect, damage: &Effect) -> Option<[String; 2]> {
        let &Effect::Choice(ChoiceEffect::OpponentAtRandom {
            not_attacked_last_combat,
        }) = choose
        else {
            return None;
        };
        let &Effect::DealDamage {
            to: Recipients::Players(Players::Chosen),
            amount: Amount::Times(each, &Amount::Votes(option)),
        } = damage
        else {
            return None;
        };
        Some([
            format!("then {}", self.opponent_at_random(not_attacked_last_combat)),
            format!(
                "{} deals {each} damage to that player for each {}",
                self.this_word(),
                self.vote_for(option)
            ),
        ])
    }

    /// "Guilty gets more votes" than the other option of the ability's vote.
    pub(super) fn gets_more_votes(&self, place: u8) -> String {
        format!("{} gets more votes", self.vote_option(place))
    }

    /// "Join forces — Starting with you, each player may pay any amount of mana. [What the total
    /// does], where X is the total amount of mana paid this way."
    pub(super) fn joined_mana(&mut self, then: &Effect) -> String {
        let then = self.effect(then).join(". ").replace("that many", "X");
        format!(
            "join forces — starting with you, each player may pay any amount of mana. {}, where X \
             is the total amount of mana paid this way",
            capitalized(&then)
        )
    }

    /// "Starting with you, each player votes for a nonland permanent you don't control".
    pub(super) fn votes_for_one(&mut self, among: Objects) -> String {
        format!(
            "starting with you, each player votes for {}",
            self.one_of(among)
        )
    }

    /// "Starting with you, each player votes for an artifact, creature, or enchantment card in your
    /// graveyard. Return each card with the most votes or tied for most votes to your hand."
    pub(super) fn votes_for_cards(&mut self, among: Filter, then: &Effect) -> String {
        let card = Objects::InZoneOf {
            players: &Players::You,
            zone: crate::Zone::Graveyard,
            filter: among,
        };
        let mut sentences = vec![format!(
            "starting with you, each player votes for {}",
            self.one_of(card)
        )];
        let said = self.effect(then);
        sentences.extend(said.into_iter().map(|s| capitalized(&s)));
        sentences.join(". ")
    }

    /// "Each player secretly votes for up to one creature, then those votes are revealed".
    pub(super) fn secret_creature_vote() -> String {
        "each player secretly votes for up to one creature, then those votes are revealed"
            .to_owned()
    }

    /// "Each player secretly votes for another player, then those votes are revealed. For each vote
    /// an opponent received, [do this]. For each vote you received, [do that]."
    pub(super) fn secret_player_vote(&mut self, opponent: &Effect, you: &Effect) -> String {
        let (opponent, you) = (self.effect(opponent), self.effect(you));
        format!(
            "each player secretly votes for another player, then those votes are revealed. For \
             each vote an opponent received, {}. For each vote you received, {}",
            opponent.join(". "),
            you.join(". ")
        )
    }

    /// "Each player secretly votes for a player, then those votes are revealed. [What the votes
    /// do]."
    pub(super) fn secret_votes_for_players(&mut self, then: &Effect) -> String {
        let mut sentences = vec![
            "each player secretly votes for a player, then those votes are revealed".to_owned(),
        ];
        sentences.extend(self.effect(then));
        said_in_turn(sentences)
    }

    /// "Each player secretly votes for a creature you don't control, then those votes are revealed.
    /// For each creature with one or more votes, put that many stun counters on it, then tap it."
    pub(super) fn secret_votes_for_creatures(&mut self, among: Filter, then: &Effect) -> String {
        let voted = self.one_of(Objects::All {
            zone: crate::Zone::Battlefield,
            filter: among,
        });
        let mut sentences = vec![format!(
            "each player secretly votes for {voted}, then those votes are revealed"
        )];
        if let Effect::ForEachObject {
            objects: Objects::Those,
            effect:
                Effect::Sequence(
                    [
                        Effect::AddCounters {
                            objects: Objects::Each,
                            kind,
                            count: Amount::VotesReceived,
                        },
                        Effect::Tap(Objects::Each),
                    ],
                ),
        } = then
        {
            sentences.push(format!(
                "for each creature with one or more votes, put that many {} counters on it, then \
                 tap it",
                kind.name()
            ));
        } else {
            sentences.extend(self.effect(then));
        }
        said_in_turn(sentences)
    }

    /// "Each opponent secretly chooses silence or snitch, then the choices are revealed. If each
    /// opponent chose silence, [this]. If each opponent chose snitch, [that]. Otherwise, [the
    /// other]."
    pub(super) fn secret_binary(
        &mut self,
        [first, second]: [&str; 2],
        unanimous: [&Effect; 2],
        mixed_first: &Effect,
    ) -> String {
        // The sentence has just named each opponent.
        let [all_first, all_second] = unanimous.map(|effect| {
            let said = self.effect(effect).join(". ");
            said.replace("to each opponent", "to each of them")
        });
        let mixed = self.effect(mixed_first).join(". ");
        format!(
            "each opponent secretly chooses {first} or {second}, then the choices are revealed. If \
             each opponent chose {first}, {all_first}. If each opponent chose {second}, \
             {all_second}. Otherwise, {mixed}"
        )
    }

    /// "You and target opponent each secretly choose 1, 2, or 3. Then those choices are revealed".
    pub(super) fn secret_numbers(&mut self, players: Players, max: u8) -> String {
        let who = self.player(players);
        let numbers: Vec<String> = (1..=max).map(|n| n.to_string()).collect();
        let (each, choose) = match players {
            Players::YouAndTarget(_) => (" each", "choose"),
            _ => ("", "chooses"),
        };
        let numbers = list(&numbers, "or");
        format!("{who}{each} secretly {choose} {numbers}. Then those choices are revealed")
    }

    /// "You and target opponent each secretly choose a creature that player controls. Then those
    /// choices are revealed".
    pub(super) fn secret_selections(&mut self, choosers: Players, among: Objects) -> String {
        let who = self.player(choosers);
        let (each, choose) = match choosers {
            Players::YouAndTarget(_) => (" each", "choose"),
            _ => ("", "chooses"),
        };
        let one = self.one_of(among);
        format!("{who}{each} secretly {choose} {one}. Then those choices are revealed")
    }

    /// The permanents chosen in secret ([`Ctx::secret_selections`]), then ", and that player
    /// sacrifices those creatures", where they are all the same player's.
    pub(super) fn secret_selections_sacrificed(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let &[
            Effect::Choice(ChoiceEffect::SecretSelections { choosers, among }),
            Effect::Sacrifice(Objects::Those),
        ] = effects
        else {
            return None;
        };
        let Objects::InZoneOf {
            players: &Players::Target(_),
            filter,
            ..
        } = among
        else {
            return None;
        };
        let chosen = self.secret_selections(choosers, among);
        let kind = self.noun(filter, Kind::Permanent);
        let kind = kind.some_of_each(Kind::Permanent);
        Some(vec![format!(
            "{chosen}, and that player sacrifices those {kind}"
        )])
    }

    /// The creatures each player chose in secret ([`SECRET_PAIR`]), then "Destroy each creature
    /// chosen this way."
    pub(super) fn secret_creature_pair_destroyed(effects: &[Effect]) -> Option<Vec<String>> {
        let &[
            Effect::Choice(ChoiceEffect::SecretCreaturePair),
            Effect::Destroy {
                objects: Objects::Those,
                regeneration: crate::Regeneration::Allowed,
            },
        ] = effects
        else {
            return None;
        };
        Some(vec![
            SECRET_PAIR.to_owned(),
            "destroy each creature chosen this way".to_owned(),
        ])
    }

    /// The numbers chosen in secret ([`Ctx::secret_numbers`]), then "if they match, [then].
    /// Otherwise, [otherwise]."
    pub(super) fn secret_numbers_result(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let &[
            Effect::Choice(ChoiceEffect::SecretNumbers { players, max }),
            Effect::If {
                condition: crate::Condition::Did,
                then,
                otherwise: Some(otherwise),
            },
        ] = effects
        else {
            return None;
        };
        let numbers = self.secret_numbers(players, max);
        // However many cards an ability of the source has exiled, all of them go.
        let matched = self.effect(then).join(" and ").replace(
            "return the exiled card to its owner's hand",
            "put all cards exiled with it into their owners' hands",
        );
        Some(vec![
            numbers,
            format!("if they match, {matched}"),
            format!("otherwise, {}", self.effect(otherwise).join(". ")),
        ])
    }

    /// "Each player secretly votes for up to one creature, then those votes are revealed. If no
    /// creature got votes, [then]. Otherwise, destroy each creature with the most votes or tied
    /// for most votes."
    pub(super) fn secret_creature_vote_result(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let &[
            Effect::Choice(ChoiceEffect::SecretCreatureVote),
            Effect::If {
                condition: crate::Condition::Not(&crate::Condition::Did),
                then,
                otherwise:
                    Some(Effect::Destroy {
                        objects: Objects::Those,
                        regeneration: crate::Regeneration::Allowed,
                    }),
            },
        ] = effects
        else {
            return None;
        };
        Some(vec![
            Self::secret_creature_vote(),
            format!("if no creature got votes, {}", self.effect(then).join(". ")),
            "otherwise, destroy each creature with the most votes or tied for most votes"
                .to_owned(),
        ])
    }

    /// "Starting with you, each player votes for [an object]. Exile each permanent with the most
    /// votes or tied for most votes."
    pub(super) fn most_voted_exiled(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let &[
            Effect::Choice(ChoiceEffect::VoteForOne { among }),
            Effect::Exile(Objects::Those),
        ] = effects
        else {
            return None;
        };
        let noun = match among {
            Objects::InZoneOf { zone, .. } | Objects::All { zone, .. }
                if zone != crate::Zone::Battlefield =>
            {
                "card"
            }
            _ => "permanent",
        };
        Some(vec![
            self.votes_for_one(among),
            format!("exile each {noun} with the most votes or tied for most votes"),
        ])
    }

    /// "You mill a card for each past vote, then [this] deals damage to each opponent equal to the
    /// total mana value of cards milled this way." It names "you", since each player voted.
    fn mills_for_damage(&mut self, mill: &Effect, damage: &Effect) -> Option<String> {
        let Effect::Mill {
            player: Players::You,
            count: Amount::Votes(_),
        } = mill
        else {
            return None;
        };
        let Effect::DealDamage {
            to,
            amount: Amount::ManaValue(Objects::Those),
        } = *damage
        else {
            return None;
        };
        let mill = self.effect(mill).join(". ");
        let (this, to) = (self.this_word(), self.recipients(to));
        Some(format!(
            "you {mill}, then {this} deals damage to {to} equal to the total mana value of cards \
             milled this way"
        ))
    }

    /// "Past vote": a vote for the option at `place` of the ability's vote.
    pub(super) fn vote_for(&self, place: u8) -> String {
        format!("{} vote", self.vote_option(place))
    }

    /// The option at `place` of the ability's vote.
    fn vote_option(&self, place: u8) -> &'static str {
        let options = self.ability.and_then(|ability| ability.vote_options());
        let option = options.and_then(|options| options.get(usize::from(place)));
        option.expect("the ability's vote has the option")
    }
}
