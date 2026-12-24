//! Triggers on a declaration of attackers that say how many creatures attack: "whenever you
//! attack", "whenever this creature and at least two other creatures attack" (battalion),
//! "whenever you attack with three or more creatures" and "whenever [subject] attacks alone".

use super::{Subject, Trigger, TriggerEvent};
use crate::effect::Players;
use crate::filter::Filter;

/// How many creatures a declaration of attackers must have, for
/// [`TriggerEvent::AttacksWith`] and [`TriggerEvent::PlayerAttacks`], packed in one byte: the
/// low five bits are the number (at most 31), the sixth counts only attackers of the
/// ability's controller, the seventh counts each attacked player separately and the top bit says "exactly" rather than "at least".
///
/// The number is part of the trigger event, not an intervening "if" clause, so it is read
/// once, as the attackers are declared: a creature removed from combat before the ability
/// resolves changes nothing ([CR 508.3a]): "An ability that reads 'Whenever [a creature]
/// attacks, . . .' triggers if that creature is declared as an attacker." A creature put onto
/// the battlefield attacking was never declared, so it is not counted.
///
/// [CR 508.3a]: https://yawgatog.com/resources/magic-rules/#R5083a
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Declared(u8);

impl Declared {
    /// The bit that says "exactly" rather than "at least".
    const EXACTLY: u8 = 0x80;
    /// Count separately for each attacked player.
    const PLAYER: u8 = 0x40;

    /// "Attack a player with ...", excluding attacks on planeswalkers and battles.
    #[must_use]
    pub const fn at_player(self) -> Self {
        Self(self.0 | Self::PLAYER)
    }

    /// Whether the declaration is counted separately for each attacked player.
    pub const fn per_player(self) -> bool {
        self.0 & Self::PLAYER != 0
    }

    /// Count only the creatures that attack the ability's controller.
    const YOU: u8 = 0x20;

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

    /// The bits of the number.
    const NUMBER: u8 = 0x1f;

    /// "One or more": any declaration that has the subject's creature in it.
    pub const ANY: Declared = Declared::at_least(1);
    /// "Attacks alone" ([CR 506.5]): "A creature attacks alone if it's the only creature
    /// declared as an attacker during the declare attackers step."
    ///
    /// [CR 506.5]: https://yawgatog.com/resources/magic-rules/#R5065
    pub const ALONE: Declared = Declared::exactly(1);

    /// "[n] or more" creatures, or "and at least [n - 1] other creatures" when the trigger names
    /// one of them.
    ///
    /// # Panics
    ///
    /// If `n` is above 31.
    pub const fn at_least(n: u8) -> Declared {
        assert!(n <= Self::NUMBER);
        Declared(n)
    }

    /// Exactly `n` creatures.
    ///
    /// # Panics
    ///
    /// If `n` is above 31.
    pub const fn exactly(n: u8) -> Declared {
        assert!(n <= Self::NUMBER);
        Declared(n | Self::EXACTLY)
    }

    /// The number of creatures.
    pub const fn number(self) -> u8 {
        self.0 & Self::NUMBER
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

    /// "Whenever [subject] attacks alone", a creature of an attack by [whose]
    /// ([`TriggerEvent::AttacksWith`] with [`Declared::ALONE`]): exalted's, Rafiq of the
    /// Many's and Angelic Benediction's.
    pub const fn attacks_alone(subject: Subject, whose: Players) -> Trigger {
        Trigger::attacks_with(subject, Declared::ALONE, whose)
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
}
