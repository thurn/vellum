//! Rendering [`Players`] expressions: subjects, objects and possessives.

use super::super::Ctx;
use super::super::filters::Kind;
use crate::effect::{NumberRank, Objects, Players, TurnDeed};
use crate::filter::Filter;
use crate::index::SpecIx;
use crate::phrases::{ATTACKING_PLAYER, DEFENDING_PLAYERS};
use crate::trigger::{Subject, TriggerEvent};
use crate::{CounterKind, Types};

impl Ctx {
    /// Oracle says "That opponent may put an artifact ... card from their hand onto the
    /// battlefield" after "target permanent an opponent controls", though it says "That player
    /// may search" after the same target ([`Ctx::player`]): `clause`, said of `player`, with
    /// "that opponent" where `player` is the controller of such a target.
    pub(in crate::render) fn opponent_wording(player: Players, clause: String) -> String {
        match clause.strip_prefix("that player ") {
            Some(rest) if matches!(player, Players::ControllerOf(_)) => {
                format!("that opponent {rest}")
            }
            _ => clause,
        }
    }

    /// A player as the subject or object of a clause: "you", "each opponent", "target
    /// player" the first time and "that player" after, "its controller".
    pub(in super::super) fn player(&mut self, players: Players) -> String {
        if let Players::Who(&among, &condition) = players
            && let Some(said) = self.players_with_the_fewest(among, condition)
        {
            return said;
        }
        match players {
            Players::You => "you".to_owned(),
            Players::EachOpponent => "each opponent".to_owned(),
            Players::EachPlayer => "each player".to_owned(),
            Players::SubgameNonwinners => "each player who doesn't win the subgame".to_owned(),
            // The clash before has named them: "clash with an opponent". So has "An opponent
            // chooses one".
            Players::ClashOpponent | Players::ModeChooser => "that player".to_owned(),
            // Those among the players the sacrifice before named.
            Players::Unable => match self.sacrificers {
                Some(Players::EachOpponent) => "each opponent who can't".to_owned(),
                _ => "each player who can't".to_owned(),
            },
            Players::OpponentsUnable => "each opponent who can't".to_owned(),
            Players::SacrificedThisWay => {
                "each player who sacrificed a permanent this way".to_owned()
            }
            Players::DamagedThisWay => "each player dealt damage this way".to_owned(),
            Players::DamagedOpponents => "each of those opponents".to_owned(),
            Players::VotingWithYou(true) => {
                "each opponent who voted for a choice you voted for".to_owned()
            }
            Players::VotingWithYou(false) => {
                "each opponent who voted for a choice you didn't vote for".to_owned()
            }
            Players::YouAnd(&who) if who == ATTACKING_PLAYER => {
                "you and the attacking player".to_owned()
            }
            Players::YouAnd(Players::EachTeammate) => "your team".to_owned(),
            Players::EachTeammate => "each of your teammates".to_owned(),
            Players::YouAnd(players) => format!("you and {}", self.player(*players)),
            // Those the choice before was offered to, and what they didn't do.
            Players::Unpaid => match &self.unpaid {
                Some(who) => who.clone(),
                None => "each player who didn't".to_owned(),
            },
            Players::HighestRollers => "each player who had the highest result".to_owned(),
            Players::WithNumber(NumberRank::Highest) => {
                "each player who chose that number".to_owned()
            }
            Players::WithNumber(NumberRank::NotLowest) => {
                "each player who didn't choose the lowest number".to_owned()
            }
            Players::WithNumber(NumberRank::ChoseFirst) => {
                let options = self.ability.and_then(|ability| ability.secret_options());
                let [first, _] = options.expect("the ability has the opponents choose");
                format!("each opponent who chose {first}")
            }
            Players::WithNumber(NumberRank::Chose(place)) => self.with_answer(place),
            Players::WithNumber(NumberRank::NoVotes) => {
                "each player who received no votes".to_owned()
            }
            Players::DidntDiscard(filter) => format!(
                "each opponent who didn't discard {} this way",
                if *filter == Filter::Not(&Filter::Types(Types::LAND)) {
                    "a nonland card"
                } else {
                    "such a card"
                }
            ),
            Players::DidntDiscardCount { filter, count } => {
                let kind = Kind::Card(None);
                let cards = self.noun(*filter, kind).plural(kind);
                let count = super::super::words::number(count);
                format!("each opponent who didn't discard {count} {cards} this way")
            }
            Players::DealtCombatDamageByThisThisTurn => {
                format!(
                    "each player dealt combat damage by {} this turn",
                    self.this_word()
                )
            }
            Players::AttackedByThisTurn(objects) => {
                format!("each player {} attacked this turn", self.objects(objects))
            }
            Players::OpponentsWhoAttackedYou => {
                "each opponent who attacked you or a planeswalker you control this turn".to_owned()
            }
            Players::OpponentsWho(TurnDeed::CastASpell) => {
                "each opponent who cast a spell this turn".to_owned()
            }
            Players::OpponentsWho(TurnDeed::AttackedWithACreature) => {
                "each opponent who attacked with a creature this turn".to_owned()
            }
            Players::OpponentsControllingMore(types) => {
                let what = self
                    .noun(Filter::Types(types), Kind::Permanent)
                    .plural(Kind::Permanent);
                format!("each opponent who controls more {what} than you")
            }
            Players::ControllingMostPermanents => {
                "a player who controls more permanents than each other player".to_owned()
            }
            Players::Enchanted if self.enchants_an_opponent() => "enchanted opponent".to_owned(),
            Players::Enchanted => "enchanted player".to_owned(),
            Players::DefendingPlayer => "defending player".to_owned(),
            // CR 702.174d: "The chosen player", which a gift's reminder text calls "they".
            Players::GiftRecipient => "they".to_owned(),
            Players::Chosen => super::super::chosen::PLAYER.to_owned(),
            Players::YouAndChosen | Players::YouAndThatPlayer => "you and that player".to_owned(),
            Players::YouAndAttacked => "you and those players".to_owned(),
            Players::YouAndDefendingPlayer => "you and defending player".to_owned(),
            Players::OneOfChosen => "one of the chosen players".to_owned(),
            Players::OtherChosen => "the other chosen player".to_owned(),
            Players::WhoChose(place) => {
                let words = self.face.map_or(&[][..], |face| face.anchors);
                let word = words.get(usize::from(place)).copied().unwrap_or_default();
                format!("players who chose {word}")
            }
            Players::ChosenForCost => "an opponent".to_owned(),
            Players::RightOfController => "the player to your right".to_owned(),
            Players::NextSeated(of, left) => self.seated_beside(*of, left),
            Players::MostLife => "the player with the most life or tied for most life".to_owned(),
            Players::NotedInDraft(card) => format!("a player you noted for cards named {card}"),
            Players::LeastLife => "the player with the lowest life total".to_owned(),
            // Beside "that opponent", the player attacked: only the active player attacks.
            who if who == ATTACKING_PLAYER
                && self.trigger.is_some_and(|trigger| {
                    matches!(trigger.event, TriggerEvent::PlayerAttacks(_))
                }) =>
            {
                "that attacking player".to_owned()
            }
            who if who == ATTACKING_PLAYER && self.trigger.is_none() => {
                "the active player".to_owned()
            }
            who if who == DEFENDING_PLAYERS => "defending player".to_owned(),
            who if who == Players::DEFENDING_PLAYER_OF_EACH => "that player".to_owned(),
            Players::Who(players, condition) => self.players_with(*players, condition),
            Players::Target(n) => self.target(n).unwrap_or_else(|| "that player".to_owned()),
            Players::YouAndTarget(n) => format!(
                "you and {}",
                self.target(n).unwrap_or_else(|| "that player".to_owned())
            ),
            Players::LostLifeThisTurn => "each player who lost life this turn".to_owned(),
            Players::AttackedThisTurn => "each player who attacked this turn".to_owned(),
            Players::ControllerWhenBlockedBy { .. } => {
                "the player who controlled that creature the last time it became blocked by that \
                 creature"
                    .to_owned()
            }
            Players::TargetOrController(_) => {
                "that player or that planeswalker's controller".to_owned()
            }
            Players::ControllerOf(Objects::Target(n)) if self.opponents_target(n) => {
                "that player".to_owned()
            }
            // "Whenever you attack with a creature an opponent owns, ... that player loses 2 life".
            Players::OwnerOf(Objects::TriggeredOn)
                if (self.trigger).is_some_and(super::super::triggers::attacks_with_anothers) =>
            {
                "that player".to_owned()
            }
            Players::ControllerOf(Objects::TriggeredOn)
                if self.opponents_creature_dies()
                    || self.opponents_permanent_enters()
                    || self.opponent_sacrifices() =>
            {
                "that player".to_owned()
            }
            Players::ControllerOf(objects) => {
                format!("{} controller", self.objects_possessive(objects))
            }
            Players::OpponentsOfController(objects) => {
                format!(
                    "each of {} controller's opponents",
                    self.objects_possessive(objects)
                )
            }
            Players::OwnerOf(Objects::Target(n)) if self.opponent_owns_target(n) => {
                "that player".to_owned()
            }
            Players::OwnerOf(objects) => format!("{} owner", self.objects_possessive(objects)),
            Players::ThatPlayer => match self.group {
                Some(Players::YouAnd(Players::EachTeammate)) => {
                    "each player on your team".to_owned()
                }
                Some(group) => self.player(group),
                // Only a spell is a source on the stack.
                None if self
                    .trigger
                    .is_some_and(|trigger| trigger.event.records_dealers_controller()) =>
                {
                    "that spell's controller".to_owned()
                }
                None if self.opponent_attacks() || self.opponents_creatures_hit_you() => {
                    "that opponent".to_owned()
                }
                None => self.that_player.unwrap_or("that player").to_owned(),
            },
            Players::EachOther(players) => match *players {
                Players::You => "each other player".to_owned(),
                other @ (Players::EachPlayer
                | Players::EachOpponent
                | Players::EachTeammate
                | Players::Target(_)
                | Players::YouAndTarget(_)
                | Players::ControllerOf(_)
                | Players::OpponentsOfController(_)
                | Players::OwnerOf(_)
                | Players::Enchanted
                | Players::DefendingPlayer
                | Players::ModeChooser
                | Players::GiftRecipient
                | Players::Chosen
                | Players::MostLife
                | Players::NotedInDraft(_)
                | Players::LeastLife
                | Players::Who(..)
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
                | Players::EachOther(_)) => {
                    format!("each player other than {}", self.player(other))
                }
            },
        }
    }

    /// "Each player with exactly 13 life", or "[players] who [condition]".
    fn players_with(&mut self, players: Players, condition: &crate::Condition) -> String {
        match condition {
            crate::Condition::Compare(
                crate::Amount::DiscardedThisWayBy(Players::You),
                crate::Comparison::AtLeast,
                crate::Amount::Fixed(1),
            ) if players == Players::YOUR_TEAM => {
                "each player who discarded a card this way".to_owned()
            }
            crate::Condition::DamageHistory(crate::PlayerDamage::ByThis) => {
                format!("{} it has dealt damage to this game", self.player(players))
            }
            crate::Condition::DamageHistory(crate::PlayerDamage::ControlledLastSpell(spells)) => {
                let spell = self.one_spell(spells);
                format!("the controller of the last {spell} that dealt damage to you this turn")
            }
            _ if players == Players::EachPlayer
                && *condition == crate::phrases::HOLDS_MOST_CARDS =>
            {
                "the player who has the most cards in hand".to_owned()
            }
            _ if players == Players::EachPlayer
                && *condition == crate::phrases::HOLDS_MOST_LIFE =>
            {
                "the player with the most life".to_owned()
            }
            // "Each player who controls fewer lands than the player who controls the most lands."
            crate::Condition::Compare(
                left @ crate::Amount::Count(Objects::All {
                    zone: crate::Zone::Battlefield,
                    filter: Filter::All([Filter::Types(types), Filter::Whose(Players::You)]),
                }),
                crate::Comparison::LessThan,
                crate::Amount::Most(Players::EachPlayer, most),
            ) if players == Players::EachPlayer && *most == left => {
                let what = self
                    .noun(Filter::Types(*types), Kind::Permanent)
                    .plural(Kind::Permanent);
                format!(
                    "each player who controls fewer {what} than the player who controls the most {what}"
                )
            }
            // "Each player who controls the most lands": as many as the most any of them has.
            crate::Condition::Compare(
                left @ crate::Amount::Count(Objects::All {
                    zone: crate::Zone::Battlefield,
                    filter: Filter::All([Filter::Types(types), Filter::Whose(Players::You)]),
                }),
                crate::Comparison::AtLeast,
                crate::Amount::Most(Players::EachPlayer, most),
            ) if players == Players::EachPlayer && *most == left => {
                let what = self
                    .noun(Filter::Types(*types), Kind::Permanent)
                    .plural(Kind::Permanent);
                format!("each player who controls the most {what}")
            }
            // "Each opponent with no cards in hand".
            crate::Condition::Compare(
                crate::Amount::Count(Objects::InZoneOf {
                    zone: crate::Zone::Hand,
                    players: Players::You,
                    filter: Filter::Any,
                }),
                crate::Comparison::Equal,
                crate::Amount::Fixed(0),
            ) => format!("{} with no cards in hand", self.player(players)),
            _ if super::super::random_opponent::attacks_that_player(condition) => {
                format!("{} attacking that player", self.player(players))
            }
            // [`Players::Monarch`]
            crate::Condition::Holds(Players::You, crate::PlayerDesignation::Monarch)
                if players == Players::EachPlayer =>
            {
                "the monarch".to_owned()
            }
            // "During each opponent's turn, ... that player's library": the ability has just said
            // whose turn it is.
            crate::Condition::TurnOf(Players::You) if players == Players::EachOpponent => {
                "that player".to_owned()
            }
            crate::Condition::Compare(
                crate::Amount::Life(Players::You),
                crate::Comparison::Equal,
                crate::Amount::Fixed(n),
            ) => format!("{} with exactly {n} life", self.player(players)),
            _ if super::super::this_way::discarded_greatest(condition) => {
                self.who_discarded_greatest(players)
            }
            // "Each opponent who has three or more poison counters".
            crate::Condition::Compare(
                crate::Amount::PlayerCounters(Players::You, kind),
                crate::Comparison::AtLeast,
                crate::Amount::Fixed(n @ 2..),
            ) => format!(
                "{} who has {} or more {} counters",
                self.player(players),
                super::super::words::number(*n),
                kind.name()
            ),
            crate::Condition::Compare(
                crate::Amount::PlayerCounters(Players::You, kind),
                crate::Comparison::Equal,
                crate::Amount::Fixed(0),
            ) => self.players_without_counter(players, *kind),
            // "Each other opponent", of an ability about an attack on that player or damage to them
            // (Shredder, Shadow Master).
            crate::Condition::Not(crate::Condition::IsPlayer(
                Players::You,
                Players::ThatPlayer,
            )) if players == Players::EachOpponent => "each other opponent".to_owned(),
            // "Each opponent who cast a spell this turn with the same name as that card".
            crate::Condition::PlayerCastSameNameThisTurn(Players::You, objects) => {
                format!(
                    "{} who {}",
                    self.player(players),
                    self.cast_the_name_of(**objects, true)
                )
            }
            // "Each opponent dealt combat damage this game by a creature named ..." (Gollum,
            // Obsessed Stalker).
            crate::Condition::Compare(
                crate::Amount::Tally(Players::You, crate::Tally::CombatVictimsByName(name), _),
                crate::Comparison::AtLeast,
                crate::Amount::Fixed(1),
            ) => format!(
                "{} dealt combat damage this game by a creature named {name}",
                self.player(players)
            ),
            // "Each opponent who lost life this turn": what each did is asked in the place of "you".
            crate::Condition::Compare(crate::Amount::Tally(Players::You, ..), ..) => {
                let said = self.condition(*condition);
                let did = said.strip_prefix("you ").unwrap_or(&said);
                format!("{} who {did}", self.player(players))
            }
            // "Each player who controls a permanent named ...": "you" in what is counted is each
            // of them in turn. "Each player who sacrificed a Plains this way".
            crate::Condition::Compare(
                crate::Amount::Count(Objects::All {
                    zone: crate::Zone::Battlefield,
                    ..
                })
                | crate::Amount::SacrificedMatching(_),
                crate::Comparison::AtLeast,
                crate::Amount::Fixed(1),
            ) if players == Players::EachPlayer => {
                let (one, _) = self.players_who(players, *condition);
                format!("each {}", one.replacen("who control ", "who controls ", 1))
            }
            _ => format!(
                "{} who {}",
                self.player(players),
                self.condition(*condition)
            ),
        }
    }

    fn players_without_counter(&mut self, players: Players, kind: CounterKind) -> String {
        let who = if self.trigger.is_some() && players == Players::EachPlayer {
            "a player".to_owned()
        } else {
            self.player(players)
        };
        format!(
            "{who} who doesn't have {} counter",
            super::super::words::with_article(kind.name())
        )
    }

    /// Whose things they are: "your", "their" in a clause about the same player, "target
    /// player's", "its owner's".
    pub(in super::super) fn possessive(&mut self, players: Players) -> String {
        if self.subject == Some(players) {
            return if players == Players::You {
                "your".to_owned()
            } else {
                "their".to_owned()
            };
        }
        match players {
            Players::You => "your".to_owned(),
            Players::ThatPlayer if self.group.is_some() || self.that_player == Some("they") => {
                "their".to_owned()
            }
            // "Any number of target players' graveyards".
            Players::Target(n)
                if self.target_is_plural(n) && self.mentioned.get(n.index()) == Some(&false) =>
            {
                format!("{}'", self.player(players))
            }
            other @ (Players::EachOpponent
            | Players::EachPlayer
            | Players::Target(_)
            | Players::YouAndTarget(_)
            | Players::ControllerOf(_)
            | Players::OpponentsOfController(_)
            | Players::OwnerOf(_)
            | Players::Enchanted
            | Players::DefendingPlayer
            | Players::ModeChooser
            | Players::GiftRecipient
            | Players::Chosen
            | Players::MostLife
            | Players::NotedInDraft(_)
            | Players::LeastLife
            | Players::EachTeammate
            | Players::Who(..)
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
            | Players::EachOther(_)) => format!("{}'s", self.player(other)),
        }
    }

    /// Whether the trigger is an opponent's attack, whose player is then "that opponent":
    /// "Whenever an opponent attacks with creatures, ... that opponent loses 3 life and you draw a
    /// card."
    pub(in crate::render) fn opponent_attacks(&self) -> bool {
        self.trigger.is_some_and(|trigger| {
            matches!(trigger.event, TriggerEvent::PlayerAttacks(_))
                && trigger.whose == Players::EachOpponent
        })
    }

    /// Whether the trigger is combat damage that an opponent's creatures deal to you together, whose
    /// player is then "that opponent": "Whenever one or more creatures an opponent controls deal
    /// combat damage to you, that opponent gets a poison counter."
    pub(in crate::render) fn opponents_creatures_hit_you(&self) -> bool {
        self.trigger.is_some_and(|trigger| {
            matches!(trigger.event, TriggerEvent::CombatDamageBatch)
                && trigger.whose == Players::You
                && matches!(trigger.subject, Subject::A(Filter::All(filters))
                    if filters.contains(&Filter::Whose(&Players::EachOpponent)))
        })
    }

    /// Whether the trigger is a permanent an opponent controls dying, whose controller is then
    /// "that player": "Whenever a creature an opponent controls dies, that player loses 2 life."
    fn opponents_creature_dies(&self) -> bool {
        self.trigger.is_some_and(|trigger| {
            matches!(trigger.event, TriggerEvent::Dies)
                && matches!(trigger.subject, Subject::A(Filter::All(filters))
                    if filters.contains(&Filter::Whose(&Players::EachOpponent)))
        })
    }

    /// Whether the trigger is a permanent an opponent controls entering, whose controller is
    /// then "that player": "Whenever a land an opponent controls enters, that player loses 1
    /// life."
    fn opponents_permanent_enters(&self) -> bool {
        self.trigger.is_some_and(|trigger| {
            matches!(trigger.event, TriggerEvent::Enters)
                && matches!(trigger.subject, Subject::A(Filter::All(filters))
                    if filters.contains(&Filter::Whose(&Players::EachOpponent)))
        })
    }

    /// Whether the trigger is an opponent's sacrifice, whose player is then "that player":
    /// "Whenever an opponent sacrifices a noncreature token, that player gets two poison
    /// counters." The permanent's last controller is the player who sacrificed it.
    fn opponent_sacrifices(&self) -> bool {
        self.trigger.is_some_and(|trigger| {
            matches!(trigger.event, TriggerEvent::Sacrifices)
                && trigger.whose == Players::EachOpponent
        })
    }

    /// Whether the `n`th target, already said, is a permanent an opponent controls, whose
    /// controller is then "that player": "Put target permanent an opponent controls on top
    /// of its owner's library. That player may search ...".
    pub(in crate::render) fn opponents_target(&self, n: SpecIx) -> bool {
        self.target_says(n, Filter::Whose(&Players::EachOpponent))
    }

    /// Whether the `n`th target, already said, is an object an opponent owns, whose owner is then
    /// "that player": "Exile this artifact and target nontoken permanent an opponent owns. That
    /// player may pay 10 life."
    fn opponent_owns_target(&self, n: SpecIx) -> bool {
        self.target_says(n, Filter::Owned(&Players::EachOpponent))
    }

    /// Whether the face is an Aura with "enchant opponent", which calls the player it is attached to
    /// "enchanted opponent" (see [CR 303.4b](https://yawgatog.com/resources/magic-rules/#R3034b)).
    fn enchants_an_opponent(&self) -> bool {
        self.face.is_some_and(|face| {
            face.subtypes
                .read(&crate::Words::NONE)
                .contains(crate::Subtype::Aura)
                && face.abilities.iter().any(|ability| {
                    ability.kind() == crate::AbilityKind::Spell
                        && ability.targets() == [crate::TargetSpec::opponent()]
                })
        })
    }

    /// Whether the `n`th target, already said, has `part` as its filter or as one part of it.
    fn target_says(&self, n: SpecIx, part: Filter) -> bool {
        self.mentioned.get(n.index()).is_some_and(|&said| said)
            && self.targets.get(n.index()).is_some_and(|spec| {
                if let Filter::All(filters) = spec.filter {
                    filters.contains(&part)
                } else {
                    spec.filter == part
                }
            })
    }
}

impl Ctx {
    /// "Damage that would reduce your life total to less than 1 reduces it to 1 instead."
    pub(in crate::render) fn life_floor(&mut self, players: Players, n: u8) -> String {
        let whose = self.possessive(players);
        format!(
            "damage that would reduce {whose} life total to less than {n} reduces it to {n} instead"
        )
    }
}
