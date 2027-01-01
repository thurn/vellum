//! The players and the recipients of damage that an instruction names.

use super::Objects;
use crate::filter::Filter;
use crate::ids::Zone;
use crate::index::SpecIx;

/// Which players: none, one or several
/// ([CR 102.1](https://yawgatog.com/resources/magic-rules/#R1021)): "A player is one of the
/// people in the game."
///
/// Several players take an instruction in turn order from the active player
/// ([CR 101.4](https://yawgatog.com/resources/magic-rules/#R1014)).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Players {
    /// "You"
    /// ([CR 109.5](https://yawgatog.com/resources/magic-rules/#R1095)): "The words 'you' and
    /// 'your' on an object refer to the object's controller".
    You,
    /// "Each opponent"
    /// ([CR 102.2](https://yawgatog.com/resources/magic-rules/#R1022)): "In a two-player
    /// game, a player's opponent is the other player." With more players, each of them
    /// ([CR 102.3](https://yawgatog.com/resources/magic-rules/#R1023)).
    EachOpponent,
    /// "Each player": everyone in the game (CR 102.1), whoever controls the effect.
    EachPlayer,
    /// The players chosen for the `n`th instance of the word "target", counting from 0 (CR
    /// 115.1): "target player", "target opponent". Its [`crate::TargetSpec`] says which
    /// players may be chosen: any for "target player", and for "target opponent" those a
    /// [`Filter::Whose`] of [`Players::EachOpponent`] accepts.
    Target(SpecIx),
    /// "You and target opponent" or "you and target player": you (see CR 109.5) and the players
    /// chosen for the `n`th instance of the word "target", counting from 0 (see CR 115.1).
    YouAndTarget(SpecIx),
    /// "Its controller", "their controllers"
    /// ([CR 110.2](https://yawgatog.com/resources/magic-rules/#R1102)): "A permanent's
    /// controller is, by default, the player under whose control it entered the battlefield."
    /// Of an object that has no controller where it is, its owner (CR 109.5). Of one an
    /// instruction of the same effect moved, its last controller (CR 608.2h), which is kept
    /// for a target ([`Objects::Target`]) and for what the instruction before moved
    /// ([`Objects::Those`]) and for nothing else: of the ability's source, what that is
    /// attached to or what it triggered on, once moved, it is refused
    /// ([`crate::Malformed::LastKnown`]).
    ControllerOf(Objects),
    /// Opponents of the last controller of these objects: "each of its controller's opponents".
    /// Of an object that has left the battlefield, its last controller there is read
    /// ([CR 608.2h]): "the effect uses the object's last known information." So a dies trigger
    /// awards the dead creature's last controller's opponents. Bounty Board.
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    OpponentsOfController(Objects),
    /// "Its owner"
    /// ([CR 108.3](https://yawgatog.com/resources/magic-rules/#R1083)): "The owner of a card
    /// in the game is the player who started the game with it in their deck."
    OwnerOf(Objects),
    /// "That player", "they": the player an [`crate::Effect::ForEachPlayer`] is being done
    /// for or the player recorded by the event ([`crate::TriggerEvent::names_a_player`]).
    /// For combat damage, this is the player dealt damage, or the damaged planeswalker's
    /// controller for a trigger that also accepts planeswalkers.
    ThatPlayer,
    /// "Each player who doesn't win the subgame": the nonwinners recorded by the previous
    /// instruction, [`crate::Effect::Subgame`]. Every player is included when it ends in a draw.
    SubgameNonwinners,
    /// "That player" after "clash with an opponent", won or not (see CR 701.30b), and "they" after
    /// an opponent guessed a number ([`crate::ChoiceEffect::GuessUnused`]).
    ClashOpponent,
    /// "Each opponent who can't", "each player who can't", after an instruction that has them
    /// sacrifice permanents of their choice ([`crate::Effect::SacrificeChosen`]): the players
    /// among them who controlled none to sacrifice (see [CR 701.21a]): "A player can't
    /// sacrifice something that isn't a permanent, or something that's a permanent they don't
    /// control." Also after an instruction that has each of them discard cards
    /// ([`crate::Effect::Discard`]): those with no card in hand. Read for the last such
    /// instruction of the resolution, and nobody before one. Momentum Breaker, and Aclazotz,
    /// Deepest Betrayal's "for each opponent who can't, you draw a card".
    ///
    /// [CR 701.21a]: https://yawgatog.com/resources/magic-rules/#R70121a
    Unable,
    /// "Each opponent who can't" after an instruction to each player ("Each player discards a card.
    /// Each opponent who can't loses 3 life."): the opponents of the effect's controller among
    /// [`Players::Unable`], which holds the controller too when they could not. After an
    /// instruction to each opponent the two are the same, and [`Players::Unable`] says it.
    /// Liliana, Waker of the Dead.
    OpponentsUnable,
    /// "Each opponent who didn't sacrifice a permanent or discard a card this way": the players
    /// among those the last [`crate::Effect::EachMayPay`] of the resolution offered its cost who
    /// did not pay it, because they declined or could not. Nobody before one. Osseous
    /// Sticktwister.
    Unpaid,
    /// "Each player who chose that number", "each player who didn't choose the lowest number":
    /// those whose number has this rank among the ones that the last
    /// [`crate::ChoiceEffect::EachPlayerRevealsSecretNumber`] of the resolution revealed. Nobody
    /// before one. Wheel of Misfortune. And "each opponent who chose silence"
    /// ([`crate::ChoiceEffect::SecretBinary`]). Prisoner's Dilemma.
    WithNumber(crate::NumberRank),
    /// "If one or more opponents had the highest result": all seats tied for the highest result
    /// retained in the last [`crate::ChoiceEffect::RollGroup`] of the resolution, the controller
    /// among them. Nobody before one. Chaos Dragon.
    HighestRollers,
    /// "Each opponent who didn't discard a [filter] card this way": the opponents of the
    /// effect's controller who own none of the cards that the last instruction to discard
    /// discarded and that pass the filter, because they had no card or discarded something
    /// else. Kroxa, Titan of Death's Hunger.
    DidntDiscard(&'static Filter),
    /// "Each opponent who didn't discard [count] [filter] cards this way": the opponents of the
    /// effect's controller who discarded fewer than `count` cards that pass the filter in the last
    /// instruction to discard, whether they chose other cards or had too few to discard. With a
    /// count of 1 it is [`Players::DidntDiscard`]. Garruk, Veiled Butcher.
    DidntDiscardCount { filter: &'static Filter, count: u8 },
    /// "Each player who sacrificed a permanent this way": the players who actually sacrificed at
    /// least one permanent in the preceding instruction ([CR 701.21a]): "To sacrifice a permanent,
    /// its controller moves it from the battlefield directly to its owner's graveyard." Each is the
    /// player who controlled the permanent as it was sacrificed, not its owner, and a token counts.
    /// The controller of a permanent that was an illegal target, or that can't be sacrificed, is
    /// none of them. Vaevictis Asmadi, the Dire.
    ///
    /// [CR 701.21a]: https://yawgatog.com/resources/magic-rules/#R70121a
    SacrificedThisWay,
    /// "Each player dealt damage this way": the players dealt positive damage by the last
    /// instruction to deal damage, whatever other instructions came since. A player whose damage was all prevented is none of them ([CR 615.6]): "If
    /// damage that would be dealt is prevented, it never happens." A player dealt it in place of
    /// another is one, and neither depends on what became of the player's life total. Chandra,
    /// Roaring Flame, Aurelia's Fury.
    ///
    /// [CR 615.6]: https://yawgatog.com/resources/magic-rules/#R6156
    DamagedThisWay,
    /// "Those opponents", "each opponent dealt damage": the different players dealt damage in the
    /// event that made the ability trigger, for "whenever one or more [sources] deal damage to
    /// your opponents" ([`crate::Trigger::sources_damage_players`]) alone. Each is one of them
    /// once, however many sources damaged it ([CR 603.2c]): "An ability triggers only once each
    /// time its trigger event occurs." An opponent that the damage made lose the game is still
    /// one of them. Breeches, Brazen Plunderer, Malcolm, Keen-Eyed Navigator.
    ///
    /// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
    DamagedOpponents,
    /// "Opponents with at least one matching vote when true, at least one unmatched vote
    /// otherwise": "each opponent who voted for a choice you voted for", or "a choice you didn't
    /// vote for", in the ballot whose end made the ability trigger
    /// ([`crate::Trigger::voting_finished`]). One with votes of both kinds is in both groups, and
    /// each is in a group once, however many votes they cast (see CR 701.38d). A copy that another
    /// player controls compares that player's votes. Erestor of the Council.
    VotingWithYou(bool),
    /// "You and [players]", who act together: "you and each opponent who ...". Model of Unity.
    YouAnd(&'static Players),
    /// The players to whom the ability's source dealt combat damage this turn, only as whose
    /// permanents a filter accepts: "each nonland permanent ... whose controller was dealt combat
    /// damage by this creature this turn" (Steel Hellkite). A source that has left the
    /// battlefield is read as it last existed there ([CR 608.2h]): "if it’s no longer in that
    /// zone, or if the effect has moved it from a public zone to a hidden zone, the effect uses
    /// the object’s last known information."
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    DealtCombatDamageByThisThisTurn,
    /// "Players this object attacked this turn": those it was declared as an attacker attacking,
    /// in any combat of the turn ([CR 508.6]). The controller of a planeswalker it attacked and
    /// the protector of a battle are none of them. Of [`Objects::This`] alone, which is read as it
    /// last existed once it has left ([CR 608.2h]): "the effect uses the object's last known
    /// information." Angel of Destiny's "each player this creature attacked this turn".
    ///
    /// [CR 508.6]: https://yawgatog.com/resources/magic-rules/#R5086
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    AttackedByThisTurn(Objects),
    /// "Each opponent who attacked you or a planeswalker you control this turn" ([CR 508.6]): "A
    /// player has “attacked [a player]” if the first player declared one or more creatures as
    /// attackers attacking the second player". An attack on a planeswalker counts for the player
    /// who controlled it as attackers were declared, and an attack on a battle for nobody. Only
    /// the static ability of a permanent that keeps these players from casting spells names them
    /// ([`crate::Governed::CastSpells`] with [`crate::When::Never`]), for its controller now.
    /// Sandswirl Wanderglyph.
    ///
    /// [CR 508.6]: https://yawgatog.com/resources/magic-rules/#R5086
    OpponentsWhoAttackedYou,
    /// "Each opponent who [did something] this turn" ([`crate::TurnDeed`]). Angelic Arbiter.
    OpponentsWho(crate::TurnDeed),
    /// "Each opponent who controls more [type] than you": more permanents of any of these types.
    /// Only a permanent's static ability that keeps them from casting spells or playing lands
    /// names them, and it compares each opponent with its controller. Ward of Bones.
    OpponentsControllingMore(crate::Types),
    /// "A player who controls more permanents than each other player": the one player with the
    /// most, whoever that is, and nobody while two or more are tied for the most. Lands and tokens
    /// count. A phased-out permanent doesn't (see [CR 702.26b]): "a phased-out permanent is treated
    /// as though it does not exist." Only a permanent's static ability that keeps that player from
    /// casting spells or playing lands names them. Damping Engine.
    ///
    /// [CR 702.26b]: https://yawgatog.com/resources/magic-rules/#R70226b
    ControllingMostPermanents,
    /// "Each player other than [players]", "each other player": everyone in the game (CR
    /// 102.1) but them.
    EachOther(&'static Players),
    /// "Enchanted player": the player the source Aura is attached to (see [CR 303.4b]).
    ///
    /// [CR 303.4b]: https://yawgatog.com/resources/magic-rules/#R3034b
    Enchanted,
    /// "Defending player", in an ability of an attacking creature: the player it attacks, or
    /// the controller of the planeswalker it attacks
    /// ([CR 508.5](https://yawgatog.com/resources/magic-rules/#R5085)): "If an ability of an
    /// attacking creature refers to a defending player, ... the defending player it's referring
    /// to is the player that creature is attacking, the controller of the planeswalker that
    /// creature is attacking, or the protector of the battle that creature is attacking. If
    /// that creature is no longer attacking, the defending player it's referring to is the
    /// player that creature was attacking before it was removed from combat". A trigger on one
    /// creature's attack or block records that player as it triggers
    /// ([`crate::Trigger::records_defending_player`]): annihilator's
    /// ([`crate::Ability::annihilator`]), and Leeching Sliver's of another creature. So does one on
    /// the creatures that attack one player ([`crate::Trigger::is_about_the_attacked_player`]). In the
    /// condition of a static ability about its own creature's attack, it is the player that
    /// creature attacks as blockers are declared ("can't be blocked as long as defending player
    /// controls an artifact", Neurok Spy), and each player it could attack as attackers are
    /// ("can't attack if defending player controls an untapped land", Branded Brawlers).
    DefendingPlayer,
    /// "They", "the chosen player" in a gift's effect ([CR 702.174d]): "“Gift a Food” means
    /// the effect is “The chosen player creates a Food token.”" The opponent chosen as the
    /// gift was promised, which the spell, and the permanent it becomes, remembers. Of a source
    /// whose gift was not promised, such as a permanent put onto the battlefield without
    /// being cast, nobody. Scrapshooter's "they draw a card".
    ///
    /// [CR 702.174d]: https://yawgatog.com/resources/magic-rules/#R702174d
    GiftRecipient,
    /// "That player", in a mode of a spell that says "An opponent chooses one —"
    /// ([`crate::Ability::opponent_chooses_mode`]): the opponent who chose the mode ([CR 700.2e]):
    /// "If there is more than one other player who could make such a choice, the spell or ability's
    /// controller decides which of those players will make the choice." A copy of the spell keeps
    /// that player ([CR 707.10]). Nobody once they have left the game. Misfortune.
    ///
    /// [CR 700.2e]: https://yawgatog.com/resources/magic-rules/#R7002e
    /// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
    ModeChooser,
    /// "The chosen player": the player the source chose as it entered
    /// ([`crate::Replacement::choose_as_enters`] of [`crate::ChosenKind::Player`] or
    /// [`crate::ChosenKind::Opponent`]), which it remembers, or within a resolution that chose
    /// one ([`crate::Effect::ChooseValue`]), the one it chose. Nobody where none was chosen or
    /// the chosen player has left the game. Nyxathid's "the chosen player's hand".
    Chosen,
    /// "You and that player", after "choose an opponent" ([`crate::Effect::ChooseValue`]): you and
    /// [`Players::Chosen`], who act together. Only you once the chosen player has left the game.
    /// Sylvan Offering.
    YouAndChosen,
    /// "You and that player", where [`Players::ThatPlayer`] is the other: "for each player who chose
    /// money, you and that player each create a Treasure token". Master of Ceremonies.
    YouAndThatPlayer,
    /// "You and defending player" ([CR 508.5]): "If an ability of an attacking creature refers
    /// to a defending player". Cait, Cage Brawler.
    ///
    /// [CR 508.5]: https://yawgatog.com/resources/magic-rules/#R5085
    YouAndDefendingPlayer,
    /// "You and those players", of a trigger on "attack one or more players"
    /// ([`crate::Declared::at_players`]): you and each player that one of the creatures it counted
    /// was declared attacking, whatever has become of the creature since. Zurzoth, Chaos Rider.
    YouAndAttacked,
    /// "One of the chosen players", in "whenever damage is dealt to one of the chosen players":
    /// either of the two the source chose as it entered ([`crate::ChosenKind::TwoPlayers`]). Only
    /// the trigger of a permanent on a player being dealt damage
    /// ([`crate::Trigger::player_dealt`]) names them, and its "that player" is the one who was.
    /// Sower of Discord.
    OneOfChosen,
    /// "The other chosen player": of the two the source chose as it entered, the one who is not
    /// [`Players::ThatPlayer`]. Nobody once they have left the game. Sower of Discord.
    OtherChosen,
    /// "Players who chose [word]": those who chose the word at this place in
    /// [`crate::Face::anchors`] as the source entered ([`crate::ChosenKind::WordOfEach`]). Only the
    /// filter of the permanents that a static ability of the source affects names them. Nobody for a
    /// source that entered without the choice, such as one that became a copy of a card with it (see
    /// CR 607.2d). Archangel of Strife.
    WhoChose(u8),
    /// "An opponent" of "X is the number of cards in an opponent's hand": the opponent chosen as this
    /// ability was announced, or its spell cast. Only [`crate::CostPart::GenericMana`] and
    /// [`crate::Governed::SpellXIs`] read it. Bargaining Table and Spoils of War.
    ChosenForCost,
    /// "The player to your right": the player still in the game whose turn comes last in turn order
    /// counted from you (see CR 101.4). With two players it is the other one. Hithlain Rope.
    RightOfController,
    /// "The opponent to your left": the next player still in the game to the left of each of these
    /// players (`true`), whose turn comes next in turn order, or to their right (see CR 101.4). With
    /// two players both are the other one. Barroom Brawl.
    NextSeated(&'static Players, bool),
    /// "The player with the most life or tied for most life" ([CR 702.105a]): every player in
    /// the game whose life total is equal to the greatest life total among players. Dethrone and
    /// Preacher of the Schism read it.
    ///
    /// [CR 702.105a]: https://yawgatog.com/resources/magic-rules/#R702105a
    MostLife,
    /// "The player with the lowest life total", and each player tied for it (see CR 119.1).
    LeastLife,
    /// Those of `players` for whom `condition` holds, read with each of them as "you" (as
    /// [`crate::Amount::PlayersWho`] and [`Recipients::PlayersWho`] do): "each player with
    /// exactly 13 life".
    Who(&'static Players, &'static crate::Condition),
    /// "Player who lost life this turn", a target's restriction: damage and life paid are life
    /// lost too (see [CR 119.3](https://yawgatog.com/resources/magic-rules/#R1193)).
    LostLifeThisTurn,
    /// "Who attacked this turn", a target's restriction: a player who declared at least one creature
    /// as an attacker this turn, whatever it attacked, as [`crate::Condition::AttackedThisTurn`]
    /// says. A creature put onto the battlefield attacking doesn't count (see CR 508.4). The caster
    /// is a legal target too. Fire and Brimstone.
    AttackedThisTurn,
    /// "The player who controlled that creature the last time it became blocked by that Wall": the
    /// player who controlled `attacker` when `blocker` last blocked it this turn. `attacker` may have
    /// left the battlefield since. Nobody if `blocker` has left, or never blocked it this turn.
    /// Glyph of Reincarnation.
    ControllerWhenBlockedBy {
        attacker: &'static Objects,
        blocker: &'static Objects,
    },
    /// "That player or that planeswalker's controller", as last known once it has left
    /// (see [CR 608.2h](https://yawgatog.com/resources/magic-rules/#R6082h)).
    TargetOrController(SpecIx),
    /// "A player you noted for cards with this name" (Cogwork Tracker): the players the game's
    /// setup notes for the player who is "you", which are none in a game with no draft.
    NotedInDraft(&'static str),
    /// "Each of your teammates", "target teammate"
    /// ([CR 102.3](https://yawgatog.com/resources/magic-rules/#R1023)): "In a multiplayer game
    /// between teams, a player's teammates are the other players on their team, and the
    /// player's opponents are all players not on their team." Nobody in a game without teams.
    EachTeammate,
}

/// What damage is dealt to
/// ([CR 120.1](https://yawgatog.com/resources/magic-rules/#R1201)): "Objects can deal damage
/// to battles, creatures, planeswalkers, and players."
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Recipients {
    /// "To you", "to each opponent", "to that player".
    Players(Players),
    /// "To target creature", "to each creature": the permanents among them.
    Permanents(Objects),
    /// "To each creature and each player", or, with [`Players::Target`] and
    /// [`Objects::Target`] of one spec, "to any target": the players and the permanents
    /// together. [`Recipients::target`] makes the second.
    Both(Players, Objects),
    /// "To each player who [condition]": those of the players for whom the condition holds,
    /// read with each of them as "you", as [`crate::Amount::PlayersWho`] counts them. "Each
    /// player who doesn't have max speed" is [`Players::EachPlayer`] whose speed is less than 4
    /// (see [CR 702.179e]): "A player has max speed if their speed is 4." Only an undivided
    /// [`crate::Effect::DealDamage`] reads it. Outpace Oblivion.
    ///
    /// [CR 702.179e]: https://yawgatog.com/resources/magic-rules/#R702179e
    PlayersWho(Players, &'static crate::Condition),
    /// "The player or planeswalker it's attacking", of the one attacking creature that these
    /// name: the creature the ability triggered on ([`Objects::TriggeredOn`]) or its source
    /// ([`Objects::This`]). Attackers are declared one by one with what each attacks (see
    /// [CR 508.1b]): "the active player announces which player, planeswalker, or battle each of
    /// the chosen creatures is attacking." A creature that has left combat is read as it last was
    /// attacking, and one that attacks a battle names nobody. Only an [`crate::Effect::DealDamage`] of an ability that triggers on one
    /// creature's attack or block reads it. Cavalcade of Calamity and Rakdos Roustabout.
    ///
    /// [CR 508.1b]: https://yawgatog.com/resources/magic-rules/#R5081b
    AttackedBy(Objects),
    /// "Target player or planeswalker and each creature that player or that planeswalker's
    /// controller controls": the one target of that spec, and the creatures of the player it is
    /// or of the player who controls it as the damage is dealt. A planeswalker's controller is
    /// not dealt damage. Only an [`crate::Effect::DealDamage`] of an amount that is not divided
    /// reads it ([`crate::effect::build::target_and_their_creatures`]). Chandra, Pyrogenius.
    TargetAndCreatures(SpecIx),
    /// "To a random opponent": one opponent of the effect's controller, each as likely, picked as
    /// the damage is dealt. It is no target (see CR 115.10a), so hexproof doesn't stop it. Only an
    /// [`crate::Effect::DealDamage`] of an amount that is not divided reads it.
    RandomOpponent,
}

impl Recipients {
    /// "The player or planeswalker it's attacking" of this creature: [`Recipients::AttackedBy`] of
    /// [`Objects::This`]. Scorch Spitter.
    #[allow(non_upper_case_globals, reason = "card files name it as a variant")]
    pub const AttackedByThis: Recipients = Recipients::AttackedBy(Objects::This);

    /// Whether it is every player and every permanent, which Oracle text leaves unsaid: "Prevent
    /// all combat damage that would be dealt this turn."
    #[must_use]
    pub const fn are_everything(&self) -> bool {
        matches!(
            self,
            Recipients::Both(
                Players::EachPlayer,
                Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::Any,
                } | Objects::InZoneOf {
                    zone: Zone::Battlefield,
                    players: Players::EachPlayer,
                    filter: Filter::Any,
                }
            )
        )
    }

    /// Whether it reads what a cost took ([`Objects::Paid`]).
    pub const fn names_paid(&self) -> bool {
        match self {
            Recipients::Players(players) => players.names_paid(),
            Recipients::Permanents(objects) | Recipients::AttackedBy(objects) => {
                objects.names_paid()
            }
            Recipients::Both(players, objects) => players.names_paid() || objects.names_paid(),
            Recipients::PlayersWho(players, condition) => {
                players.names_paid() || condition.names_paid()
            }
            Recipients::TargetAndCreatures(_) | Recipients::RandomOpponent => false,
        }
    }

    /// Whether these are exactly "you" and "permanents you control".
    pub const fn is_you_and_yours(&self) -> bool {
        matches!(
            self,
            Recipients::Both(
                Players::You,
                Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::Whose(Players::You),
                },
            )
        )
    }

    /// The target of the `spec`th instance of the word "target", which may be a player or a
    /// permanent, as "any target" is ([`crate::TargetKind::PermanentOrPlayer`]).
    pub const fn target(spec: SpecIx) -> Recipients {
        Recipients::Both(Players::Target(spec), Objects::Target(spec))
    }
}
