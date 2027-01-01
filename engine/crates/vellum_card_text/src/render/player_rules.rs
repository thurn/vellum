//! The templates of a rule change to players themselves ([`PlayerRules`]): "your life total
//! can't change", "players can't gain life", "you have hexproof".

use super::Ctx;
use super::words::mana_color;
use crate::continuous::{Duration, Governed, PlayerRules};
use crate::effect::{Effect, Players};
use crate::mana::ManaColor;

impl Ctx {
    /// The subject of a clause that says what `players` can't do: "your opponents", "players".
    fn whom_it_rules(&mut self, players: Players) -> String {
        if players == Players::EachOpponent {
            "your opponents".to_owned()
        } else if players == Players::EachPlayer {
            "players".to_owned()
        } else {
            self.player(players)
        }
    }

    /// A change to players themselves: "your life total can't change and you gain protection
    /// from everything" ([CR 119.8], [CR 702.16j]).
    ///
    /// [CR 119.8]: https://yawgatog.com/resources/magic-rules/#R1198
    /// [CR 702.16j]: https://yawgatog.com/resources/magic-rules/#R70216j
    pub(super) fn player_rules(
        &mut self,
        players: Players,
        changes: PlayerRules,
        grant: bool,
    ) -> String {
        let mut clauses = Vec::new();
        if changes.contains(PlayerRules::LIFE_CANT_CHANGE) {
            let whose = self.possessive(players);
            clauses.push(format!("{whose} life total can't change"));
        }
        if changes.contains(PlayerRules::CANT_GAIN_LIFE) {
            clauses.push(self.cant_gain_life(players, None));
        }
        if changes.contains(PlayerRules::PROTECTION_FROM_EVERYTHING) {
            let who = self.player(players);
            let gain = if players == Players::You {
                "gain"
            } else {
                "gains"
            };
            clauses.push(format!("{who} {gain} protection from everything"));
        }
        let hexproof_colors = changes.hexproof_colors();
        let verb = if grant {
            ("gain", "gains")
        } else {
            ("have", "has")
        };
        if changes.contains(PlayerRules::SHROUD) {
            clauses.push(self.stated(players, verb, |_| "shroud".to_owned()));
        }
        self.protection_from_opponents(players, changes, verb, &mut clauses);
        if changes.contains(PlayerRules::CANT_LOSE_LIFE) {
            clauses.push(format!("{} can't lose life", self.whom_it_rules(players)));
        }
        if changes.contains(PlayerRules::NO_LIFE_LOSS_FROM_DAMAGE) {
            let whom = self.whom_it_rules(players);
            clauses.push(format!("damage doesn't cause {whom} to lose life"));
        }
        if changes.contains(PlayerRules::UNSPENT_MANA_LOSES_LIFE) {
            // "A player losing unspent mana causes that player to lose that much life."
            let (who, whom) = if players == Players::EachPlayer {
                ("a player".to_owned(), "that player".to_owned())
            } else {
                let who = self.player(players);
                (who.clone(), who)
            };
            clauses.push(format!(
                "{who} losing unspent mana causes {whom} to lose that much life"
            ));
        }
        if changes.contains(PlayerRules::CANT_BECOME_MONARCH) {
            let whom = self.whom_it_rules(players);
            clauses.push(format!("{whom} can't become the monarch"));
        }
        let lose = changes.contains(PlayerRules::CANT_LOSE_GAME);
        let win = changes.contains(PlayerRules::CANT_WIN_GAME);
        if let Some(action) = match (lose, win) {
            (true, true) => Some("lose the game or win the game"),
            (true, false) => Some("lose the game"),
            (false, true) => Some("win the game"),
            (false, false) => None,
        } {
            clauses.push(format!("{} can't {action}", self.whom_it_rules(players)));
        }
        if changes.contains(PlayerRules::HEXPROOF) && grant && players == Players::EachPlayer {
            clauses.push("players gain hexproof".to_owned());
        } else if changes.contains(PlayerRules::HEXPROOF) {
            clauses.push(self.stated(players, verb, |_| "hexproof".to_owned()));
        }
        if !hexproof_colors.is_empty() {
            clauses.push(self.stated(players, verb, |_| {
                super::words::hexproof_from(hexproof_colors)
            }));
        }
        if changes.contains(PlayerRules::NO_MAXIMUM_HAND_SIZE) {
            clauses.push(self.stated(players, ("have", "has"), |_| {
                "no maximum hand size".to_owned()
            }));
        }
        self.keeps_playing_at_zero(players, changes, &mut clauses);
        if changes.contains(PlayerRules::DAMAGE_AS_INFECT) {
            let who = self.player(players);
            clauses.push(format!(
                "all damage is dealt to {who} as though its source had infect"
            ));
        }
        if changes.contains(PlayerRules::CANT_DRAW_CARDS) {
            clauses.push(format!("{} can't draw cards", self.whom_it_rules(players)));
        }
        if changes.contains(PlayerRules::DAMAGE_AS_WITHER) {
            clauses.push(if players == Players::EachPlayer {
                "all damage is dealt as though its source had wither".to_owned()
            } else {
                let who = self.player(players);
                let control = if players == Players::You {
                    "control"
                } else {
                    "controls"
                };
                format!(
                    "all damage is dealt to creatures {who} {control} as though its source had wither"
                )
            });
        }
        if changes.contains(PlayerRules::ONE_DRAW_EACH_TURN) {
            clauses.push(self.stated(players, ("can't", "can't"), |_| {
                "draw more than one card each turn".to_owned()
            }));
        }
        self.hand_revealed(players, changes, &mut clauses);
        if changes.contains(PlayerRules::DRAWS_REVEALED) {
            clauses.push(self.stated(players, ("reveal", "reveals"), |_| {
                let they = if players == Players::You {
                    "you"
                } else {
                    "they"
                };
                format!("each card {they} draw")
            }));
        }
        self.exhausts_again(players, changes, &mut clauses);
        if changes.contains(PlayerRules::FORETELL_ANY_TURN) {
            clauses.push(super::ability_costs::foretells_any_turn(players));
        }
        self.unspent_mana_rules(players, changes, &mut clauses);
        self.looks_any_time(players, changes, &mut clauses);
        if changes.contains(PlayerRules::TOP_CARD_REVEALED) {
            let clause = match players {
                Players::You => "play with the top card of your library revealed".to_owned(),
                Players::EachPlayer => {
                    "players play with the top card of their libraries revealed".to_owned()
                }
                Players::EachOpponent => {
                    "your opponents play with the top card of their libraries revealed".to_owned()
                }
                other @ (Players::Target(_)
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
                | Players::EachTeammate
                | Players::Who(..)) => {
                    let who = self.player(other);
                    let whose = self.possessive(other);
                    format!("{who} plays with the top card of {whose} library revealed")
                }
            };
            clauses.push(clause);
        }
        clauses.join(" and ")
    }

    /// "You may look at the top card of your library any time"
    /// ([`PlayerRules::LOOK_AT_TOP_OF_LIBRARY`]) and "you may look at face-down creatures your
    /// opponents control any time" ([`PlayerRules::LOOK_AT_OPPONENTS_FACE_DOWN`]).
    fn looks_any_time(
        &mut self,
        players: Players,
        changes: PlayerRules,
        clauses: &mut Vec<String>,
    ) {
        // One permission for both is one sentence: "at the top card of your library and at
        // face-down creatures you don't control".
        let mut seen = Vec::new();
        if changes.contains(PlayerRules::LOOK_AT_TOP_OF_LIBRARY) {
            let whose = self.possessive(players);
            seen.push(format!("at the top card of {whose} library"));
        }
        if changes.contains(PlayerRules::LOOK_AT_OPPONENTS_FACE_DOWN) {
            let whose = self.possessive(players);
            let who = self.player(players);
            // "You may look at face-down creatures you don't control any time."
            let theirs = if self.wording.is_some_and(|w| w.says_not_yours()) {
                format!("{who} don't control")
            } else {
                format!("{whose} opponents control")
            };
            seen.push(format!("at face-down creatures {theirs}"));
        }
        if !seen.is_empty() {
            let who = self.player(players);
            let seen = seen.join(" and ");
            clauses.push(format!("{who} may look {seen} any time"));
        }
    }

    /// "You have no maximum hand size and don't lose the game for having 0 or less life"
    /// ([`PlayerRules::DONT_LOSE_AT_ZERO_LIFE`]).
    fn keeps_playing_at_zero(
        &mut self,
        players: Players,
        changes: PlayerRules,
        clauses: &mut Vec<String>,
    ) {
        const LOSE: &str = "lose the game for having 0 or less life";
        if !changes.contains(PlayerRules::DONT_LOSE_AT_ZERO_LIFE) {
            return;
        }
        clauses.push(if clauses.is_empty() || players != Players::You {
            self.stated(players, ("don't", "doesn't"), |_| LOSE.to_owned())
        } else {
            format!("don't {LOSE}")
        });
    }

    /// "Your opponents play with their hands revealed" ([`PlayerRules::HAND_REVEALED`]).
    fn hand_revealed(&mut self, players: Players, changes: PlayerRules, clauses: &mut Vec<String>) {
        if !changes.contains(PlayerRules::HAND_REVEALED) {
            return;
        }
        clauses.push(if players == Players::You {
            "play with your hand revealed".to_owned()
        } else if players == Players::EachPlayer {
            "players play with their hands revealed".to_owned()
        } else if players == Players::EachOpponent {
            "your opponents play with their hands revealed".to_owned()
        } else {
            let who = self.player(players);
            format!("{who} plays with their hand revealed")
        });
    }

    /// "You may activate exhaust abilities as though they haven't been activated"
    /// ([`PlayerRules::ACTIVATE_EXHAUST_AGAIN`]).
    fn exhausts_again(
        &mut self,
        players: Players,
        changes: PlayerRules,
        clauses: &mut Vec<String>,
    ) {
        if changes.contains(PlayerRules::ACTIVATE_EXHAUST_AGAIN) {
            let who = self.player(players);
            clauses.push(format!(
                "{who} may activate exhaust abilities as though they haven't been activated"
            ));
        }
    }

    /// "You have protection from each of your opponents"
    /// ([`PlayerRules::PROTECTION_FROM_OPPONENTS`]).
    fn protection_from_opponents(
        &mut self,
        players: Players,
        changes: PlayerRules,
        verb: (&str, &str),
        clauses: &mut Vec<String>,
    ) {
        if changes.contains(PlayerRules::PROTECTION_FROM_OPPONENTS) {
            let whose = self.possessive(players);
            clauses.push(self.stated(players, verb, |_| {
                format!("protection from each of {whose} opponents")
            }));
        }
    }

    /// "You don't lose unspent red mana as steps and phases end", "if you would lose unspent
    /// mana, that mana becomes red instead" ([`PlayerRules::unspent_mana`]).
    fn unspent_mana_rules(
        &mut self,
        players: Players,
        changes: PlayerRules,
        clauses: &mut Vec<String>,
    ) {
        for color in ManaColor::ALL {
            if changes.contains(PlayerRules::keeps_unspent_mana(color)) {
                let kind = mana_color(color);
                clauses.push(self.stated(players, ("don't", "doesn't"), |_| {
                    format!("lose unspent {kind} mana as steps and phases end")
                }));
            }
            if changes.contains(PlayerRules::unspent_mana_becomes(color)) {
                let who = self.player(players);
                let kind = mana_color(color);
                clauses.push(format!(
                    "if {who} would lose unspent mana, that mana becomes {kind} instead"
                ));
            }
        }
    }

    /// "Players can't gain life", "your opponents can't gain life" ([CR 119.7]), and from a
    /// resolving effect "players can't gain life this turn" or "target player can't gain life
    /// for the rest of the game" (`duration`).
    ///
    /// [CR 119.7]: https://yawgatog.com/resources/magic-rules/#R1197
    pub(super) fn cant_gain_life(
        &mut self,
        players: Players,
        duration: Option<Duration>,
    ) -> String {
        let clause = match players {
            Players::EachPlayer => "players can't gain life".to_owned(),
            Players::EachOpponent => "your opponents can't gain life".to_owned(),
            other @ (Players::You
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
            | Players::EachTeammate
            | Players::Who(..)) => {
                self.stated(other, ("can't", "can't"), |_| "gain life".to_owned())
            }
        };
        lasting(clause, duration)
    }

    /// Screaming Nemesis's "If a player is dealt damage this way, they can't gain life for the
    /// rest of the game.": a rule change on players after damage, that happens only if the
    /// damage was dealt to a player ([`Condition::Did`](crate::Condition::Did) after
    /// [`Effect::DealDamage`]).
    pub(super) fn dealt_damage_this_way(then: &Effect) -> Option<Vec<String>> {
        let Effect::ChangeRule { rule, duration } = *then else {
            return None;
        };
        let Governed::Player(changes) = rule.what else {
            return None;
        };
        (changes == PlayerRules::CANT_GAIN_LIFE).then(|| {
            let clause = lasting("they can't gain life".to_owned(), Some(duration));
            vec![format!("if a player is dealt damage this way, {clause}")]
        })
    }
}

/// A rule change's clause with how long it lasts, when a resolving effect makes it.
fn lasting(clause: String, duration: Option<Duration>) -> String {
    match duration {
        None => clause,
        Some(Duration::EndOfTurn) => format!("{clause} this turn"),
        Some(Duration::UntilTurnedFaceDown) => format!("until it is turned face down, {clause}"),
        Some(Duration::UntilYourNextTurn) => format!("until your next turn, {clause}"),
        Some(Duration::UntilYourNextEndStep) => format!("until your next end step, {clause}"),
        Some(Duration::UntilYourNextUpkeep) => format!("until your next upkeep, {clause}"),
        Some(Duration::UntilEndOfYourNextUpkeep) => {
            format!("until the end of your next upkeep, {clause}")
        }
        Some(Duration::EndOfNextTurn) => format!("this turn and next turn, {clause}"),
        Some(Duration::UntilTheirNextUntapStep(_)) => {
            format!("until its controller's next untap step, {clause}")
        }
        Some(Duration::UntilNextEndStep) => format!("until the next end step, {clause}"),
        Some(Duration::EndOfYourNextTurn) => {
            format!("until the end of your next turn, {clause}")
        }
        Some(Duration::EndOfTheirNextTurn) => {
            format!("until the end of their next turn, {clause}")
        }
        Some(Duration::UntilTheirNextEndStep) => {
            format!("until that player's next end step, {clause}")
        }
        Some(Duration::UntilTheirNextTurn(_)) => format!("until that player's next turn, {clause}"),
        Some(Duration::ThroughNextCombat(whose)) => {
            format!("{}, {clause}", super::words::through_next_combat(*whose))
        }
        Some(Duration::DuringTheirNextTurn) => format!("{clause} during that player's next turn"),
        Some(Duration::WhileMonarch(_)) => format!("{}, {clause}", super::words::WHILE_MONARCH),
        Some(Duration::WhileSameController) => {
            format!("{clause} for as long as they control it")
        }
        Some(Duration::WhileControlled) => {
            format!("until you lose control of the spell or the permanent it becomes, {clause}")
        }
        Some(Duration::WhileAttached) => format!("until it becomes unattached, {clause}"),
        Some(Duration::ControllersNextCombat) => {
            format!("{clause} during its controller's next combat phase")
        }
        Some(Duration::EndOfCombat) => format!("until end of combat, {clause}"),
        Some(Duration::ThatCombat) => format!("{clause} that combat"),
        Some(Duration::UntilAnotherExiledWithThis) => {
            format!("until you exile another card with this permanent, {clause}")
        }
        Some(Duration::UntilThisCardCastFromExile) => {
            format!("until this card is cast from exile, {clause}")
        }
        Some(Duration::WhileAffectedHas(kind)) => {
            format!("{}, {clause}", super::words::while_it_has(kind, "it"))
        }
        Some(Duration::WhileSourceTappedAnd(_)) => {
            format!(
                "{}, {clause}",
                super::while_it_has::while_tapped_and_weaker("this permanent")
            )
        }
        Some(Duration::WhileAffectedMatches(filter)) => {
            format!(
                "{}, {clause}",
                super::while_it_has::while_it_is(filter, "it")
            )
        }
        Some(Duration::WhileAffectedTapped) => {
            format!("{clause} for as long as it remains tapped")
        }
        Some(Duration::WhileAnyCarriedExiled) => {
            format!("for as long as any of those cards remain exiled, {clause}")
        }
        Some(Duration::WhilePlayerHas(kind)) => {
            format!(
                "for as long as they have {} counter, {clause}",
                super::words::with_article(kind.name())
            )
        }
        Some(Duration::WhileTapped(_)) => {
            format!("for as long as that creature remains tapped, {clause}")
        }
        Some(Duration::WhileAttachedToIt(attachment)) => {
            let kept = super::while_attached::kept_by(*attachment, "this permanent");
            format!("{kept}, {clause}")
        }
        Some(Duration::WhileSource(bound)) => {
            format!(
                "{}, {clause}",
                super::words::source_bound(bound, "this permanent")
            )
        }
        Some(
            lasts @ (Duration::UntilPlayerCasts(_)
            | Duration::EndOfTurnOrRolled(_)
            | Duration::WhileFirstCarriedRemains
            | Duration::WhileTopOfLibrary),
        ) => {
            format!("{}, {clause}", super::while_it_has::waiting_words(lasts))
        }
        Some(Duration::Indefinite) => format!("{clause} for the rest of the game"),
    }
}
