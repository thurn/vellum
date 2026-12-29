//! Keyword abilities that trigger or ask a choice on a declaration of attackers: exalted,
//! battle cry, myriad, decayed and enlist.

use crate::characteristics::Types;
use crate::continuous::{Duration, Modification};
use crate::cost::CostAction;
use crate::effect::build::{delay_with, exile, sacrifice};
use crate::effect::{Amount, Effect, KeywordEffect, Objects, Players};
use crate::filter::Filter;
use crate::ids::{TurnStep, Zone};
use crate::phrases::creature_you_control;
use crate::trigger::{Declared, Subject, Trigger, TriggerEvent};

use super::{Ability, AbilityKind, Behavior, ENLIST};

/// Exalted's trigger: "Whenever a creature you control attacks alone" (CR 702.83a).
static EXALTED_TRIGGER: Trigger =
    Trigger::attacks_alone(Subject::A(creature_you_control()), Players::You);

/// Exalted's effect: "that creature gets +1/+1 until end of turn" (CR 702.83a).
static EXALTED_BONUS: Effect = Effect::Modify {
    objects: Objects::TriggeredOn,
    modifications: &[Modification::ModifyPt(1, 1)],
    duration: Duration::EndOfTurn,
};

/// The creatures battle cry pumps, before "other" leaves out its source.
const ATTACKING_CREATURES: Objects = Objects::All {
    zone: Zone::Battlefield,
    filter: Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
};

/// Battle cry's effect: "each other attacking creature gets +1/+0 until end of turn"
/// (CR 702.91a).
static BATTLE_CRY_BONUS: Effect = Effect::Modify {
    objects: Objects::Other(&ATTACKING_CREATURES),
    modifications: &[Modification::ModifyPt(1, 0)],
    duration: Duration::EndOfTurn,
};

/// Myriad's effect (CR 702.116a).
static MYRIAD_COPIES: Effect = Effect::Keyword(&KeywordEffect::Myriad);

/// The delayed triggered ability that myriad creates (see CR 702.116a): "exile the tokens at end
/// of combat." No face lists it, because a creature may have myriad from a copy effect or another
/// card. A game names it with its own number (`vellum_kernel::state::TriggeredAbility::myriad_exile`),
/// and it carries the tokens that one resolution of myriad made ([`Objects::Carried`]), whoever
/// controls them by then.
pub static MYRIAD_EXILE: Ability =
    Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
        .effect(&exile(Objects::Carried));

/// The delayed triggered ability that a granted mobilize ability creates (see CR 702.181a):
/// "Sacrifice them at the beginning of the next end step." Named with
/// `vellum_kernel::state::TriggeredAbility::mobilize_sacrifice` so an Equipment or Aura granting
/// mobilize does not require the equipped creature's face to list the delayed trigger.
pub static MOBILIZE_SACRIFICE: Ability = Ability::mobilize_sacrifice();

/// The largest ability index [`Ability::decayed`] accepts for its delayed end-of-combat
/// sacrifice.
pub const DECAYED_MOST: u8 = 7;

/// Decayed's attack trigger effects, indexed by the face's ability index of its delayed
/// sacrifice: "sacrifice it at end of combat" (CR 702.147a).
static DECAYED_DELAYS: [Effect; DECAYED_MOST as usize + 1] = {
    let mut effects = [delay_with(0, Objects::This); DECAYED_MOST as usize + 1];
    let mut i = 1;
    while i <= DECAYED_MOST {
        effects[i as usize] = delay_with(i, Objects::This);
        i += 1;
    }
    effects
};

/// Decayed's delayed sacrifice trigger: "at end of combat" (CR 702.147a).
static DECAYED_SACRIFICE_TRIGGER: Trigger =
    Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next();

/// Decayed's delayed sacrifice effect: "sacrifice it" (CR 702.147a).
static DECAYED_SACRIFICE_EFFECT: Effect = sacrifice(Objects::Carried);

/// The tapped creature's power read by enlist's reflexive trigger (CR 702.154a).
static ENLIST_POWER: Amount = Amount::Power(Objects::Paid(CostAction::Tap));

/// Zero toughness bonus for enlist's "+X/+0 until end of turn" (CR 702.154a).
static ZERO: Amount = Amount::Fixed(0);

/// Enlist's reflexive trigger effect: "this creature gets +X/+0 until end of turn, where X is
/// the tapped creature's power" (CR 702.154a).
static ENLIST_PUMP: Effect = Effect::Modify {
    objects: Objects::This,
    modifications: &[Modification::plus_pt_by(&ENLIST_POWER, &ZERO)],
    duration: Duration::EndOfTurn,
};

impl Ability {
    /// Exalted ([CR 702.83a]): "'Exalted' means 'Whenever a creature you control attacks
    /// alone, that creature gets +1/+1 until end of turn.'" A creature "attacks alone" if
    /// it's the only creature declared as an attacker in a given combat phase
    /// ([CR 702.83b]), so an additional combat phase can trigger it again. Each instance
    /// triggers separately, which a face with two gets by listing it twice. Noble Hierarch,
    /// Ignoble Hierarch, Rafiq of the Many and Sublime Archangel have it.
    ///
    /// [CR 702.83a]: https://yawgatog.com/resources/magic-rules/#R70283a
    /// [CR 702.83b]: https://yawgatog.com/resources/magic-rules/#R70283b
    pub const fn exalted() -> Ability {
        Ability::triggered(&EXALTED_TRIGGER).effect(&EXALTED_BONUS)
    }

    /// Battle cry ([CR 702.91a]): "'Battle cry' means 'Whenever this creature attacks, each
    /// other attacking creature gets +1/+0 until end of turn.'" Multiple instances trigger
    /// separately ([CR 702.91b]). Hero of Bladehold, Sanguine Evangelist, Signal Pest and
    /// Goblin Wardriver have it.
    ///
    /// [CR 702.91a]: https://yawgatog.com/resources/magic-rules/#R70291a
    /// [CR 702.91b]: https://yawgatog.com/resources/magic-rules/#R70291b
    pub const fn battle_cry() -> Ability {
        Ability::triggered(&Trigger::ATTACKS).effect(&BATTLE_CRY_BONUS)
    }

    /// Whenever this creature attacks, offer a tapped attacking copy for each opponent other than
    /// the defending player.
    ///
    /// This is myriad ([CR 702.116a]): "“Myriad” means “Whenever this creature attacks, for each
    /// opponent other than defending player, you may create a token that’s a copy of this creature
    /// that’s tapped and attacking that player or a planeswalker they control. If one or more tokens
    /// are created this way, exile the tokens at end of combat.”" Each instance triggers separately
    /// ([CR 702.116b]). In a face's [`crate::Face::grants`] it is what a copy exception gives
    /// ([`crate::CopyChange::Has`]), which copies of the permanent copy too, or what
    /// [`Modification::grant`] gives for a while, which they do not. Muddle, the Ever-Changing.
    ///
    /// [CR 702.116a]: https://yawgatog.com/resources/magic-rules/#R702116a
    /// [CR 702.116b]: https://yawgatog.com/resources/magic-rules/#R702116b
    pub const fn myriad() -> Ability {
        Ability::triggered(&Trigger::ATTACKS).effect(&MYRIAD_COPIES)
    }

    /// The triggered half of decayed ([CR 702.147a]): "'Decayed' means 'This creature can't
    /// block' and 'When this creature attacks, sacrifice it at end of combat.'" Its two
    /// abilities sit at indices 0 and 1 on faces whose only abilities are decayed's (such as
    /// the 2/2 Zombie token of Jadar, Ghoulcaller of Nephalia). Faces
    /// with abilities before decayed use [`Ability::decayed`] with the index of
    /// [`Ability::decayed_sacrifice`].
    ///
    /// [CR 702.147a]: https://yawgatog.com/resources/magic-rules/#R702147a
    pub const DECAYED: [Ability; 2] = [Ability::decayed(1), Ability::decayed_sacrifice()];

    /// Decayed's attack trigger, scheduling the delayed sacrifice at `delayed` on the face
    /// ([`Ability::decayed_sacrifice`], [CR 702.147a]).
    ///
    /// [CR 702.147a]: https://yawgatog.com/resources/magic-rules/#R702147a
    pub const fn decayed(delayed: u8) -> Ability {
        assert!(
            delayed <= DECAYED_MOST,
            "decayed delayed ability index out of range"
        );
        Ability::triggered(&Trigger::ATTACKS).effect(&DECAYED_DELAYS[delayed as usize])
    }

    /// Decayed's delayed end-of-combat sacrifice ([CR 702.147a]), paired with
    /// [`Ability::decayed`].
    ///
    /// [CR 702.147a]: https://yawgatog.com/resources/magic-rules/#R702147a
    pub const fn decayed_sacrifice() -> Ability {
        Ability::triggered(&DECAYED_SACRIFICE_TRIGGER).effect(&DECAYED_SACRIFICE_EFFECT)
    }

    /// Enlist ([CR 702.154a]): "Enlist means 'As this creature attacks, you may tap up to one
    /// untapped creature you control that you didn't choose to attack with and that either has
    /// haste or has been under your control continuously since this turn began. When you do,
    /// this creature gets +X/+0 until end of turn, where X is the tapped creature's power.'"
    /// Coalition Skyknight, Argivian Cavalier and Guardian of New Benalia have it.
    ///
    /// [CR 702.154a]: https://yawgatog.com/resources/magic-rules/#R702154a
    pub const fn enlist() -> Ability {
        Ability {
            flags: ENLIST,
            ..Ability::triggered(&Trigger::REFLEXIVE).effect(&ENLIST_PUMP)
        }
    }

    /// Whether this is [`Ability::exalted`]: its trigger is exalted's and its effect
    /// exalted's.
    pub fn is_exalted(&self) -> bool {
        matches!(self.kind(), AbilityKind::Triggered)
            && self
                .trigger()
                .is_some_and(|trigger| std::ptr::eq(trigger, &raw const EXALTED_TRIGGER))
            && matches!(self.body(), Behavior::Data(effect)
                if std::ptr::eq(effect, &raw const EXALTED_BONUS))
    }

    /// [`Ability::is_exalted`] for the definition check, which compares what the ability says
    /// rather than where its effect is stored: "whenever a creature you control attacks alone".
    pub(crate) const fn says_exalted(&self) -> bool {
        matches!(
            self.trigger(),
            Some(Trigger {
                event: TriggerEvent::AttacksWith(Declared::ALONE),
                ..
            })
        ) && matches!(self.body(), Behavior::Data(Effect::Modify { .. }))
    }

    /// Whether this is [`Ability::battle_cry`]: "whenever this creature attacks" with battle
    /// cry's effect.
    pub fn is_battle_cry(&self) -> bool {
        matches!(self.kind(), AbilityKind::Triggered)
            && self
                .trigger()
                .is_some_and(|trigger| trigger.is_this(TriggerEvent::Attacks))
            && matches!(self.body(), Behavior::Data(effect)
                if std::ptr::eq(effect, &raw const BATTLE_CRY_BONUS))
    }

    /// Whether this is [`Ability::myriad`]: "whenever this creature attacks" with myriad's effect.
    pub fn is_myriad(&self) -> bool {
        matches!(self.kind(), AbilityKind::Triggered)
            && self
                .trigger()
                .is_some_and(|trigger| trigger.is_this(TriggerEvent::Attacks))
            && matches!(
                self.body(),
                Behavior::Data(Effect::Keyword(KeywordEffect::Myriad))
            )
    }

    /// Whether this is decayed's attack trigger ([`Ability::decayed`]).
    pub fn is_decayed_trigger(&self) -> bool {
        matches!(self.kind(), AbilityKind::Triggered)
            && self
                .trigger()
                .is_some_and(|trigger| trigger.is_this(TriggerEvent::Attacks))
            && matches!(self.body(), Behavior::Data(effect)
                if DECAYED_DELAYS.iter().any(|d| std::ptr::eq(effect, &raw const *d)))
    }

    /// [`Ability::is_decayed_trigger`] for the definition check, which compares what the
    /// ability says rather than where its effect is stored.
    pub(crate) const fn says_decayed(&self) -> bool {
        matches!(
            self.trigger(),
            Some(Trigger {
                event: TriggerEvent::Attacks,
                subject: Subject::This,
                ..
            })
        ) && matches!(
            self.body(),
            Behavior::Data(Effect::Delay {
                object: Some(Objects::This),
                carrying: None,
                ..
            })
        )
    }

    /// Whether this is decayed's delayed end-of-combat sacrifice
    /// ([`Ability::decayed_sacrifice`]).
    pub fn is_decayed_sacrifice(&self) -> bool {
        matches!(self.kind(), AbilityKind::Triggered)
            && self
                .trigger()
                .is_some_and(|trigger| std::ptr::eq(trigger, &raw const DECAYED_SACRIFICE_TRIGGER))
            && matches!(self.body(), Behavior::Data(effect)
                if std::ptr::eq(effect, &raw const DECAYED_SACRIFICE_EFFECT))
    }

    /// Whether this is either ability of [`Ability::DECAYED`].
    pub fn is_decayed(&self) -> bool {
        self.is_decayed_trigger() || self.is_decayed_sacrifice()
    }

    /// Whether this is [`Ability::enlist`].
    pub const fn is_enlist(&self) -> bool {
        self.flags & ENLIST != 0
    }
}
