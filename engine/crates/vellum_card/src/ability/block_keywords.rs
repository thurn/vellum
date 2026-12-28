//! Keyword abilities about blocks: flanking, bushido N and rampage N, which trigger on
//! blocking pairs, frenzy N, which triggers where there is none, and provoke, which makes a
//! blocking requirement as its creature attacks.

use crate::characteristics::{Keywords, Types};
use crate::continuous::{Duration, Governed, Modification, PtSigns, RuleChange, When};
use crate::cost::CastingKind;
use crate::effect::build::{may, target};
use crate::effect::{Amount, Condition, Effect, Objects, Players};
use crate::filter::{CombatSide, Filter};
use crate::ids::Zone;
use crate::target::TargetSpec;
use crate::trigger::{Subject, Trigger, TriggerEvent};

use super::{Ability, AbilityKind, Behavior};

/// "A creature without flanking": the creature a flanking trigger is about (CR 702.25a).
const WITHOUT_FLANKING: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Not(&Filter::Keywords(Keywords::FLANKING)),
]);

/// "Whenever this creature becomes blocked by a creature without flanking" (CR 702.25a).
static FLANKING_TRIGGER: Trigger = Trigger::of(
    TriggerEvent::BecomesBlocked {
        by: Some(&WITHOUT_FLANKING),
    },
    Subject::This,
);

/// "The blocking creature gets -1/-1 until end of turn" (CR 702.25a).
static FLANKING_PENALTY: Effect = Effect::Modify {
    objects: Objects::TriggeredOn,
    modifications: &[Modification::ModifyPt(-1, -1)],
    duration: Duration::EndOfTurn,
};

/// "Whenever this creature blocks or becomes blocked" (CR 702.45a).
static BLOCKS_OR_BLOCKED: Trigger = Trigger::of(
    TriggerEvent::BlocksOrBecomesBlocked { by: None },
    Subject::This,
);

/// The largest N of [`Ability::bushido`]: no printed card's is above 3.
pub const BUSHIDO_MOST: u8 = 15;

/// Bushido's "+N/+N", by N. An effect holds its modifications by reference, and a `const fn`
/// cannot make a reference to a value it builds from an argument, so each N has its entry
/// here; the entry at 0 is never used.
static BUSHIDO_BONUS: [[Modification; 1]; BUSHIDO_MOST as usize + 1] = {
    let mut bonuses = [[Modification::ModifyPt(0, 0)]; BUSHIDO_MOST as usize + 1];
    let mut n: u8 = 1;
    while n <= BUSHIDO_MOST {
        bonuses[n as usize] = [Modification::ModifyPt(n.cast_signed(), n.cast_signed())];
        n += 1;
    }
    bonuses
};

/// Bushido's effects by N, "it gets +N/+N until end of turn" (CR 702.45a), as annihilator's
/// are held; the entry at 0 is never used.
static BUSHIDO: [Effect; BUSHIDO_MOST as usize + 1] = {
    let mut effects = [Effect::Modify {
        objects: Objects::This,
        modifications: &BUSHIDO_BONUS[0],
        duration: Duration::EndOfTurn,
    }; BUSHIDO_MOST as usize + 1];
    let mut n = 1;
    while n <= BUSHIDO_MOST as usize {
        effects[n] = Effect::Modify {
            objects: Objects::This,
            modifications: &BUSHIDO_BONUS[n],
            duration: Duration::EndOfTurn,
        };
        n += 1;
    }
    effects
};

/// "Whenever this creature becomes blocked" (CR 702.23a).
static BECOMES_BLOCKED: Trigger =
    Trigger::of(TriggerEvent::BecomesBlocked { by: None }, Subject::This);

/// The largest N of [`Ability::rampage`]: no printed card's is above 6.
pub const RAMPAGE_MOST: u8 = 6;

/// "Each creature blocking it beyond the first" (CR 702.23a).
static BLOCKERS_BEYOND_THE_FIRST: Amount = Amount::Difference(
    &Amount::Count(&Objects::All {
        zone: Zone::Battlefield,
        filter: Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::InCombatWith(CombatSide::Blocking, &Objects::This),
        ]),
    }),
    &Amount::Fixed(1),
);

/// Rampage's "+N/+N for each creature blocking it beyond the first", by N; the entry at 0 is
/// never used.
static RAMPAGE_AMOUNT: [Amount; RAMPAGE_MOST as usize + 1] = {
    let mut amounts = [Amount::Fixed(0); RAMPAGE_MOST as usize + 1];
    let mut n: u8 = 1;
    while n <= RAMPAGE_MOST {
        amounts[n as usize] = Amount::Times(n, &BLOCKERS_BEYOND_THE_FIRST);
        n += 1;
    }
    amounts
};

/// Rampage's modification by N, as bushido's are held.
static RAMPAGE_BONUS: [[Modification; 1]; RAMPAGE_MOST as usize + 1] = {
    let mut bonuses = [[Modification::ModifyPt(0, 0)]; RAMPAGE_MOST as usize + 1];
    let mut n = 1;
    while n <= RAMPAGE_MOST as usize {
        bonuses[n] = [Modification::plus_pt_by(
            &RAMPAGE_AMOUNT[n],
            &RAMPAGE_AMOUNT[n],
        )];
        n += 1;
    }
    bonuses
};

/// Rampage's effects by N, "it gets +N/+N until end of turn for each creature blocking it
/// beyond the first" (CR 702.23a); the entry at 0 is never used.
static RAMPAGE: [Effect; RAMPAGE_MOST as usize + 1] = {
    let mut effects = [Effect::Modify {
        objects: Objects::This,
        modifications: &RAMPAGE_BONUS[0],
        duration: Duration::EndOfTurn,
    }; RAMPAGE_MOST as usize + 1];
    let mut n = 1;
    while n <= RAMPAGE_MOST as usize {
        effects[n] = Effect::Modify {
            objects: Objects::This,
            modifications: &RAMPAGE_BONUS[n],
            duration: Duration::EndOfTurn,
        };
        n += 1;
    }
    effects
};

/// The largest N of [`Ability::frenzy`]: no printed card's is above 1.
pub const FRENZY_MOST: u8 = 3;

/// Frenzy's modification by N, "+N/+0" (CR 702.68a), as bushido's are held.
static FRENZY_BONUS: [[Modification; 1]; FRENZY_MOST as usize + 1] = {
    let mut bonuses = [[Modification::ModifyPt(0, 0)]; FRENZY_MOST as usize + 1];
    let mut n: u8 = 1;
    while n <= FRENZY_MOST {
        bonuses[n as usize] = [Modification::ModifyPt(n.cast_signed(), 0)];
        n += 1;
    }
    bonuses
};

/// Frenzy's effects by N, "it gets +N/+0 until end of turn" (CR 702.68a); the entry at 0 is
/// never used.
static FRENZY: [Effect; FRENZY_MOST as usize + 1] = {
    let mut effects = [Effect::Modify {
        objects: Objects::This,
        modifications: &FRENZY_BONUS[0],
        duration: Duration::EndOfTurn,
    }; FRENZY_MOST as usize + 1];
    let mut n = 1;
    while n <= FRENZY_MOST as usize {
        effects[n] = Effect::Modify {
            objects: Objects::This,
            modifications: &FRENZY_BONUS[n],
            duration: Duration::EndOfTurn,
        };
        n += 1;
    }
    effects
};

/// Provoke's target: "target creature defending player controls" (CR 702.39a), chosen as the
/// ability is put on the stack.
static PROVOKE_TARGET: [TargetSpec; 1] = [TargetSpec::creature().that_player_controls()];

/// Provoke's requirement: the target blocks this creature this combat if able.
static PROVOKE_RULE: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::BlocksIfAble {
        blockers: target(),
        attackers: Objects::This,
    },
    when: When::AsUsual,
};

/// Provoke's effect: "you may choose to have" the target block, as it resolves, and if you do,
/// "untap that creature". The requirement lasts the turn, so the combat the trigger is in.
static PROVOKE_EFFECT: Effect = may(Players::You, &PROVOKE_STEPS);

/// Provoke's untap and requirement, done when its controller chooses to.
static PROVOKE_STEPS: Effect = Effect::Sequence(&[
    Effect::Untap(target()),
    Effect::ChangeRule {
        rule: &PROVOKE_RULE,
        duration: Duration::EndOfTurn,
    },
]);

impl Ability {
    /// Flanking ([CR 702.25a]): "Flanking is a triggered ability that triggers during the
    /// declare blockers step. ... 'Flanking' means 'Whenever this creature becomes blocked by
    /// a creature without flanking, the blocking creature gets -1/-1 until end of turn.'"
    /// Each instance triggers separately ([CR 702.25b]). A face with this ability also has
    /// [`Keywords::FLANKING`], which "a creature without flanking" asks, and a grant of
    /// flanking gives both (the definition check holds both). Benalish Cavalry and Zhalfirin
    /// Knight have it; Jabari's Banner grants it.
    ///
    /// [CR 702.25a]: https://yawgatog.com/resources/magic-rules/#R70225a
    /// [CR 702.25b]: https://yawgatog.com/resources/magic-rules/#R70225b
    pub const fn flanking() -> Ability {
        Ability::triggered(&FLANKING_TRIGGER).effect(&FLANKING_PENALTY)
    }

    /// Bushido N ([CR 702.45a]): "'Bushido N' means 'Whenever this creature blocks or becomes
    /// blocked, it gets +N/+N until end of turn.'" Each instance triggers separately
    /// ([CR 702.45b]). Samurai of the Pale Curtain and Devoted Retainer have it.
    ///
    /// # Panics
    ///
    /// If `n` is 0 or above [`BUSHIDO_MOST`].
    ///
    /// [CR 702.45a]: https://yawgatog.com/resources/magic-rules/#R70245a
    /// [CR 702.45b]: https://yawgatog.com/resources/magic-rules/#R70245b
    pub const fn bushido(n: u8) -> Ability {
        assert!(n >= 1 && n <= BUSHIDO_MOST, "bushido runs from 1 to 15");
        Ability::triggered(&BLOCKS_OR_BLOCKED).effect(&BUSHIDO[n as usize])
    }

    /// Bushido X: [`Ability::bushido`] whose N is an amount, read as the ability resolves. The
    /// effect is this creature getting +X/+X until end of turn, as
    /// [`Modification::plus_pt_by`] of the same amount twice says it. Fumiko the Lowblood.
    pub const fn bushido_x(effect: &'static Effect) -> Ability {
        Ability::triggered(&BLOCKS_OR_BLOCKED).effect(effect)
    }

    /// X, when this is [`Ability::bushido_x`].
    pub fn bushido_x_amount(&self) -> Option<&'static Amount> {
        if !matches!(self.kind(), AbilityKind::Triggered)
            || !self.trigger().is_some_and(|trigger| {
                matches!(
                    trigger.event,
                    TriggerEvent::BlocksOrBecomesBlocked { by: None }
                ) && matches!(trigger.subject, Subject::This)
            })
        {
            return None;
        }
        match self.body() {
            Behavior::Data(Effect::Modify {
                objects: Objects::This,
                modifications:
                    [
                        Modification::ModifyPtBy {
                            power,
                            toughness,
                            signs: PtSigns::Plus,
                        },
                    ],
                duration: Duration::EndOfTurn,
            }) if power == toughness => Some(*power),
            Behavior::Data(_) | Behavior::Custom(_) => None,
        }
    }

    /// Rampage N ([CR 702.23a]): "'Rampage N' means 'Whenever this creature becomes blocked,
    /// it gets +N/+N until end of turn for each creature blocking it beyond the first.'" The
    /// bonus is counted once, as the trigger resolves ([CR 702.23b]), and each instance
    /// triggers separately ([CR 702.23c]). Craw Giant and Wolverine Pack have it.
    ///
    /// # Panics
    ///
    /// If `n` is 0 or above [`RAMPAGE_MOST`].
    ///
    /// [CR 702.23a]: https://yawgatog.com/resources/magic-rules/#R70223a
    /// [CR 702.23b]: https://yawgatog.com/resources/magic-rules/#R70223b
    /// [CR 702.23c]: https://yawgatog.com/resources/magic-rules/#R70223c
    pub const fn rampage(n: u8) -> Ability {
        assert!(n >= 1 && n <= RAMPAGE_MOST, "rampage runs from 1 to 6");
        Ability::triggered(&BECOMES_BLOCKED).effect(&RAMPAGE[n as usize])
    }

    /// Frenzy N ([CR 702.68a]): "'Frenzy N' means 'Whenever this creature attacks and isn't
    /// blocked, it gets +N/+0 until end of turn.'" Each instance triggers separately
    /// ([CR 702.68b]). Frenzy Sliver grants it.
    ///
    /// # Panics
    ///
    /// If `n` is 0 or above [`FRENZY_MOST`].
    ///
    /// [CR 702.68a]: https://yawgatog.com/resources/magic-rules/#R70268a
    /// [CR 702.68b]: https://yawgatog.com/resources/magic-rules/#R70268b
    pub const fn frenzy(n: u8) -> Ability {
        assert!(n >= 1 && n <= FRENZY_MOST, "frenzy runs from 1 to 3");
        Ability::triggered(&Trigger::ATTACKS_AND_ISNT_BLOCKED).effect(&FRENZY[n as usize])
    }

    /// Provoke ([CR 702.39a]): "'Provoke' means 'Whenever this creature attacks, you may
    /// choose to have target creature defending player controls block this creature this
    /// combat if able. If you do, untap that creature.'" The target is chosen as the ability
    /// is put on the stack, and whether to have it block as the ability resolves. Each
    /// instance triggers separately ([CR 702.39b]). Goblin Grappler, Brontotherium and
    /// Deftblade Elite have it.
    ///
    /// [CR 702.39a]: https://yawgatog.com/resources/magic-rules/#R70239a
    /// [CR 702.39b]: https://yawgatog.com/resources/magic-rules/#R70239b
    pub const PROVOKE: Ability = Ability::triggered(&Trigger::ATTACKS)
        .targeting(&PROVOKE_TARGET)
        .effect(&PROVOKE_EFFECT);

    /// N, when this is [`Ability::rampage`]: its trigger and its effect are rampage's.
    pub fn rampage_n(&self) -> Option<u8> {
        if !matches!(self.kind(), AbilityKind::Triggered)
            || !self
                .trigger()
                .is_some_and(|trigger| std::ptr::eq(trigger, &raw const BECOMES_BLOCKED))
        {
            return None;
        }
        let Behavior::Data(effect) = self.body() else {
            return None;
        };
        (1..=RAMPAGE_MOST).find(|&n| std::ptr::eq(effect, &raw const RAMPAGE[n as usize]))
    }

    /// N, when this is [`Ability::frenzy`]: its trigger and its effect are frenzy's.
    pub fn frenzy_n(&self) -> Option<u8> {
        if !matches!(self.kind(), AbilityKind::Triggered)
            || !self.trigger().is_some_and(|trigger| {
                trigger.is_this(TriggerEvent::AttacksAndIsntBlocked)
                    && trigger.whose == Players::EachPlayer
            })
        {
            return None;
        }
        let Behavior::Data(effect) = self.body() else {
            return None;
        };
        (1..=FRENZY_MOST).find(|&n| std::ptr::eq(effect, &raw const FRENZY[n as usize]))
    }

    /// Whether this is [`Ability::PROVOKE`]: its trigger, target and effect are provoke's.
    pub fn is_provoke(&self) -> bool {
        matches!(self.kind(), AbilityKind::Triggered)
            && self
                .trigger()
                .is_some_and(|trigger| trigger.is_this(TriggerEvent::Attacks))
            && std::ptr::eq(self.targets(), PROVOKE_TARGET.as_slice())
            && matches!(self.body(), Behavior::Data(effect)
                if std::ptr::eq(effect, &raw const PROVOKE_EFFECT))
    }

    /// Whether this is [`Ability::evoke`]: it sacrifices its permanent, which entered with its evoke
    /// cost paid.
    pub const fn is_evoke(&self) -> bool {
        if !matches!(self.kind(), AbilityKind::Triggered) {
            return false;
        }
        matches!(
            (self.trigger(), self.condition(), self.body()),
            (
                Some(Trigger {
                    event: TriggerEvent::Enters,
                    subject: Subject::This,
                    ..
                }),
                Some(Condition::Paid(CastingKind::Evoke)),
                Behavior::Data(Effect::Sacrifice(Objects::This)),
            )
        )
    }

    /// Whether this is [`Ability::flanking`]: its trigger and its effect are flanking's.
    pub const fn is_flanking(&self) -> bool {
        if !matches!(self.kind(), AbilityKind::Triggered) {
            return false;
        }
        match (self.trigger(), self.body()) {
            (
                Some(Trigger {
                    event:
                        TriggerEvent::BecomesBlocked {
                            by:
                                Some(Filter::All(
                                    [
                                        Filter::Types(types),
                                        Filter::Not(Filter::Keywords(keywords)),
                                    ],
                                )),
                        },
                    subject: Subject::This,
                    ..
                }),
                Behavior::Data(Effect::Modify {
                    objects: Objects::TriggeredOn,
                    modifications: [Modification::ModifyPt(-1, -1)],
                    duration: Duration::EndOfTurn,
                }),
            ) => types.0 == Types::CREATURE.0 && keywords.0 == Keywords::FLANKING.0,
            _ => false,
        }
    }

    /// N, when this is [`Ability::bushido`]: "Whenever this creature blocks or becomes
    /// blocked, it gets +N/+N until end of turn."
    pub const fn bushido_n(&self) -> Option<u8> {
        if !matches!(self.kind(), AbilityKind::Triggered) {
            return None;
        }
        match (self.trigger(), self.body()) {
            (
                Some(Trigger {
                    event: TriggerEvent::BlocksOrBecomesBlocked { by: None },
                    subject: Subject::This,
                    ..
                }),
                Behavior::Data(Effect::Modify {
                    objects: Objects::This,
                    modifications: [Modification::ModifyPt(power, toughness)],
                    duration: Duration::EndOfTurn,
                }),
            ) if *power == *toughness && *power >= 1 && *power <= BUSHIDO_MOST.cast_signed() => {
                Some(power.cast_unsigned())
            }
            _ => None,
        }
    }
}
