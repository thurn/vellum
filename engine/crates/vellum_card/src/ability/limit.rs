//! How often an activated ability may be activated, beyond its timing: once each turn, only
//! once, and the keywords boast, exhaust and power-up.

use super::{Ability, AbilityKind, OfKind};
use crate::effect::{Amount, Condition, Players};
use crate::filter::Filter;
use crate::trigger::{Act, Declared, Subject, Trigger, TriggerEvent};

/// How often an activated ability may be activated, beyond its timing. The restriction
/// stays with the object if its controller changes ([CR 602.5b]): "If an activated ability
/// has a restriction on its use (for example, 'Activate only once each turn'), the restriction
/// continues to apply to that object even if its controller changes."
///
/// [CR 602.5b]: https://yawgatog.com/resources/magic-rules/#R6025b
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Limit {
    None,
    /// "Activate only once each turn." (CR 602.5b), or of a triggered ability "This ability
    /// triggers only once each turn." ([`Ability::triggers_once_each_turn`]), as on Magda,
    /// the Hoardmaster and Blood Hustler.
    OnceEachTurn,
    /// Boast ([`Ability::boast`]): once each turn, and only if this creature attacked this turn.
    /// Duskwielder and Axgard Braggart have it.
    Boast,
    /// Exhaust ([`Ability::exhaust`]): only once for this object. Loot, the Pathfinder and Camera
    /// Launcher have it.
    Exhaust,
    /// Power-up ([`Ability::power_up`]): only once for this object, and it costs less the turn
    /// the object entered. Volcanic Villain and Aerial Doombot have it.
    PowerUp,
    /// Of a triggered ability, "for the first time each turn" said after its trigger event
    /// ([`Ability::first_time_each_turn`]): Heartfire Hero's, Seedglaive Mentor's and Attended
    /// Healer's.
    FirstTimeEachTurn,
    /// Of a triggered ability, "Do this only once each turn." said after an effect that offers
    /// a choice ([`Ability::do_only_once_each_turn`]): Irreverent Gremlin's and Ancient
    /// Cornucopia's.
    DoOnceEachTurn,
    /// "Activate only once." ([CR 602.5b]): "If an activated ability has a restriction on its
    /// use ..., the restriction continues to apply to that object even if its controller
    /// changes." Not an exhaust ability (see CR 702.177a). Thought Shucker's "and only once".
    ///
    /// [CR 602.5b]: https://yawgatog.com/resources/magic-rules/#R6025b
    Once,
    /// "Activate no more than twice each turn." ([`Ability::activate_twice_each_turn`]), as Vampire
    /// Bats says, or of a triggered ability "This ability triggers only twice each turn."
    /// ([`Ability::triggers_twice_each_turn`]), as the one Nadu, Winged Wisdom gives.
    TwiceEachTurn,
    /// "Activate no more than three times each turn." ([CR 602.5b]), as Manaforge Cinder says
    /// ([`Ability::activate_three_times_each_turn`]).
    ///
    /// [CR 602.5b]: https://yawgatog.com/resources/magic-rules/#R6025b
    ThriceEachTurn,
    /// "Activate no more times each turn than [amount]" ([CR 602.5b]). The amount is read each time
    /// a player would activate the ability, with the controller of its object as "you", and is
    /// compared with the activations of this object this turn, by whichever player and whatever
    /// became of them. The ability holds the amount ([`Ability::limit_amount`]). A smaller amount afterwards undoes none of them. Withering Wisps
    /// ([`Ability::activate_no_more_times_than`]).
    ///
    /// [CR 602.5b]: https://yawgatog.com/resources/magic-rules/#R6025b
    EachTurnUpToAmount,
}

impl Limit {
    /// The name of the variant of a limit written as a keyword before the ability's cost, as
    /// "Boast — {1}:": `Boast`, `Exhaust` or `PowerUp`. `None` for the others.
    pub const fn keyword_name(self) -> Option<&'static str> {
        match self {
            Limit::Boast => Some("Boast"),
            Limit::Exhaust => Some("Exhaust"),
            Limit::PowerUp => Some("PowerUp"),
            Limit::None
            | Limit::OnceEachTurn
            | Limit::FirstTimeEachTurn
            | Limit::DoOnceEachTurn
            | Limit::TwiceEachTurn
            | Limit::ThriceEachTurn
            | Limit::EachTurnUpToAmount
            | Limit::Once => None,
        }
    }

    /// Whether the limit is once for the object's life rather than once each turn.
    #[inline]
    pub const fn is_once(self) -> bool {
        matches!(self, Limit::Exhaust | Limit::PowerUp | Limit::Once)
    }

    /// The most times a triggered ability with this limit triggers in a turn, where it says so:
    /// "This ability triggers only once each turn" or "only twice each turn".
    #[inline]
    pub const fn most_triggers(self) -> Option<u8> {
        match self {
            Limit::OnceEachTurn => Some(1),
            Limit::TwiceEachTurn => Some(2),
            Limit::None
            | Limit::Boast
            | Limit::Exhaust
            | Limit::PowerUp
            | Limit::FirstTimeEachTurn
            | Limit::DoOnceEachTurn
            | Limit::ThriceEachTurn
            | Limit::EachTurnUpToAmount
            | Limit::Once => None,
        }
    }

    /// The most times an activated ability with this limit is activated in a turn, where it says
    /// so and nothing else about when: "Activate only once each turn" or "Activate no more than
    /// twice each turn", or three times.
    #[inline]
    pub const fn most_activations(self) -> Option<u8> {
        match self {
            Limit::OnceEachTurn => Some(1),
            Limit::TwiceEachTurn => Some(2),
            Limit::ThriceEachTurn => Some(3),
            Limit::None
            | Limit::Boast
            | Limit::Exhaust
            | Limit::PowerUp
            | Limit::FirstTimeEachTurn
            | Limit::DoOnceEachTurn
            | Limit::EachTurnUpToAmount
            | Limit::Once => None,
        }
    }
}

/// The builders and readers of an activation limit.
impl Ability {
    /// “Activate only once each turn.” The restriction belongs to this ability of this
    /// permanent, including if the permanent changes controllers. A mana ability may have it
    /// too, as Barrels of Blasting Jelly's "{1}: Add one mana of any color." does.
    #[must_use]
    pub const fn once_each_turn(self) -> Ability {
        assert!(
            matches!(self.kind, AbilityKind::Activated | AbilityKind::Mana),
            "only an activated or mana ability is activated once each turn"
        );
        self.limited(Limit::OnceEachTurn)
    }

    /// "Activate no more than three times each turn." of an activated or a mana ability
    /// ([`Limit::ThriceEachTurn`]). The count belongs to this ability of this permanent, also once
    /// another player controls it, and a new object starts again.
    ///
    /// # Panics
    ///
    /// If this is neither an activated nor a mana ability.
    #[must_use]
    pub const fn activate_three_times_each_turn(self) -> Ability {
        assert!(
            matches!(self.kind, AbilityKind::Activated | AbilityKind::Mana),
            "only an activated or mana ability is activated three times each turn"
        );
        self.limited(Limit::ThriceEachTurn)
    }

    /// "Activate no more times each turn than [amount]" of an activated ability
    /// ([`Limit::EachTurnUpToAmount`]).
    ///
    /// # Panics
    ///
    /// If this is not an activated ability, or is a mana ability, which a payment may plan several
    /// times at once.
    #[must_use]
    pub const fn activate_no_more_times_than(self, amount: &'static Amount) -> Ability {
        assert!(
            matches!(self.kind, AbilityKind::Activated) && matches!(self.of_kind, OfKind::None),
            "only an activated ability that is no mana ability is limited by an amount"
        );
        Ability {
            of_kind: OfKind::ActivationLimit(amount),
            ..self.limited(Limit::EachTurnUpToAmount)
        }
    }

    /// The most times each turn that an ability with [`Limit::EachTurnUpToAmount`] may be activated.
    pub const fn limit_amount(&self) -> Option<&'static Amount> {
        if let OfKind::ActivationLimit(amount) = self.of_kind {
            Some(amount)
        } else {
            None
        }
    }

    /// "Activate no more than twice each turn." ([`Limit::TwiceEachTurn`]): each activation counts
    /// as it begins, whoever makes it, even if the ability is countered. The restriction belongs to
    /// this ability of this permanent, as that of [`Ability::once_each_turn`] does. Vampire Bats.
    ///
    /// # Panics
    ///
    /// If this is not an activated ability.
    #[must_use]
    pub const fn activate_twice_each_turn(self) -> Ability {
        assert!(
            matches!(self.kind, AbilityKind::Activated),
            "only an activated ability is activated twice each turn"
        );
        self.limited(Limit::TwiceEachTurn)
    }

    /// "Activate only once." ([`Limit::Once`]); with [`Ability::only_if`], "Activate only if
    /// ... and only once."
    ///
    /// # Panics
    ///
    /// If this is not an activated ability.
    #[must_use]
    pub const fn activate_only_once(self) -> Ability {
        assert!(
            matches!(self.kind, AbilityKind::Activated),
            "only an activated ability is activated once"
        );
        self.limited(Limit::Once)
    }

    /// "This ability triggers only once each turn.", said after a triggered ability's effect:
    /// once it has triggered in a turn, it doesn't trigger again that turn. No rule defines
    /// the sentence; speed's inherent ability uses it ([CR 702.179d]): "That ability is
    /// 'Whenever one or more opponents lose life during your turn, if your speed is less than
    /// 4, your speed increases by 1. This ability triggers only once each turn.'" As with an
    /// activated ability's limit, it belongs to this ability of this permanent. Blood
    /// Hustler's, Academy Wall's and Enduring Innocence's.
    ///
    /// [CR 702.179d]: https://yawgatog.com/resources/magic-rules/#R702179d
    #[must_use]
    pub const fn triggers_once_each_turn(self) -> Ability {
        assert!(matches!(self.kind, AbilityKind::Triggered));
        self.limited(Limit::OnceEachTurn)
    }

    /// "This ability triggers only once." ([`Limit::Once`]): once it has triggered for this
    /// permanent, it doesn't trigger again while the permanent remains on the battlefield, even
    /// under another player's control or if the ability is countered. A new object starts again
    /// ([CR 400.7]): "An object that moves from one zone to another becomes a new object with no
    /// memory of, or relation to, its previous existence." Acrobatic Cheerleader's.
    ///
    /// # Panics
    ///
    /// If this is not a triggered ability.
    ///
    /// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
    #[must_use]
    pub const fn triggers_only_once(self) -> Ability {
        assert!(matches!(self.kind, AbilityKind::Triggered));
        self.limited(Limit::Once)
    }

    /// "This ability triggers only twice each turn.", as the ability that Nadu, Winged Wisdom
    /// gives your creatures says: [`Ability::triggers_once_each_turn`] with two. An effect that
    /// has it trigger an additional time counts toward the two. A new object starts again
    /// ([CR 400.7]): "An object that moves from one zone to another becomes a new object with no
    /// memory of, or relation to, its previous existence."
    ///
    /// # Panics
    ///
    /// If this is not a triggered ability.
    ///
    /// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
    #[must_use]
    pub const fn triggers_twice_each_turn(self) -> Ability {
        assert!(matches!(self.kind, AbilityKind::Triggered));
        self.limited(Limit::TwiceEachTurn)
    }

    /// "[Trigger event] for the first time each turn", as Heartfire Hero's "Whenever this
    /// creature becomes the target of a spell or ability you control for the first time each
    /// turn", Seedglaive Mentor's, and Attended Healer's "Whenever you gain life for the first
    /// time each turn". No rule defines the phrase. For an event that happens to the ability's
    /// own object ([`Subject::This`]), the first such event this turn that the object has
    /// with the ability triggers it, and a new object is a new one (see CR 400.7). Becoming a
    /// target is counted for each player whose spell or ability it was, whoever controlled the
    /// object and whether or not it had the ability then, as Seedglaive Mentor's ruling says:
    /// "if that creature hasn't yet been the target of a spell or ability you control this
    /// turn." For a
    /// player's life gain or loss, it triggers only on that player's first gain or loss of
    /// the turn, even one before the ability's object was on the battlefield, as Attended
    /// Healer's ruling says. A player's first investigation or surveil of the turn is found in
    /// the same way. "Whenever you attack with creatures with total power 12 or greater for the
    /// first time each turn" asks each earlier combat of the turn in the same way
    /// ([`Ability::first_attack_with_power`]). [`Ability::records_first_time`] says which
    /// abilities may have it.
    ///
    /// # Panics
    ///
    /// If this is not a triggered ability.
    #[must_use]
    pub const fn first_time_each_turn(self) -> Ability {
        assert!(matches!(self.kind, AbilityKind::Triggered));
        self.limited(Limit::FirstTimeEachTurn)
    }

    /// "Do this only once each turn.", said after a triggered ability's optional action, as
    /// Irreverent Gremlin's "you may discard a card. If you do, draw a card. Do this only once
    /// each turn." and Ancient Cornucopia's "you may gain 1 life for each of that spell's
    /// colors" ([CR 603.2h]): "A triggered ability may have an instruction followed by "Do
    /// this only once each turn." This ability triggers only if its source's controller has
    /// not yet taken the indicated action that turn." Taking the action (answering yes, or
    /// paying) is recorded on the ability's object, which keeps it from triggering again that
    /// turn; declining records nothing. Its effect must offer a choice (`Effect::May`,
    /// `Effect::MayPay`, `Effect::MayPayAnyCounters` or `Effect::MayCast`).
    ///
    /// # Panics
    ///
    /// If this is not a triggered ability.
    ///
    /// [CR 603.2h]: https://yawgatog.com/resources/magic-rules/#R6032h
    #[must_use]
    pub const fn do_only_once_each_turn(self) -> Ability {
        assert!(matches!(self.kind, AbilityKind::Triggered));
        self.limited(Limit::DoOnceEachTurn)
    }

    /// Boast ([CR 702.142a]): "'Boast — [Cost]: [Effect]' means '[Cost]: [Effect]. Activate
    /// only if this creature attacked this turn and only once each turn.'" As Duskwielder's
    /// and Axgard Braggart's. Only a creature declared as an attacker attacked, so one put onto
    /// the battlefield attacking cannot boast that turn (see CR 508.4), and an additional
    /// combat does not allow a second boast. A player who gains control of a creature after it
    /// attacked may boast with it if nobody has that turn (see CR 602.5b).
    ///
    /// [CR 702.142a]: https://yawgatog.com/resources/magic-rules/#R702142a
    #[must_use]
    pub const fn boast(self) -> Ability {
        assert!(
            matches!(self.kind, AbilityKind::Activated),
            "only an activated ability boasts"
        );
        self.limited(Limit::Boast)
    }

    /// Exhaust ([CR 702.177a]): "'Exhaust — [Cost]: [Effect]' means '[Cost]: [Effect].
    /// Activate only once.'" As Loot, the Pathfinder's, whose first is a mana ability, and
    /// Camera Launcher's. A permanent that leaves the battlefield and returns is a new object,
    /// which may activate it again (see CR 400.7). The mana solver spends an exhaust mana
    /// ability only where no payment without it exists.
    ///
    /// [CR 702.177a]: https://yawgatog.com/resources/magic-rules/#R702177a
    #[must_use]
    pub const fn exhaust(self) -> Ability {
        assert!(
            matches!(self.kind, AbilityKind::Activated | AbilityKind::Mana),
            "only an activated or mana ability is an exhaust ability"
        );
        self.limited(Limit::Exhaust)
    }

    /// Power-up ([CR 702.193a]): "'Power-up — [Cost]: [Effect]' means '[Cost]: [Effect]. If
    /// this permanent entered this turn, this ability's cost is reduced by this permanent's
    /// mana cost. Activate this ability only once.'" As Volcanic Villain's and Aerial
    /// Doombot's.
    ///
    /// [CR 702.193a]: https://yawgatog.com/resources/magic-rules/#R702193a
    #[must_use]
    pub const fn power_up(self) -> Ability {
        assert!(
            matches!(self.kind, AbilityKind::Activated),
            "only an activated ability is a power-up ability"
        );
        self.limited(Limit::PowerUp)
    }

    /// This ability with "only once each turn" in place of a larger limit for each turn
    /// ("only twice each turn", "no more than three times each turn" or an amount): the value that a
    /// mutation test tells from it.
    #[must_use]
    pub const fn once_instead_of_several(self) -> Ability {
        assert!(matches!(
            self.limit,
            Limit::TwiceEachTurn | Limit::ThriceEachTurn | Limit::EachTurnUpToAmount
        ));
        Ability {
            limit: Limit::OnceEachTurn,
            of_kind: if self.limit_amount().is_some() {
                OfKind::None
            } else {
                self.of_kind
            },
            ..self
        }
    }

    const fn limited(self, limit: Limit) -> Ability {
        assert!(
            matches!(self.limit, Limit::None),
            "an ability has one activation limit"
        );
        Ability { limit, ..self }
    }

    /// Whether this activated ability can be activated only once each turn, or this triggered
    /// ability triggers only once each turn.
    pub const fn is_once_each_turn(&self) -> bool {
        matches!(self.limit, Limit::OnceEachTurn)
    }

    /// Whether the game records the "first time" of this triggered ability, so that it may say
    /// "for the first time each turn" ([`Ability::first_time_each_turn`]): its trigger's
    /// ([`Trigger::takes_first_time`]), or an attack with enough power
    /// ([`Ability::first_attack_with_power`]).
    pub const fn records_first_time(&self) -> bool {
        match self.trigger() {
            Some(trigger) => self.records_first_time_of(trigger),
            None => false,
        }
    }

    /// [`Ability::records_first_time`] of `trigger`, one of the events this ability triggers on.
    pub const fn records_first_time_of(&self, trigger: &Trigger) -> bool {
        trigger.takes_first_time() || self.first_attack_with_power().is_some()
    }

    /// The N of "whenever you attack with creatures with total power N or greater": the trigger
    /// [`Trigger::attack`] of "you" while [`Condition::AttackedWithTotalPower`] is so
    /// ([`Ability::triggers_while`]). Its first time in a turn is the first combat in which its
    /// controller declared that much power, whether or not the ability's object was on the
    /// battlefield then, which the game answers from the power declared in the turn's earlier
    /// combats. Desert Were-Worm.
    pub const fn first_attack_with_power(&self) -> Option<u8> {
        match (self.trigger(), self.condition) {
            (
                Some(&Trigger {
                    event: TriggerEvent::PlayerAttacks(Declared::ANY),
                    subject: Subject::A(Filter::Any),
                    whose: Players::You,
                    alternative: None,
                    delayed: false,
                    ..
                }),
                Some(&Condition::AttackedWithTotalPower(Players::You, least)),
            ) if self.condition_at_trigger_only() => Some(least),
            _ => None,
        }
    }

    /// How often it may be activated ([`Limit`]).
    #[inline]
    pub const fn limit(&self) -> Limit {
        self.limit
    }
}

impl Trigger {
    /// Whether "for the first time each turn" ([`Ability::first_time_each_turn`]) can be said
    /// of this trigger: an event that happens to the ability's own object
    /// ([`Subject::This`]), as becoming the target, attacking or having counters put on it;
    /// a player gaining or losing life; a batched discard of one or more cards, or of one or
    /// more cards a filter accepts; a player creating one or more tokens of any kind; a batch of
    /// cards put into your graveyard; a player cycling a card; or a player investigating or
    /// surveilling. Its "first time" is then
    /// something the game records: a mark on the object, the players who targeted it, or the
    /// life, discards, tokens, graveyard arrivals, cycles, investigations or surveils of its player
    /// this turn. A delayed
    /// trigger is not one.
    pub const fn takes_first_time(&self) -> bool {
        if self.delayed {
            return false;
        }
        if self.batched {
            return self.first_arrivals().is_some()
                || (matches!(self.event, TriggerEvent::Discards)
                    && matches!(self.subject, Subject::A(_)));
        }
        matches!(self.subject, Subject::This)
            || self.is_any_tokens()
            || matches!(
                self.event,
                TriggerEvent::GainsLife | TriggerEvent::LosesLife
            )
            || (matches!(self.event, TriggerEvent::Cycles)
                && matches!(
                    self.subject,
                    Subject::A(Filter::Any) | Subject::Another(Filter::Any)
                ))
            || matches!(self.event, TriggerEvent::Acts(acts)
                if acts.is_only(Act::Investigate) || acts.is_only(Act::Surveil))
    }

    /// The cards of "whenever you discard one or more [cards]" where not every card counts, as
    /// "nonland cards": the game answers its "for the first time each turn" from a count of
    /// the discarded cards the filter accepts. Of any card, it has the count of all discards.
    pub const fn first_discards(&self) -> Option<&Filter> {
        match (&self.subject, self.event) {
            (Subject::A(Filter::Any), _) => None,
            (Subject::A(cards), TriggerEvent::Discards) if self.batched => Some(cards),
            _ => None,
        }
    }

    /// Whether this is "whenever [whose] create one or more tokens", of any kind. The game
    /// answers its "for the first time each turn" from its count of the tokens that player
    /// created this turn.
    pub const fn is_any_tokens(&self) -> bool {
        matches!(self.event, TriggerEvent::CreatesTokens)
            && matches!(self.subject, Subject::A(Filter::Any))
    }

    /// The cards of "whenever one or more [cards] are put into your graveyard from
    /// anywhere", whose "for the first time each turn" the game answers from its count of
    /// such arrivals this turn ([`crate::ZoneMoves::put_into_graveyard`]).
    pub const fn first_arrivals(&self) -> Option<&Filter> {
        match (&self.subject, self.event, &self.whose) {
            (Subject::A(cards), TriggerEvent::PutIntoGraveyard { from: None }, Players::You)
                if self.batched =>
            {
                Some(cards)
            }
            _ => None,
        }
    }
}
