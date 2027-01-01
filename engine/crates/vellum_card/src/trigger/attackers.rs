//! Triggers on a declaration of attackers that say how many creatures attack: "whenever you
//! attack", "whenever this creature and at least two other creatures attack" (battalion),
//! "whenever you attack with three or more creatures" and "whenever [subject] attacks alone". Also
//! how many creatures block one attacker: "whenever [subject] becomes blocked by two or more
//! creatures".

use super::{Subject, Trigger, TriggerEvent};
use crate::effect::Players;
use crate::filter::Filter;

/// How many creatures a declaration of attackers must have, for
/// [`TriggerEvent::AttacksWith`] and [`TriggerEvent::PlayerAttacks`], packed in two bytes: the
/// low five bits are the number (at most 31), the sixth counts only attackers of the
/// ability's controller, the seventh counts each attacked player separately, the eighth says
/// "exactly" rather than "at least", the ninth counts only attackers of planeswalkers the
/// ability's controller controls, the tenth counts each attacked planeswalker separately, the
/// eleventh counts only attackers of opponents of the ability's controller, the twelfth counts
/// only attackers of the player the ability's source enchants, the thirteenth counts only the
/// attacks between that player and the ability's controller, the fourteenth counts an attack on
/// a planeswalker with those on the player who controls it, and the fifteenth counts only
/// attackers of players and has the trigger record those players.
///
/// The number is part of the trigger event, not an intervening "if" clause, so it is read
/// once, as the attackers are declared: a creature removed from combat before the ability
/// resolves changes nothing ([CR 508.3a]): "An ability that reads 'Whenever [a creature]
/// attacks, . . .' triggers if that creature is declared as an attacker." A creature put onto
/// the battlefield attacking was never declared, so it is not counted.
///
/// [CR 508.3a]: https://yawgatog.com/resources/magic-rules/#R5083a
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Declared(u16);

impl Declared {
    /// The bit that says "exactly" rather than "at least".
    const EXACTLY: u16 = 0x80;
    /// Count separately for each attacked player.
    const PLAYER: u16 = 0x40;

    /// "Attack a player with ...", excluding attacks on planeswalkers and battles.
    #[must_use]
    pub const fn at_player(self) -> Self {
        Self(self.0 | Self::PLAYER)
    }

    /// Whether the declaration is counted separately for each attacked player.
    pub const fn per_player(self) -> bool {
        self.0 & Self::PLAYER != 0
    }

    /// Count separately for each attacked planeswalker.
    const PLANESWALKER: u16 = 0x200;

    /// "Attack a player or planeswalker with ...": counted separately for each player and each
    /// planeswalker that is attacked, and never for a battle ([CR 508.3e]): such an ability
    /// "triggers if one or more creatures the first player controls are declared as attackers
    /// attacking the second player." So attacking a player and a planeswalker that player
    /// controls triggers it twice. Rigo, Streetwise Mentor's "Whenever you attack a player or
    /// planeswalker with one or more creatures with power 1 or less".
    ///
    /// [CR 508.3e]: https://yawgatog.com/resources/magic-rules/#R5083e
    #[must_use]
    pub const fn at_player_or_planeswalker(self) -> Self {
        Self(self.0 | Self::PLAYER | Self::PLANESWALKER)
    }

    /// Whether the declaration is counted separately for each attacked planeswalker too.
    pub const fn per_planeswalker(self) -> bool {
        self.0 & Self::PLANESWALKER != 0
    }

    /// Count only the creatures that attack the ability's controller.
    const YOU: u16 = 0x20;

    /// "Attack you": only the creatures that attack the ability's controller are counted, never
    /// one that attacks a planeswalker they control or a battle they protect. Sabotage
    /// Strategist's "Whenever one or more creatures attack you, those creatures get -1/-0 until
    /// end of turn", whose creatures are [`crate::Objects::Carried`].
    #[must_use]
    pub const fn at_you(self) -> Self {
        Self(self.0 | Self::YOU)
    }

    /// Whether only the creatures that attack the ability's controller are counted.
    pub const fn is_at_you(self) -> bool {
        self.0 & Self::YOU != 0
    }

    /// Count only the creatures that attack a planeswalker the ability's controller controls.
    const YOUR_PLANESWALKERS: u16 = 0x100;

    /// "Attacks one or more planeswalkers you control" ([CR 508.3b]): such an ability "triggers
    /// if one or more creatures are declared as attackers attacking that player or permanent."
    /// It triggers once for the declaration, however many creatures attack however many of those
    /// planeswalkers, and never for a creature that attacks the player or a battle. Mila, Crafty
    /// Companion.
    ///
    /// [CR 508.3b]: https://yawgatog.com/resources/magic-rules/#R5083b
    #[must_use]
    pub const fn at_your_planeswalkers(self) -> Self {
        Self(self.0 | Self::YOUR_PLANESWALKERS)
    }

    /// "Attacks a planeswalker you control with one or more creatures" (see [CR 508.3b]): as
    /// [`Declared::at_your_planeswalkers`], but it triggers once for each of those planeswalkers that
    /// is attacked, however many creatures attack it. Oath of Kaya.
    ///
    /// [CR 508.3b]: https://yawgatog.com/resources/magic-rules/#R5083b
    #[must_use]
    pub const fn at_each_of_your_planeswalkers(self) -> Self {
        Self(self.0 | Self::YOUR_PLANESWALKERS | Self::PLANESWALKER)
    }

    /// Whether the declaration is counted separately for each player or planeswalker attacked.
    pub const fn per_defender(self) -> bool {
        self.per_player() || self.per_planeswalker()
    }

    /// Whether only the creatures that attack planeswalkers of the ability's controller are
    /// counted.
    pub const fn is_at_your_planeswalkers(self) -> bool {
        self.0 & Self::YOUR_PLANESWALKERS != 0
    }

    /// Count only the creatures that attack an opponent of the ability's controller.
    const OPPONENT: u16 = 0x400;

    /// "Attack one of your opponents": counted separately for each opponent of the ability's
    /// controller who is attacked, whoever's creatures attack them, and never for a planeswalker
    /// or a battle ([CR 508.3b]): such an ability "triggers if one or more creatures are declared
    /// as attackers attacking that player or permanent." Garruk, Curse Breaker's "whenever one or
    /// more creatures attack one of your opponents, those creatures get +2/+2", whose creatures
    /// are [`crate::Objects::Carried`].
    ///
    /// [CR 508.3b]: https://yawgatog.com/resources/magic-rules/#R5083b
    #[must_use]
    pub const fn at_an_opponent(self) -> Self {
        Self(self.0 | Self::PLAYER | Self::OPPONENT)
    }

    /// Whether only the creatures that attack opponents of the ability's controller are counted,
    /// separately for each of those opponents.
    pub const fn is_at_an_opponent(self) -> bool {
        self.0 & Self::OPPONENT != 0 && self.per_player()
    }

    /// Count the attackers of a player's planeswalkers with those of the player.
    const WITH_PLANESWALKERS: u16 = 0x2000;

    /// "Attack one of your opponents or a planeswalker they control": as
    /// [`Declared::at_an_opponent`], but the creatures that attack a planeswalker an opponent
    /// controls are in the group of that opponent, so each opponent makes it trigger at most once
    /// for a declaration ([CR 508.3b]): such an ability "triggers if one or more creatures are
    /// declared as attackers attacking that player or permanent." The planeswalker is its
    /// controller's, whoever owns it, and an attack on a battle is never counted. Frontier
    /// Warmonger.
    ///
    /// [CR 508.3b]: https://yawgatog.com/resources/magic-rules/#R5083b
    #[must_use]
    pub const fn at_an_opponent_or_their_planeswalkers(self) -> Self {
        let declared = self.at_an_opponent();
        Self(declared.0 | Self::WITH_PLANESWALKERS)
    }

    /// Whether the attackers of a player's planeswalkers are counted with those of the player.
    pub const fn is_with_planeswalkers(self) -> bool {
        self.0 & Self::WITH_PLANESWALKERS != 0
    }

    /// "One or more of your opponents are attacked" ([CR 508.3b]): such an ability "triggers if
    /// one or more creatures are declared as attackers attacking that player or permanent." It
    /// triggers once for the declaration, however many creatures attack however many of those
    /// opponents and whoever controls the creatures, and never for a creature that attacks a
    /// planeswalker or a battle. Party Dude.
    ///
    /// [CR 508.3b]: https://yawgatog.com/resources/magic-rules/#R5083b
    #[must_use]
    pub const fn at_your_opponents(self) -> Self {
        Self(self.0 | Self::OPPONENT)
    }

    /// Whether only the creatures that attack opponents of the ability's controller are counted,
    /// all of them together.
    pub const fn is_at_your_opponents(self) -> bool {
        self.0 & Self::OPPONENT != 0 && !self.per_player()
    }

    /// Count only the creatures that attack the player the ability's source enchants.
    const ENCHANTED: u16 = 0x800;

    /// "Enchanted player is attacked" ([CR 508.3b]): such an ability "triggers if one or more
    /// creatures are declared as attackers attacking that player or permanent." It triggers once
    /// for the declaration, however many creatures attack that player and whoever controls them,
    /// and never for a creature that attacks a planeswalker or a battle. Curse of Opulence. With
    /// [`Players::You`] attacking it is "whenever you attack enchanted player".
    ///
    /// [CR 508.3b]: https://yawgatog.com/resources/magic-rules/#R5083b
    #[must_use]
    pub const fn at_enchanted_player(self) -> Self {
        Self(self.0 | Self::PLAYER | Self::ENCHANTED)
    }

    /// Whether only the creatures that attack the player the ability's source enchants are counted.
    pub const fn is_at_enchanted_player(self) -> bool {
        self.0 & Self::ENCHANTED != 0
    }

    /// Count only the creatures with which one of the ability's controller and the enchanted player
    /// attacks the other.
    const BETWEEN: u16 = 0x1000;

    /// "You attack enchanted opponent or a planeswalker they control or ... they attack you or a
    /// planeswalker you control" ([CR 508.3b]): such an ability "triggers if one or more creatures
    /// are declared as attackers attacking that player or permanent." It triggers once for the
    /// declaration, however many creatures attack the other of the two players or their
    /// planeswalkers, and never for a battle or for an attack that a third player makes or meets.
    /// The planeswalker is its controller's, whoever owns it. Tenuous Truce.
    ///
    /// [CR 508.3b]: https://yawgatog.com/resources/magic-rules/#R5083b
    #[must_use]
    pub const fn between_you_and_enchanted(self) -> Self {
        Self(self.0 | Self::BETWEEN)
    }

    /// Whether only the attacks between the ability's controller and the enchanted player are
    /// counted.
    pub const fn is_between_you_and_enchanted(self) -> bool {
        self.0 & Self::BETWEEN != 0
    }

    /// Count only the creatures that attack a player, and record which players those are.
    const PLAYERS: u16 = 0x4000;

    /// "Attack one or more players" ([CR 508.3e]): such an ability "triggers if one or more
    /// creatures the first player controls are declared as attackers attacking the second player."
    /// It triggers once for the declaration, however many players are attacked, and never for a
    /// creature that attacks a planeswalker or a battle. Its effect names those players, and you, as
    /// [`crate::Players::YouAndAttacked`]. Zurzoth, Chaos Rider.
    ///
    /// [CR 508.3e]: https://yawgatog.com/resources/magic-rules/#R5083e
    #[must_use]
    pub const fn at_players(self) -> Self {
        Self(self.0 | Self::PLAYERS)
    }

    /// Whether only the creatures that attack players are counted, all of them together.
    pub const fn is_at_players(self) -> bool {
        self.0 & Self::PLAYERS != 0
    }

    /// Whether it is "one or more [attackers] attack one or more players" and nothing else.
    pub const fn is_only_at_players(self) -> bool {
        self.0 == Self::ANY.at_players().0
    }

    /// The bits of the number.
    const NUMBER: u16 = 0x1f;

    /// "One or more": any declaration that has the subject's creature in it.
    pub const ANY: Declared = Declared::at_least(1);
    /// "Attacks alone" ([CR 506.5]): "A creature attacks alone if it's the only creature
    /// declared as an attacker during the declare attackers step."
    ///
    /// [CR 506.5]: https://yawgatog.com/resources/magic-rules/#R5065
    pub const ALONE: Declared = Declared::exactly(1);
    /// "Attacks a player alone" ([CR 506.6]): "A creature attacks a player alone if it's declared
    /// as an attacker attacking a player during the declare attackers step and no other creature
    /// is declared as an attacker attacking that player."
    ///
    /// [CR 506.6]: https://yawgatog.com/resources/magic-rules/#R5066
    pub const ALONE_AT_A_PLAYER: Declared = Declared::ALONE.at_player();

    /// "[n] or more" creatures, or "and at least [n - 1] other creatures" when the trigger names
    /// one of them.
    ///
    /// # Panics
    ///
    /// If `n` is above 31.
    pub const fn at_least(n: u8) -> Declared {
        assert!((n as u16) <= Self::NUMBER);
        Declared(n as u16)
    }

    /// Exactly `n` creatures.
    ///
    /// # Panics
    ///
    /// If `n` is above 31.
    pub const fn exactly(n: u8) -> Declared {
        assert!((n as u16) <= Self::NUMBER);
        Declared(n as u16 | Self::EXACTLY)
    }

    /// The number of creatures.
    pub const fn number(self) -> u8 {
        (self.0 & Self::NUMBER) as u8
    }

    /// Whether the number is exact rather than a least number.
    pub const fn is_exact(self) -> bool {
        self.0 & Self::EXACTLY != 0
    }

    /// Whether a declaration of `count` creatures satisfies this.
    pub const fn admits(self, count: u64) -> bool {
        let n = self.number() as u64;
        if self.is_exact() {
            count == n
        } else {
            count >= n
        }
    }
}

impl Trigger {
    /// "Whenever this creature and at least two other creatures attack": battalion's trigger
    /// ([`crate::phrases::battalion`]), Boros Elite's and Firemane Avenger's.
    pub const BATTALION: Trigger =
        Trigger::attacks_with(Subject::This, Declared::at_least(3), Players::You);

    /// "Whenever [whose] attack" ([`TriggerEvent::PlayerAttacks`] with [`Declared::ANY`]).
    pub const fn attack(whose: Players) -> Trigger {
        Trigger::of(
            TriggerEvent::PlayerAttacks(Declared::ANY),
            Subject::A(Filter::Any),
        )
        .whose(whose)
    }

    /// "Whenever [whose] attack with [declared] [attackers]": Armasaur Guide's "Whenever you
    /// attack with three or more creatures" is
    /// `attack_with(Players::You, creature(), Declared::at_least(3))`, and Argent Dais's
    /// "Whenever two or more creatures attack" is the same with [`Players::EachPlayer`] and
    /// `Declared::at_least(2)`. The trigger's amount is the number of `attackers` declared.
    pub const fn attack_with(whose: Players, attackers: Filter, declared: Declared) -> Trigger {
        Trigger::of(TriggerEvent::PlayerAttacks(declared), Subject::A(attackers)).whose(whose)
    }

    /// "Whenever you attack with this creature and/or [others]", once for a declaration with any of
    /// them among its attackers, however many there are. Ainok Strike Leader.
    pub const fn attack_with_this_or(others: Filter) -> Trigger {
        Trigger::of(
            TriggerEvent::PlayerAttacks(Declared::ANY),
            Subject::ThisOr(others),
        )
        .whose(Players::You)
    }

    /// "Whenever one or more [attackers] you control attack one or more players"
    /// ([`Declared::at_players`]). Zurzoth, Chaos Rider.
    pub const fn attack_players(attackers: Filter) -> Trigger {
        Trigger::attack_with(Players::You, attackers, Declared::ANY.at_players())
    }

    /// Whether it records the players that the creatures it counts attack
    /// ([`Declared::at_players`]), which take the place of an amount.
    pub const fn records_attacked_players(&self) -> bool {
        matches!(self.event, TriggerEvent::PlayerAttacks(declared) if declared.is_at_players())
    }

    /// "Whenever [whose] attacks one or more planeswalkers you control"
    /// ([`Declared::at_your_planeswalkers`]).
    pub const fn attacks_your_planeswalkers(whose: Players) -> Trigger {
        Trigger::attack_with(whose, Filter::Any, Declared::ANY.at_your_planeswalkers())
    }

    /// "Whenever [whose] attacks a planeswalker you control with one or more creatures", once for each
    /// such planeswalker ([`Declared::at_each_of_your_planeswalkers`]). The attacking player is
    /// [`Players::ThatPlayer`].
    pub const fn attacks_each_of_your_planeswalkers(whose: Players) -> Trigger {
        let declared = Declared::ANY.at_each_of_your_planeswalkers();
        Trigger::attack_with(whose, Filter::Any, declared)
    }

    /// "Whenever one or more [attackers] attack one of your opponents", whoever controls them, once
    /// for each opponent that a group with such an attacker attacks ([`Declared::at_an_opponent`]).
    /// Its effect names that opponent as [`Players::DefendingPlayer`] or [`Players::ThatPlayer`],
    /// and the group's `attackers` as [`crate::Objects::Carried`]. Squall, Gunblade Duelist.
    pub const fn attack_group_at_opponent(attackers: Filter) -> Trigger {
        let declared = Declared::ANY.at_an_opponent();
        Trigger::attack_with(Players::EachPlayer, attackers, declared)
    }

    /// "Whenever one or more [attackers] attack one of your opponents or a planeswalker they control":
    /// [`Trigger::attack_group_at_opponent`], with the attackers of that opponent's planeswalkers in
    /// the group ([`Declared::at_an_opponent_or_their_planeswalkers`]). Batch attackers declared
    /// against opponents or their planeswalkers. Frontier Warmonger.
    pub const fn attack_group_at_opponent_or_planeswalkers(attackers: Filter) -> Trigger {
        let declared = Declared::ANY.at_an_opponent_or_their_planeswalkers();
        Trigger::attack_with(Players::EachPlayer, attackers, declared)
    }

    /// Whether it triggers apart for each player attacked ("whenever you attack a player",
    /// "whenever one or more creatures attack one of your opponents"), so that the player it is
    /// about is the one attacked, whom its effect may call "defending player"
    /// ([`Players::DefendingPlayer`]) or "that player" ([`Players::ThatPlayer`]), never the
    /// attacking player ([CR 508.5a]): "any rule, object, or effect that refers to a “defending
    /// player” refers to one specific defending player, not to all of the defending players." One
    /// that triggers for each planeswalker attacked too has no such player.
    ///
    /// [CR 508.5a]: https://yawgatog.com/resources/magic-rules/#R5085a
    pub const fn is_about_the_attacked_player(&self) -> bool {
        matches!(self.event, TriggerEvent::PlayerAttacks(declared)
            if declared.per_player() && !declared.per_planeswalker())
            && self.alternative.is_none()
    }

    /// "Whenever one or more of your opponents are attacked", by any player's creatures
    /// ([`Declared::at_your_opponents`]).
    pub const fn your_opponents_are_attacked() -> Trigger {
        let declared = Declared::ANY.at_your_opponents();
        Trigger::attack_with(Players::EachPlayer, Filter::Any, declared)
    }

    /// "Whenever enchanted player is attacked", by any player's creatures
    /// ([`Declared::at_enchanted_player`]). Its effect names the player who was attacked as
    /// [`Players::ThatPlayer`], even once the Aura has left or enchants someone else.
    pub const fn enchanted_player_is_attacked() -> Trigger {
        let declared = Declared::ANY.at_enchanted_player();
        Trigger::attack_with(Players::EachPlayer, Filter::Any, declared)
    }

    /// "When you attack enchanted opponent or a planeswalker they control or when they attack you or
    /// a planeswalker you control" ([`Declared::between_you_and_enchanted`]).
    pub const fn you_and_enchanted_attack() -> Trigger {
        let declared = Declared::ANY.between_you_and_enchanted();
        Trigger::attack_with(Players::EachPlayer, Filter::Any, declared)
    }

    /// "Whenever [subject] attacks alone", a creature of an attack by [whose]
    /// ([`TriggerEvent::AttacksWith`] with [`Declared::ALONE`]): exalted's, Rafiq of the
    /// Many's and Angelic Benediction's.
    pub const fn attacks_alone(subject: Subject, whose: Players) -> Trigger {
        Trigger::attacks_with(subject, Declared::ALONE, whose)
    }

    /// "Whenever [subject] attacks a player alone", a creature of an attack by [whose]
    /// ([`Declared::ALONE_AT_A_PLAYER`]): once for each player that one creature attacks, however
    /// many creatures attack others. Yuriko, Blade of the Mighty.
    pub const fn attacks_a_player_alone(subject: Subject, whose: Players) -> Trigger {
        Trigger::attacks_with(subject, Declared::ALONE_AT_A_PLAYER, whose)
    }

    /// "Whenever [subject] and at least [n - 1] other creatures attack", a creature of an
    /// attack by [whose] in a declaration of as many creatures as `declared` says
    /// ([`TriggerEvent::AttacksWith`]): battalion's ([`crate::phrases::battalion`], Boros
    /// Elite) and Glimmer Lens's "Whenever equipped creature and at least one other creature
    /// attack" (`attacks_with(Subject::AttachedTo, Declared::at_least(2), Players::You)`).
    pub const fn attacks_with(subject: Subject, declared: Declared, whose: Players) -> Trigger {
        Trigger::of(TriggerEvent::AttacksWith(declared), subject).whose(whose)
    }

    /// "Whenever [subject] attacks [whose]", such as dethrone's "Whenever this creature attacks
    /// the player with the most life or tied for most life" ([`Players::MostLife`]).
    #[must_use]
    pub const fn attacking(self, whose: Players) -> Trigger {
        assert!(matches!(self.event, TriggerEvent::Attacks));
        self.whose(whose)
    }

    /// "Whenever one or more [attackers] attack you and aren't blocked", once for the declaration of
    /// blockers however many of them there are ([CR 603.2c]): "An ability triggers only once each
    /// time its trigger event occurs." Only attacks on the ability's controller count, never one on
    /// a planeswalker they control or a battle they protect. Its effect names the player who
    /// controls those creatures as [`Players::ThatPlayer`], and none of the creatures. Coveted
    /// Jewel.
    ///
    /// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
    pub const fn one_or_more_unblocked_attack_you(attackers: Filter) -> Trigger {
        Trigger::of(TriggerEvent::AttacksAndIsntBlocked, Subject::A(attackers))
            .whose(Players::You)
            .batched()
    }

    /// "Whenever [subject] and at least one other creature matching `other` attack", in an
    /// attack by `whose` ([`TriggerEvent::AttacksWithOther`]): training's
    /// ([`crate::Ability::TRAINING`], Gryff Rider, Hopeful Initiate).
    pub const fn attacks_with_other(
        subject: Subject,
        other: &'static Filter,
        whose: Players,
    ) -> Trigger {
        Trigger::of(TriggerEvent::AttacksWithOther(other), subject).whose(whose)
    }

    /// "Whenever [subject] and at least [n] [creatures] attack", in an attack by `whose`
    /// ([`TriggerEvent::AttacksWithAtLeast`]). The text doesn't say "other", so the subject is
    /// counted too if `creatures` accepts it. They are counted once, as the attackers are declared
    /// ([CR 508.3a]). Goldbug, Scrappy Scout's "Whenever Goldbug and at least one Human attack".
    ///
    /// # Panics
    ///
    /// If `n` is 0.
    ///
    /// [CR 508.3a]: https://yawgatog.com/resources/magic-rules/#R5083a
    pub const fn attacks_with_at_least(
        subject: Subject,
        n: u8,
        creatures: &'static Filter,
        whose: Players,
    ) -> Trigger {
        assert!(n >= 1);
        Trigger::of(TriggerEvent::AttacksWithAtLeast(n, creatures), subject).whose(whose)
    }

    /// "Whenever [subject] becomes blocked by [n] or more creatures", once for each attacker so
    /// blocked ([CR 509.3e]): "the ability triggers if the creature blocks or is blocked by that
    /// many creatures when blockers are declared. Effects that add or remove blockers can also
    /// cause such abilities to trigger." The blockers of different attackers are never added
    /// together. The attacker is the trigger's object ([`crate::Objects::TriggeredOn`]), and what
    /// becomes of the blockers after that changes nothing. Seifer, Balamb Rival.
    ///
    /// # Panics
    ///
    /// If `n` is below 2: one or more is [`Trigger::BECOMES_BLOCKED`] or
    /// [`Trigger::becomes_blocked_by_one_or_more`].
    ///
    /// [CR 509.3e]: https://yawgatog.com/resources/magic-rules/#R5093e
    pub const fn becomes_blocked_by_at_least(subject: Subject, n: u8) -> Trigger {
        assert!(n >= 2);
        Trigger::of(TriggerEvent::BecomesBlockedByAtLeast(n), subject)
    }
}
