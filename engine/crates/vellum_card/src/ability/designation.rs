//! Class level bars, Case keywords and ability words.

use super::{Ability, AbilityKind};
use crate::continuous::{Governed, RuleChange};
use crate::cost::Cost;
use crate::effect::{Condition, Players};
use crate::ids::{TurnStep, ZoneSet};
use crate::trigger::{Subject, Trigger, TriggerEvent};

/// A level bar, a Class ability below a bar, or a Case keyword.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Designation {
    #[default]
    None,
    LevelUp(u8),
    AtLevel(u8),
    ToSolve,
    Solved,
    /// The imprint ability word ([CR 207.2c]): ability words "have no special rules meaning".
    ///
    /// [CR 207.2c]: https://yawgatog.com/resources/magic-rules/#R2072c
    Imprint,
    /// The revolt ability word (see CR 207.2c). Its abilities ask
    /// [`Condition::PermanentLeftBattlefield`], which says what revolt means.
    Revolt,
    /// The landfall ability word (see CR 207.2c). The trigger defines when the ability triggers.
    Landfall,
    /// The enrage ability word (see CR 207.2c), on "whenever this creature is dealt damage"
    /// ([`Trigger::IS_DEALT_DAMAGE`]): Ripjaw Raptor, Ranging Raptors.
    Enrage,
    /// The coven ability word (see CR 207.2c), rendered "Coven — [text]". Its abilities ask
    /// whether their controller controls three or more creatures with different powers
    /// ([`crate::Amount::Distinct`] of [`crate::Quality::Power`]), as Augur of Autumn and
    /// Dawnhart Wardens do.
    Coven,
    /// The corrupted ability word (see CR 207.2c), rendered "Corrupted — [text]". Its
    /// abilities ask whether an opponent has three or more poison counters.
    Corrupted,
    /// The undergrowth ability word (see CR 207.2c), rendered "Undergrowth — [text]". Its
    /// abilities count creature cards in their controller's graveyard, as Rhizome Lurcher and
    /// Kraul Foragers do.
    Undergrowth,
    /// The inspired ability word (see CR 207.2c), rendered "Inspired — [text]", on "whenever
    /// this creature becomes untapped" ([`Trigger::BECOMES_UNTAPPED`]), as on Pain Seer and
    /// Servant of Tymaret.
    Inspired,
    /// The magecraft ability word (see CR 207.2c), rendered "Magecraft — [text]", on "whenever
    /// you cast or copy an instant or sorcery spell" ([`Trigger::casts_or_copies`]): Witherbloom
    /// Apprentice, Archmage Emeritus.
    Magecraft,
    /// The max speed ability word ([`Ability::max_speed`]), rendered "Max speed — [text]":
    /// the object has the ability only while its controller's speed is 4 (see CR 702.178a), as on
    /// Walking Sarcophagus and Gastal Thrillseeker.
    MaxSpeed,
    /// The valiant ability word (see CR 207.2c), rendered "Valiant — [text]", on "whenever
    /// this creature becomes the target of a spell or ability you control for the first time
    /// each turn" ([`Ability::first_time_each_turn`]): Heartfire Hero, Seedglaive Mentor.
    Valiant,
    /// A Siege's intrinsic triggered ability ([`Ability::siege`]), whose printed line is only
    /// reminder text, so it renders nothing.
    Siege,
    /// The battalion ability word (see CR 207.2c), rendered "Battalion — [text]", on
    /// "whenever this creature and at least two other creatures attack"
    /// ([`crate::phrases::battalion`]): Boros Elite, Firemane Avenger.
    Battalion,
    /// The heroic ability word (see CR 207.2c), rendered "Heroic — [text]", on "whenever you
    /// cast a spell that targets this creature" ([`crate::phrases::targets_this`]): Akroan
    /// Skyguard, Favored Hoplite.
    Heroic,
    /// The lieutenant ability word (see CR 207.2c), rendered "Lieutenant — [text]". Its
    /// abilities ask whether their controller controls their commander
    /// ([`crate::phrases::YOU_CONTROL_YOUR_COMMANDER`]), as Loyal Subordinate's does.
    Lieutenant,
    /// The eminence ability word (see CR 207.2c), rendered "Eminence — [text]", on an ability that
    /// works in the command zone too ([`Ability::eminence`]), as The Ur-Sphinx's does.
    Eminence,
    /// The domain ability word (see CR 207.2c), rendered "Domain — [text]". Its abilities count
    /// the basic land types among lands their controller controls ([`crate::Amount::Distinct`]
    /// of [`crate::Quality::BasicLandType`]), as Tribal Flames and Territorial Kavu do.
    Domain,
    /// The strive ability word (see CR 207.2c), rendered "Strive — [text]", on a spell's own
    /// cost increase for each target beyond the first ([`crate::SpellCost::PerExtraTarget`]):
    /// Aerial Formation, Consign to Dust.
    Strive,
    /// An Infinity card's ∞ ability ([`Ability::infinity`]), rendered "∞ — [text]": the permanent
    /// has it only while it is harnessed (see CR 702.186b), as on The Soul Stone.
    Infinity,
    /// An ability after an anchor word ([`Ability::anchored`]), by the word's place in
    /// [`crate::Face::anchors`], rendered "• Sultai — [text]": the permanent has it only if that
    /// word was chosen as it entered (see CR 614.12c).
    Anchor(u8),
}

const YOUR_END_STEP: Trigger = Trigger::step(TurnStep::End, Players::You);

struct ClassLevel<const LEVEL: u8>;

impl<const LEVEL: u8> ClassLevel<LEVEL> {
    const TRIGGER: Trigger = Trigger::of(TriggerEvent::ClassLevel(LEVEL), Subject::This);
}

impl Ability {
    /// A Class level bar's activated ability (see CR 717.2a).
    ///
    /// # Panics
    ///
    /// If the destination level is less than two.
    pub const fn level(level: u8, cost: Cost) -> Self {
        assert!(level >= 2);
        Self {
            designation: Designation::LevelUp(level),
            ..Self::activated(cost).as_a_sorcery()
        }
    }

    /// Whether this is an ability indicated by a Class level bar ([`Ability::level`]), which a
    /// player activates "to gain a Class level" (see CR 717.2c). A leveler's level up is not one.
    pub const fn gains_class_level(&self) -> bool {
        matches!(self.designation, Designation::LevelUp(_))
    }

    /// An ability printed below a Class level bar, gained at that level and retained at
    /// higher levels (see CR 717.2a).
    ///
    /// # Panics
    ///
    /// If `level` is less than two or this is a spell ability or another designation ability.
    #[must_use]
    pub const fn at_class_level(self, level: u8) -> Self {
        assert!(level >= 2);
        assert!(!matches!(self.kind, AbilityKind::Spell));
        assert!(matches!(self.designation, Designation::None));
        Self {
            designation: Designation::AtLevel(level),
            ..self
        }
    }

    /// "When this Class becomes level N". The ability is gained at that level.
    ///
    /// # Panics
    ///
    /// If the destination level is less than two.
    pub const fn becomes_class_level<const LEVEL: u8>() -> Self {
        Self::triggered(&ClassLevel::<LEVEL>::TRIGGER).at_class_level(LEVEL)
    }

    /// "To solve — [condition]" (see CR 720.3a). The Case solves at your end step if
    /// it is still unsolved and the condition holds both at trigger and at resolution.
    pub const fn to_solve(condition: &'static Condition) -> Self {
        Self {
            designation: Designation::ToSolve,
            ..Self::triggered(&YOUR_END_STEP).only_if(condition)
        }
    }

    /// "Solved — [ability]" (see CR 720.3c and CR 702.169).
    ///
    /// # Panics
    ///
    /// If this is a spell ability or another designation ability.
    #[must_use]
    pub const fn solved(self) -> Self {
        assert!(!matches!(self.kind, AbilityKind::Spell));
        assert!(matches!(self.designation, Designation::None));
        Self {
            designation: Designation::Solved,
            ..self
        }
    }

    /// "∞ — [ability]" ([CR 702.186b]): "“∞ — [Ability]” means “As long as this permanent is
    /// harnessed, it has [ability].”" [`crate::KeywordEffect::Harness`] harnesses it.
    ///
    /// # Panics
    ///
    /// If this is a spell ability or another designation ability.
    ///
    /// [CR 702.186b]: https://yawgatog.com/resources/magic-rules/#R702186b
    #[must_use]
    pub const fn infinity(self) -> Self {
        assert!(!matches!(self.kind, AbilityKind::Spell));
        assert!(matches!(self.designation, Designation::None));
        Self {
            designation: Designation::Infinity,
            ..self
        }
    }

    /// "[Anchor word] — [ability]" ([CR 614.12c]): "“[Anchor word] — [ability]” means “As long
    /// as [anchor word] was chosen as this permanent entered the battlefield, this permanent has
    /// [ability].”" `word` is the word's place in [`crate::Face::anchors`]. An ability whose word
    /// was not chosen does not exist, so it neither triggers nor applies. Hollowmurk Siege.
    ///
    /// # Panics
    ///
    /// If this is a spell ability or another designation ability.
    ///
    /// [CR 614.12c]: https://yawgatog.com/resources/magic-rules/#R61412c
    #[must_use]
    pub const fn anchored(self, word: u8) -> Self {
        assert!(!matches!(self.kind, AbilityKind::Spell));
        assert!(matches!(self.designation, Designation::None));
        Self {
            designation: Designation::Anchor(word),
            ..self
        }
    }

    /// Marks this as an imprint ability (see CR 207.2c).
    ///
    /// # Panics
    ///
    /// If it already has a designation.
    #[must_use]
    pub const fn imprint(self) -> Self {
        assert!(matches!(self.designation, Designation::None));
        Self {
            designation: Designation::Imprint,
            ..self
        }
    }

    /// Marks this as a revolt ability (see CR 207.2c).
    ///
    /// # Panics
    ///
    /// If it already has a designation.
    #[must_use]
    pub const fn revolt(self) -> Self {
        assert!(matches!(self.designation, Designation::None));
        Self {
            designation: Designation::Revolt,
            ..self
        }
    }

    /// Marks a triggered ability with the landfall ability word (see CR 207.2c).
    ///
    /// # Panics
    ///
    /// If this is not a triggered ability or already has a designation.
    #[must_use]
    pub const fn landfall(self) -> Self {
        assert!(matches!(self.kind, AbilityKind::Triggered));
        assert!(matches!(self.designation, Designation::None));
        Self {
            designation: Designation::Landfall,
            ..self
        }
    }

    /// Marks a triggered ability with the inspired ability word (see CR 207.2c), as on Pain
    /// Seer and Servant of Tymaret.
    ///
    /// # Panics
    ///
    /// If this is not a triggered ability or already has a designation.
    #[must_use]
    pub const fn inspired(self) -> Self {
        assert!(matches!(self.kind, AbilityKind::Triggered));
        assert!(matches!(self.designation, Designation::None));
        Self {
            designation: Designation::Inspired,
            ..self
        }
    }

    /// Marks a triggered ability with the enrage ability word (see CR 207.2c).
    ///
    /// # Panics
    ///
    /// If this is not a triggered ability or already has a designation.
    #[must_use]
    pub const fn enrage(self) -> Self {
        assert!(matches!(self.kind, AbilityKind::Triggered));
        assert!(matches!(self.designation, Designation::None));
        Self {
            designation: Designation::Enrage,
            ..self
        }
    }

    /// Marks a triggered ability with the heroic ability word (see CR 207.2c).
    ///
    /// # Panics
    ///
    /// If this is not a triggered ability or already has a designation.
    #[must_use]
    pub const fn heroic(self) -> Self {
        assert!(matches!(self.kind, AbilityKind::Triggered));
        assert!(matches!(self.designation, Designation::None));
        Self {
            designation: Designation::Heroic,
            ..self
        }
    }

    /// Marks this as a lieutenant ability (see CR 207.2c), as on Loyal Subordinate.
    ///
    /// # Panics
    ///
    /// If it already has a designation.
    #[must_use]
    pub const fn lieutenant(self) -> Self {
        assert!(matches!(self.designation, Designation::None));
        Self {
            designation: Designation::Lieutenant,
            ..self
        }
    }

    /// Eminence, on a static ability that changes what spells cost: "As long as [this] is in the
    /// command zone or on the battlefield, other [spells] you cast cost {1} less to cast"
    /// ([CR 113.6b]): "An ability that states which zones it functions in functions only from
    /// those zones." In the command zone, "you" is the card's owner. "Other" goes without saying in
    /// the filter: a card that is being cast is on the stack, so its ability works in neither zone.
    /// The Ur-Sphinx.
    ///
    /// Or on a triggered ability: "Whenever another nontoken Wizard you control enters, if [this] is
    /// in the command zone or on the battlefield, ...", an intervening "if" that this adds
    /// ([`Condition::EMINENT`]) to an ability that has no condition yet. It is asked again as the ability resolves, of the same object, so
    /// an ability whose source has gone from one of these zones to the other does nothing (see
    /// CR 400.7). Inalla, Archmage Ritualist.
    ///
    /// [CR 113.6b]: https://yawgatog.com/resources/magic-rules/#R1136b
    ///
    /// # Panics
    ///
    /// If it is neither a static ability that changes what spells cost nor a triggered ability, or
    /// already has a designation.
    #[must_use]
    pub const fn eminence(self) -> Self {
        assert!(matches!(self.designation, Designation::None));
        if matches!(self.kind, AbilityKind::Triggered) {
            let asks = match self.condition() {
                None => self.only_if(&Condition::EMINENT),
                Some(_) => self,
            };
            return Self {
                designation: Designation::Eminence,
                zones: ZoneSet::COMMAND_OR_BATTLEFIELD,
                ..asks
            };
        }
        assert!(
            matches!(self.kind, AbilityKind::Static)
                && matches!(
                    self.rule,
                    Some(RuleChange {
                        what: Governed::SpellCosts { .. },
                        ..
                    })
                ),
            "only a change to what spells cost works in the command zone so far"
        );
        Self {
            designation: Designation::Eminence,
            zones: ZoneSet::COMMAND_OR_BATTLEFIELD,
            ..self
        }
    }

    /// Marks a triggered ability with the magecraft ability word (see CR 207.2c), as on
    /// Witherbloom Apprentice and Archmage Emeritus.
    ///
    /// # Panics
    ///
    /// If this is not a triggered ability or already has a designation.
    #[must_use]
    pub const fn magecraft(self) -> Self {
        assert!(matches!(self.kind, AbilityKind::Triggered));
        assert!(matches!(self.designation, Designation::None));
        Self {
            designation: Designation::Magecraft,
            ..self
        }
    }

    /// Marks a triggered ability with the valiant ability word (see CR 207.2c).
    ///
    /// # Panics
    ///
    /// If this is not a triggered ability or already has a designation.
    #[must_use]
    pub const fn valiant(self) -> Self {
        assert!(matches!(self.kind, AbilityKind::Triggered));
        assert!(matches!(self.designation, Designation::None));
        Self {
            designation: Designation::Valiant,
            ..self
        }
    }

    /// Marks this as a coven ability (see CR 207.2c), as on Augur of Autumn and Dawnhart Wardens.
    ///
    /// # Panics
    ///
    /// If it already has a designation.
    #[must_use]
    pub const fn coven(self) -> Self {
        assert!(matches!(self.designation, Designation::None));
        Self {
            designation: Designation::Coven,
            ..self
        }
    }

    /// Marks this as a corrupted ability (see CR 207.2c).
    ///
    /// # Panics
    ///
    /// If it already has a designation.
    #[must_use]
    pub const fn corrupted(self) -> Self {
        assert!(matches!(self.designation, Designation::None));
        Self {
            designation: Designation::Corrupted,
            ..self
        }
    }

    /// Marks this as a domain ability (see CR 207.2c).
    ///
    /// # Panics
    ///
    /// If it already has a designation.
    #[must_use]
    pub const fn domain(self) -> Self {
        assert!(matches!(self.designation, Designation::None));
        Self {
            designation: Designation::Domain,
            ..self
        }
    }

    /// Marks this as an undergrowth ability (see CR 207.2c), as on Kraul Harpooner and
    /// Rhizome Lurcher.
    ///
    /// # Panics
    ///
    /// If it already has a designation.
    #[must_use]
    pub const fn undergrowth(self) -> Self {
        assert!(matches!(self.designation, Designation::None));
        Self {
            designation: Designation::Undergrowth,
            ..self
        }
    }

    /// Marks a triggered ability with the battalion ability word (see CR 207.2c).
    ///
    /// # Panics
    ///
    /// If this is not a triggered ability or already has a designation.
    #[must_use]
    pub const fn battalion(self) -> Self {
        assert!(matches!(self.kind, AbilityKind::Triggered));
        assert!(matches!(self.designation, Designation::None));
        Self {
            designation: Designation::Battalion,
            ..self
        }
    }

    /// Marks a spell's own static cost increase with the strive ability word (see CR 207.2c).
    ///
    /// # Panics
    ///
    /// If this is not a static ability or already has a designation.
    #[must_use]
    pub const fn strive(self) -> Self {
        assert!(matches!(self.kind, AbilityKind::Static));
        assert!(matches!(self.designation, Designation::None));
        Self {
            designation: Designation::Strive,
            ..self
        }
    }

    /// The designation or ability word attached to this ability, if any.
    #[inline]
    pub const fn designation(&self) -> Designation {
        self.designation
    }
}
