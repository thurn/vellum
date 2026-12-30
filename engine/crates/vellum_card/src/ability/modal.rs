//! A spell or ability with modes (CR 700.2).

use crate::{
    Ability, AbilityKind, Amount, Condition, CostPart, Effect, ManaCost, ModeIx, SpecIx, TargetSpec,
};

use super::Interface;

/// Additional mode picks unlocked when a condition holds as the spell is cast (CR 700.2).
#[derive(Clone, Copy, Debug)]
pub struct ExtraModes {
    pub condition: Condition,
    pub max: u8,
    pub optional: bool,
}

impl ExtraModes {
    /// "If [`condition`], you choose one instead.", after "Choose one at random."
    /// ([`Modal::choose_one_at_random`]): no more modes, but the ability's controller chooses the
    /// one if the condition holds as the ability is put on the stack. Typhoid Mary, Fractured.
    pub const fn choose_instead(condition: Condition) -> ExtraModes {
        ExtraModes {
            condition,
            max: 1,
            optional: false,
        }
    }
}

/// How many modes are chosen ([CR 700.2]): "A spell or ability is modal if it has two or more
/// options in a bulleted list preceded by instructions for a player to choose a number of those
/// options, such as “Choose one —.”" Exactly one is `{1, 1}` ("Choose one —"), exactly two
/// `{2, 2}` (Kozilek's Command), "one or both" `{1, 2}` (Overwhelming Surge, Winterflame) and
/// "one or more" `{1, n}` with `n` modes (Farewell, spree's Three Steps Ahead).
///
/// [CR 700.2]: https://yawgatog.com/resources/magic-rules/#R7002
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each is a separate clause a modal prints"
)]
pub struct ModeCount {
    pub min: u8,
    pub max: u8,
    /// "Choose up to X", where X is this amount, read as the modes are chosen and never more
    /// than `max` ([`ModeCount::up_to`]).
    pub up_to: Option<&'static Amount>,
    /// "Choose one that hasn't been chosen": a mode chosen for the ability before can't be
    /// chosen again while its source is the same object ([`ModeCount::ONE_UNCHOSEN`]).
    pub unchosen: bool,
    /// "Choose one that hasn't been chosen this turn", with [`ModeCount::unchosen`]: each mode
    /// can be chosen again once the turn is over ([`ModeCount::ONE_UNCHOSEN_THIS_TURN`]).
    pub this_turn: bool,
    /// "Choose up to five {P} worth of modes": the number of pawprints the chosen modes may
    /// total, or 0 where modes are counted ([CR 700.2i]): "While casting such a spell, its
    /// controller can choose any number of modes such that the total number of pawprint symbols
    /// listed for the chosen modes is not greater than the specified number." The pawprint
    /// symbol is no cost and no resource (see CR 107.18).
    ///
    /// [CR 700.2i]: https://yawgatog.com/resources/magic-rules/#R7002i
    pub budget: u8,
    /// "You may choose two": the player chooses no mode at all, or the counted number
    /// ([`ModeCount::or_none`]).
    pub or_none: bool,
    /// "Each mode must target a different player": no two chosen modes may share a target
    /// ([`Modal::distinct_targets`]).
    pub distinct_targets: bool,
    /// The chosen modes are carried out as one instruction ([`Modal::together`]).
    pub together: bool,
    /// "Choose one at random": no player chooses, and the game picks one legal mode uniformly
    /// at random as the triggered ability is put on the stack ([`ModeCount::ONE_AT_RANDOM`]).
    pub random: bool,
    /// "Choose X.": exactly as many modes as the X announced ([`ModeCount::exactly_x`]).
    pub x: bool,
}

impl ModeCount {
    /// "Choose one —".
    pub const ONE: ModeCount = ModeCount::exactly(1);

    /// "Choose one at random", of a triggered ability: Outlaws' Merriment.
    pub const ONE_AT_RANDOM: ModeCount = ModeCount {
        random: true,
        ..ModeCount::ONE
    };

    /// "Choose one that hasn't been chosen —", of a triggered or activated ability: Demonic Pact,
    /// Zuko, Conflicted and Three Bowls of Porridge. The object that has the ability remembers each mode chosen, until it
    /// changes zones and is a new object ([CR 400.7]). With every mode chosen, none can be: a
    /// triggered ability is removed from the stack ([CR 700.2b]), and an activated one can't be
    /// activated ([CR 700.2a]).
    ///
    /// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
    /// [CR 700.2a]: https://yawgatog.com/resources/magic-rules/#R7002a
    /// [CR 700.2b]: https://yawgatog.com/resources/magic-rules/#R7002b
    pub const ONE_UNCHOSEN: ModeCount = ModeCount {
        unchosen: true,
        ..ModeCount::ONE
    };

    /// "Choose one that hasn't been chosen this turn —", of a triggered ability: Monument to
    /// Endurance. [`ModeCount::ONE_UNCHOSEN`], but the object forgets its modes as the next turn
    /// begins.
    pub const ONE_UNCHOSEN_THIS_TURN: ModeCount = ModeCount {
        this_turn: true,
        ..ModeCount::ONE_UNCHOSEN
    };

    /// "Choose two —", "Choose three —": exactly `n` modes.
    pub const fn exactly(n: u8) -> ModeCount {
        ModeCount::range(n, n)
    }

    /// "Choose X. You may choose the same mode more than once.": choose exactly the announced X
    /// modes, of a [`Modal::repeating`] spell whose modes have no targets. X is announced before
    /// the modes, whose number it is, and with X at 0 the spell is cast with no mode. A spell can
    /// hold [`ModePicks::most_by_x`] picks, and no greater X is offered. Doomsday Confluence.
    pub const fn exactly_x() -> ModeCount {
        ModeCount {
            x: true,
            ..ModeCount::range(0, ModePicks::MAX_PICKS)
        }
    }

    /// From `min` to `max` modes: "Choose one or both —" is `range(1, 2)`, "Choose one or
    /// more —" `range(1, n)` for a spell of `n` modes. "Choose up to four. You may choose the
    /// same mode more than once." is `range(0, 4)` of a [`Modal::repeating`] spell, which
    /// can be cast with no mode: Moment of Reckoning.
    pub const fn range(min: u8, max: u8) -> ModeCount {
        ModeCount {
            min,
            max,
            up_to: None,
            unchosen: false,
            this_turn: false,
            budget: 0,
            or_none: false,
            distinct_targets: false,
            together: false,
            random: false,
            x: false,
        }
    }

    /// "You may choose two —": no mode, or the count ([CR 700.2b]): "If no mode is chosen, the
    /// ability is removed from the stack." Shadrix Silverquill.
    ///
    /// [CR 700.2b]: https://yawgatog.com/resources/magic-rules/#R7002b
    #[must_use]
    pub const fn or_none(self) -> ModeCount {
        ModeCount {
            or_none: true,
            ..self
        }
    }

    /// "Choose up to `budget` {P} worth of modes." (see CR 700.2i): from no mode to as many as
    /// the budget pays for, each mode weighing its [`Mode::pawprints`]. Each mode weighs at
    /// least one, so there are at most `budget` picks. The modal is also
    /// [`Modal::repeating`]: "You may choose the same mode more than once." Season of Loss.
    pub const fn pawprints(budget: u8) -> ModeCount {
        ModeCount {
            budget,
            ..ModeCount::range(0, budget)
        }
    }

    /// "Choose up to X —", where X is `amount`, of a triggered ability of `modes` modes: Bumi,
    /// King of Three Trials. With X at 0 no mode is chosen, so the ability is removed from the
    /// stack without asking ([CR 700.2b]): "If no mode is chosen, the ability is removed from
    /// the stack." A spell may say it too, of an [`Amount::Fixed`] alone, and is still cast with
    /// no mode chosen: Call Damage Control's "Choose up to two."
    ///
    /// [CR 700.2b]: https://yawgatog.com/resources/magic-rules/#R7002b
    pub const fn up_to(amount: &'static Amount, modes: u8) -> ModeCount {
        ModeCount {
            up_to: Some(amount),
            ..ModeCount::range(0, modes)
        }
    }

    /// The number of "choose up to two" ([`ModeCount::up_to`] of an [`Amount::Fixed`]), and no
    /// more than there are modes. `None` where the most modes is not a printed number.
    pub fn up_to_number(self) -> Option<u8> {
        match self.up_to {
            Some(&Amount::Fixed(n)) => Some(n.min(self.max)),
            _ => None,
        }
    }

    /// Whether the player chooses how many modes, from `min` to `max`.
    pub const fn is_range(self) -> bool {
        self.min < self.max
    }
}

/// The extra picks of [`Modal::any_if_kicked`] with `max` modes.
const fn any_number_of(max: u8) -> ExtraModes {
    ExtraModes {
        condition: Condition::Paid(crate::CastingKind::Kicker),
        max,
        optional: true,
    }
}

static KICKED_ANY_OF_TWO: ExtraModes = any_number_of(2);
static KICKED_ANY_OF_THREE: ExtraModes = any_number_of(3);
static KICKED_ANY_OF_FOUR: ExtraModes = any_number_of(4);
static KICKED_ANY_OF_FIVE: ExtraModes = any_number_of(5);

/// The extra picks of [`Modal::both_if_teamwork`].
static BOTH_IF_TEAMWORK: ExtraModes = ExtraModes {
    condition: Condition::Paid(crate::CastingKind::Teamwork),
    max: 2,
    optional: false,
};

/// The instructions for choosing from the bulleted modes of a spell or ability.
#[derive(Clone, Copy, Debug)]
pub struct Modal {
    /// Tiered requires exactly one mode and makes its mana cost an additional cost.
    pub tiered: bool,
    pub choose: ModeCount,
    pub repeat: bool,
    pub modes: &'static [Mode],
    pub extra: Option<&'static ExtraModes>,
    /// The instruction the modes share, said once before the bulleted list, which each chosen
    /// mode carries out with its own targets and before its own instructions: Vincent's Limit
    /// Break's "Until end of turn, target creature you control gains [an ability] and has the
    /// chosen base power and toughness", whose modes each set a base power and toughness. Every
    /// mode declares the same targets ([`Modal::sharing`]).
    pub shared: Option<&'static Effect>,
    /// Spree ([CR 702.172a](https://yawgatog.com/resources/magic-rules/#R702172a)): "Spree
    /// means 'Choose one or more modes. As an additional cost to cast this spell, pay the costs
    /// associated with those modes.'"
    pub spree: bool,
    /// The cost escalate adds for each mode chosen beyond the first ([`Modal::escalating`]), or
    /// [`ManaCost::NONE`].
    pub escalate: ManaCost,
}

/// One bulleted instruction, with its own instances of the word "target".
#[derive(Clone, Copy, Debug)]
pub struct Mode {
    /// Additional mana to cast the spell with this mode.
    pub cost: ManaCost,
    /// The name printed before this mode's instructions, if any.
    pub label: Option<&'static str>,
    pub effect: &'static Effect,
    pub targets: &'static [TargetSpec],
    /// The pawprint symbols printed before this mode's instructions (see CR 700.2i); 0 for a
    /// mode of a modal that counts modes.
    pub pawprints: u8,
}

impl Mode {
    pub const fn new(effect: &'static Effect, targets: &'static [TargetSpec]) -> Self {
        Self {
            effect,
            targets,
            cost: ManaCost::NONE,
            label: None,
            pawprints: 0,
        }
    }

    /// This mode with `pawprints` pawprint symbols printed before its instructions.
    #[must_use]
    pub const fn pawprints(self, pawprints: u8) -> Self {
        Self { pawprints, ..self }
    }

    #[must_use]
    pub const fn costed(self, cost: ManaCost, label: Option<&'static str>) -> Self {
        Self {
            cost,
            label,
            ..self
        }
    }

    /// The same effect and targets in the form used to inspect a spell ability.
    pub const fn ability(&self) -> Ability {
        self.sharing(self.effect)
    }

    /// The effect `shared` with this mode's targets, for the instruction every mode carries
    /// out ([`Modal::shared`]).
    pub const fn sharing(&self, shared: &'static Effect) -> Ability {
        Ability::spell().targeting(self.targets).effect(shared)
    }

    /// [`Mode::sharing`] as the definition check reads it: under the trigger of the modal
    /// triggered ability `of`, so that a mode may speak of what caused it to trigger ("That
    /// spell gains lifelink.").
    pub(crate) const fn checked_in(&self, shared: &'static Effect, of: &Ability) -> Ability {
        match of.trigger() {
            Some(trigger) => Ability::triggered(trigger)
                .targeting(self.targets)
                .effect(shared),
            None => self.sharing(shared),
        }
    }
}

/// The rule change a mode of `modal` starts, if one does.
const fn started(modal: &Modal) -> Option<&'static crate::RuleChange> {
    let mut rule = None;
    let mut i = 0;
    while i < modal.modes.len() {
        if let Some(change) = modal.modes[i].effect.starts() {
            rule = Some(change);
        }
        i += 1;
    }
    rule
}

impl Ability {
    /// A spell ability that chooses which instructions it will follow as it is cast. Each mode
    /// may start a rule change, which `Ability::try_for_each_rule` numbers.
    pub const fn modal(modal: &'static Modal) -> Ability {
        Ability {
            interface: Interface::Modal(modal),
            rule: started(modal),
            ..Ability::spell()
        }
    }

    /// Pay this additional part once for each mode beyond the first ([CR 702.120a]): "For each
    /// mode you choose beyond the first as you cast this spell, you pay an additional [cost]." A
    /// modal spell whose escalate cost is not mana: Collective Brutality's "Escalate—Discard a
    /// card." is [`CostPart::discard`] and Collective Effort's "Escalate—Tap an untapped creature
    /// you control." is [`CostPart::tap_n`] of one. The objects for every extra mode are chosen
    /// together and no object pays twice. [`Modal::escalating`] says an escalate cost of mana.
    ///
    /// [CR 702.120a]: https://yawgatog.com/resources/magic-rules/#R702120a
    pub const fn modal_escalating(modal: &'static Modal, part: &'static CostPart) -> Ability {
        Ability {
            interface: Interface::Escalating(modal, part),
            ..Ability::modal(modal)
        }
    }

    /// The part paid for each mode chosen beyond the first ([`Ability::modal_escalating`]).
    #[inline]
    pub const fn escalation_part(&self) -> Option<&'static CostPart> {
        match self.interface {
            Interface::Escalating(_, part) => Some(part),
            Interface::Targets(_)
            | Interface::Modal(_)
            | Interface::OpponentChooses(_)
            | Interface::Product { .. } => None,
        }
    }

    /// "An opponent chooses one —": this modal ability with an opponent choosing its one mode
    /// where its controller would ([CR 700.2e]): "Some spells and abilities specify that a player
    /// other than their controller chooses a mode for it. In that case, the other player does so
    /// when the spell or ability's controller normally would do so. If there is more than one
    /// other player who could make such a choice, the spell or ability's controller decides which
    /// of those players will make the choice." Library of Lat-Nam.
    ///
    /// [CR 700.2e]: https://yawgatog.com/resources/magic-rules/#R7002e
    #[must_use]
    pub const fn opponent_chooses_mode(self) -> Ability {
        let Interface::Modal(modal) = self.interface else {
            panic!("only a modal ability has a mode for an opponent to choose");
        };
        Ability {
            interface: Interface::OpponentChooses(modal),
            ..self
        }
    }

    /// Whether an opponent chooses its mode ([`Ability::opponent_chooses_mode`]).
    #[inline]
    pub const fn is_mode_chosen_by_opponent(&self) -> bool {
        matches!(self.interface, Interface::OpponentChooses(_))
    }

    /// An activated ability with cost `cost` whose controller chooses its modes as they
    /// activate it ([CR 700.2a]): "The controller of a modal spell or activated ability chooses
    /// the mode(s) as part of casting that spell or activating that ability." Ransom Note's
    /// "{2}, Sacrifice this artifact: Choose one —" and Cankerbloom's "{1}, Sacrifice this
    /// creature: Choose one —".
    ///
    /// [CR 700.2a]: https://yawgatog.com/resources/magic-rules/#R7002a
    ///
    /// A mode may start a rule change, as goad does, and `Ability::try_for_each_rule` numbers
    /// every rule change started by any mode.
    pub const fn activated_modal(cost: crate::Cost, modal: &'static Modal) -> Ability {
        Ability {
            interface: Interface::Modal(modal),
            rule: started(modal),
            ..Ability::activated(cost)
        }
    }

    /// This triggered ability with modes, which its controller chooses as it is put on the
    /// stack ([CR 700.2b]): "The controller of a modal triggered ability chooses the mode(s) as
    /// part of putting that ability on the stack. If one of the modes would be illegal (due to
    /// an inability to choose legal targets, for example), that mode can’t be chosen. If no
    /// mode is chosen, the ability is removed from the stack." Momo, Playful Pet's "When Momo
    /// leaves the battlefield, choose one —".
    ///
    /// An effect given before ([`Ability::effect`]) is what the ability does whichever mode was
    /// chosen, before that mode's instructions: Zuko, Conflicted's "choose one that hasn't been
    /// chosen and you lose 2 life —". Any mode may start a rule change.
    ///
    /// [CR 700.2b]: https://yawgatog.com/resources/magic-rules/#R7002b
    #[must_use]
    pub const fn choosing(self, modal: &'static Modal) -> Ability {
        assert!(
            matches!(self.kind(), AbilityKind::Triggered) && self.targets().is_empty(),
            "a triggered ability whose targets belong to its modes"
        );
        let rule = match started(modal) {
            Some(rule) => Some(rule),
            None => self.rule,
        };
        Ability {
            interface: Interface::Modal(modal),
            rule,
            ..self
        }
    }

    /// This modal spell ability with `modal` in place of its modes, and all else kept.
    #[must_use]
    pub const fn with_modes(self, modal: &'static Modal) -> Ability {
        assert!(self.modes().is_some(), "only a modal spell has modes");
        let rule = match started(modal) {
            Some(rule) => Some(rule),
            None => self.rule,
        };
        let interface = match self.interface {
            Interface::Escalating(_, part) => Interface::Escalating(modal, part),
            Interface::OpponentChooses(_) => Interface::OpponentChooses(modal),
            Interface::Targets(_) | Interface::Modal(_) | Interface::Product { .. } => {
                Interface::Modal(modal)
            }
        };
        Ability {
            interface,
            rule,
            ..self
        }
    }

    /// The effect data it resolves with: its effect, or the one its modes share and each of
    /// theirs for a modal spell. None for a Rust body, which nothing can read.
    pub fn data_effects(&self) -> impl Iterator<Item = &'static Effect> + use<> {
        let body = match self.body() {
            super::Behavior::Data(effect) => Some(effect),
            super::Behavior::Custom(_) => None,
        };
        let shared = self.modes().and_then(|modal| modal.shared);
        let modes = self.modes().map_or(&[][..], |modal| modal.modes);
        (body.into_iter())
            .chain(shared)
            .chain(modes.iter().map(|mode| mode.effect))
    }

    /// The instructions and choices of a modal spell, if this is its spell ability.
    #[inline]
    pub const fn modes(&self) -> Option<&'static Modal> {
        match self.interface {
            Interface::Modal(modal)
            | Interface::Escalating(modal, _)
            | Interface::OpponentChooses(modal) => Some(modal),
            Interface::Targets(_) | Interface::Product { .. } => None,
        }
    }
}

/// The chosen modes, a multiset in two bytes. Pick `i` (from 0, in printed order) of the mode
/// at printed place `m` sets bit `m + i` of the little-endian `u16`, so the bits set are as
/// many as the picks (see CR 700.2d): "If a particular mode is chosen multiple times, the spell
/// is treated as if that mode appeared that many times in sequence."
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ModePicks([u8; 2]);

impl ModePicks {
    pub const MAX_MODES: usize = 8;
    pub const MAX_PICKS: u8 = 5;

    /// The most picks that a spell of `modes` modes holds where it chooses as many as its X
    /// ([`ModeCount::exactly_x`]). The last pick of the last mode sets bit `modes + picks - 2`,
    /// and the highest bit stays clear, so that a departed spell's modes are told apart from a
    /// creature type (`vellum_kernel::last_known::Announced`).
    pub const fn most_by_x(modes: usize) -> u8 {
        assert!(modes >= 1 && modes <= Self::MAX_MODES);
        #[allow(clippy::cast_possible_truncation, reason = "at most eight modes")]
        let modes = modes as u8;
        16 - modes
    }

    pub fn len(self) -> u8 {
        u8::try_from(u16::from_le_bytes(self.0).count_ones()).expect("at most sixteen bits")
    }

    /// The two bytes, for a store that packs them.
    pub const fn bits(self) -> u16 {
        u16::from_le_bytes(self.0)
    }

    /// The picks that [`ModePicks::bits`] gave as `bits`.
    pub const fn of_bits(bits: u16) -> Self {
        Self(bits.to_le_bytes())
    }

    pub const fn is_empty(self) -> bool {
        u16::from_le_bytes(self.0) == 0
    }

    pub fn iter(self) -> impl Iterator<Item = ModeIx> {
        let mut bits = u16::from_le_bytes(self.0);
        (0u8..).map_while(move |nth| {
            if bits == 0 {
                return None;
            }
            let at = u8::try_from(bits.trailing_zeros()).expect("a bit of a u16");
            bits &= bits - 1;
            Some(ModeIx::new(at - nth))
        })
    }

    pub fn count(self, mode: ModeIx) -> u8 {
        self.iter()
            .fold(0, |count, picked| count + u8::from(picked == mode))
    }

    /// Adds one pick and keeps the picks in printed order.
    #[must_use]
    pub fn with(self, mode: ModeIx) -> Self {
        assert!(self.0[1] < 0x80 && mode.index() < Self::MAX_MODES);
        let at = self
            .iter()
            .take_while(|old| old.index() <= mode.index())
            .count();
        let bit = mode.index() + at;
        let bits = u16::from_le_bytes(self.0);
        let below = bits & ((1 << bit) - 1);
        let above = bits & !((1 << bit) - 1);
        Self((below | (1 << bit) | (above << 1)).to_le_bytes())
    }
}

/// Up to four picks hash as a nibble each, the mode's place plus one, so that a game keeps the
/// hashes `vellum_bench` pins of its corpus. Five picks, which four nibbles can't hold, set the
/// low nibble to 15, which no four picks do.
impl std::hash::Hash for ModePicks {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        let packed = if self.len() <= 4 {
            self.iter().enumerate().fold(0u16, |packed, (at, mode)| {
                packed | ((u16::from(mode.get()) + 1) << (4 * at))
            })
        } else {
            0x000F | (u16::from_le_bytes(self.0) << 4)
        };
        packed.to_le_bytes().hash(h);
    }
}

impl Modal {
    /// "Choose one —" and `modes`, with no cost for a mode: Red Elemental Blast.
    pub const fn choose_one(modes: &'static [Mode]) -> Self {
        Self::choose(ModeCount::ONE, modes)
    }

    /// "Choose one at random" and `modes`, one of which is picked as the triggered ability is
    /// put on the stack ([`ModeCount::ONE_AT_RANDOM`]): Outlaws' Merriment. With
    /// [`Modal::with_extra`] of [`ExtraModes::choose_instead`], the controller chooses it if a
    /// condition holds.
    pub const fn choose_one_at_random(modes: &'static [Mode]) -> Self {
        Self::choose(ModeCount::ONE_AT_RANDOM, modes)
    }

    /// Any other count of modes and `modes`, with no cost for a mode and none chosen twice:
    /// "Choose one or both —" is [`ModeCount::range`]`(1, 2)`, "Choose two —"
    /// [`ModeCount::exactly`]`(2)`.
    pub const fn choose(count: ModeCount, modes: &'static [Mode]) -> Self {
        Self {
            tiered: false,
            choose: count,
            repeat: false,
            modes,
            extra: None,
            shared: None,
            spree: false,
            escalate: ManaCost::NONE,
        }
    }

    /// "Each mode must target a different player": the targets of one chosen mode can't be
    /// chosen for another (see [CR 700.2d](https://yawgatog.com/resources/magic-rules/#R7002d)),
    /// and a set of modes that can't be given different targets can't be chosen.
    #[must_use]
    pub const fn distinct_targets(self) -> Self {
        Self {
            choose: ModeCount {
                distinct_targets: true,
                ..self.choose
            },
            ..self
        }
    }

    /// "You may choose the same mode more than once.": Mystic Confluence.
    #[must_use]
    pub const fn repeating(self) -> Self {
        Self {
            repeat: true,
            ..self
        }
    }

    /// "Choose one. If [a condition] as you cast this spell, you may choose both instead.":
    /// `extra` says the condition, the higher count and whether taking it is optional.
    #[must_use]
    pub const fn with_extra(self, extra: &'static ExtraModes) -> Self {
        Self {
            extra: Some(extra),
            ..self
        }
    }

    /// "Choose one. If this spell was kicked, choose any number instead.": exactly one mode
    /// unless the spell was kicked, and then any number of them, none included
    /// ([CR 107.1c]): "If a rule or ability instructs a player to choose “any number,” that
    /// player may choose any positive number or zero". Inscription of Ruin.
    ///
    /// Its count is one mode "up to" a number, with optional extra picks: no other modal has
    /// both ([`Modal::any_number_if_kicked`]).
    ///
    /// [CR 107.1c]: https://yawgatog.com/resources/magic-rules/#R1071c
    pub const fn any_if_kicked(modes: &'static [Mode]) -> Self {
        let extra: &'static ExtraModes = match modes.len() {
            2 => &KICKED_ANY_OF_TWO,
            3 => &KICKED_ANY_OF_THREE,
            4 => &KICKED_ANY_OF_FOUR,
            5 => &KICKED_ANY_OF_FIVE,
            _ => panic!("from two to five modes, each chosen at most once"),
        };
        let choose = ModeCount {
            up_to: Some(&Amount::Fixed(1)),
            ..ModeCount::ONE
        };
        Self::choose(choose, modes).with_extra(extra)
    }

    /// "Choose one. If this spell was cast using teamwork, choose both instead.": exactly one of
    /// two modes, or both once the teamwork cost is declared (see CR 702.194b). Widow's Bite.
    pub const fn both_if_teamwork(modes: &'static [Mode]) -> Self {
        assert!(modes.len() == 2, "both of two modes");
        Self::choose_one(modes).with_extra(&BOTH_IF_TEAMWORK)
    }

    /// Whether it is [`Modal::any_if_kicked`].
    pub const fn any_number_if_kicked(&self) -> bool {
        self.choose.up_to.is_some() && self.extra.is_some()
    }

    /// "Tiered": a spell with it chooses and pays for exactly one mode, even if its cost is {0}.
    pub const fn tiered(modes: &'static [Mode]) -> Self {
        Self {
            tiered: true,
            choose: ModeCount::ONE,
            repeat: false,
            modes,
            extra: None,
            shared: None,
            spree: false,
            escalate: ManaCost::NONE,
        }
    }

    /// "Spree": a spell with it ([CR 702.172a]) chooses one or more of `modes`, each at most once,
    /// and pays the cost of each mode it chose (each mode is [`Mode::costed`]): Three Steps
    /// Ahead, Return the Favor, Great Train Heist.
    ///
    /// [CR 702.172a]: https://yawgatog.com/resources/magic-rules/#R702172a
    pub const fn spree(modes: &'static [Mode]) -> Self {
        assert!(
            modes.len() <= ModePicks::MAX_MODES,
            "a spell has at most eight modes"
        );
        #[allow(clippy::cast_possible_truncation, reason = "at most eight modes")]
        let every = modes.len() as u8;
        Self {
            tiered: false,
            choose: ModeCount::range(1, every),
            repeat: false,
            modes,
            extra: None,
            shared: None,
            spree: true,
            escalate: ManaCost::NONE,
        }
    }

    /// "Escalate [cost]" ([CR 702.120a]): "Escalate is a static ability of modal spells (see rule
    /// 700.2) that functions while the spell with escalate is on the stack. “Escalate [cost]”
    /// means “For each mode you choose beyond the first as you cast this spell, you pay an
    /// additional [cost].”" It belongs to a spell that chooses "one or more" of modes with no
    /// costs of their own: Collective Resistance.
    ///
    /// [CR 702.120a]: https://yawgatog.com/resources/magic-rules/#R702120a
    #[must_use]
    pub const fn escalating(self, cost: ManaCost) -> Self {
        Self {
            escalate: cost,
            ..self
        }
    }

    /// Whether it has escalate ([`Modal::escalating`]).
    pub const fn escalates(&self) -> bool {
        !self.escalate.is_empty()
    }

    /// These modes with the instruction `shared`, which each of them carries out first
    /// ([`Modal::shared`]).
    #[must_use]
    pub const fn sharing(self, shared: &'static Effect) -> Self {
        Self {
            shared: Some(shared),
            ..self
        }
    }

    /// These modes, which all say the same thing of a target each, carried out as one instruction
    /// about the targets of every chosen mode: Call Damage Control's "Return those cards from your
    /// graveyard to your hand." before a list of what each mode targets. The cards move at the
    /// same time, so an ability that triggers when "one or more" of them move triggers once (see
    /// CR 603.2c). Each mode has one target, and its effect is [`Effect::ReturnToHand`] of it.
    #[must_use]
    pub const fn together(self) -> Self {
        Self {
            choose: ModeCount {
                together: true,
                ..self.choose
            },
            ..self
        }
    }

    /// Whether what the spell costs depends on the modes chosen: a mode's own cost, or escalate's
    /// for each mode beyond the first.
    pub const fn has_mode_costs(&self) -> bool {
        let mut i = 0;
        while i < self.modes.len() {
            if !self.modes[i].cost.is_empty() {
                return true;
            }
            i += 1;
        }
        self.tiered || self.escalates()
    }

    /// The chosen modes, repeated as picked and in printed order.
    pub fn chosen(&self, picks: ModePicks) -> impl Iterator<Item = &'static Mode> + use<> {
        let modes = self.modes;
        picks.iter().map(move |ix| &modes[ix.index()])
    }

    /// Whether the X announced decides if the targets of some mode can be chosen
    /// ([`TargetSpec::filled_by_x`]). Modes that each have a cost are offered without looking for
    /// an X.
    pub fn filled_by_x(&self) -> bool {
        !self.has_mode_costs()
            && (self.modes.iter()).any(|mode| mode.targets.iter().any(TargetSpec::filled_by_x))
    }

    /// Whether the X announced decides if the targets of one of the modes `picks` can be chosen.
    pub fn picks_filled_by_x(&self, picks: ModePicks) -> bool {
        (self.chosen(picks)).any(|mode| mode.targets.iter().any(TargetSpec::filled_by_x))
    }

    /// The pawprints of `picks`, each repeat counted again (see CR 700.2d and CR 700.2i).
    pub fn spent(&self, picks: ModePicks) -> u8 {
        self.chosen(picks).map(|mode| mode.pawprints).sum()
    }

    /// The modes of `legal` (a bit each, in printed order) that may follow `picks` within the
    /// pawprint budget. Picks are made in printed order, so a mode before the last one picked
    /// is not offered: each set of modes is reached one way. All of `legal` where modes are
    /// counted.
    pub fn within_budget(&self, picks: ModePicks, legal: u8) -> u8 {
        if self.choose.budget == 0 {
            return legal;
        }
        let left = self.choose.budget.saturating_sub(self.spent(picks));
        let first = picks.iter().last().map_or(0, ModeIx::index);
        (first..self.modes.len())
            .filter(|&i| self.modes[i].pawprints <= left)
            .fold(0, |mask, i| mask | (legal & (1 << i)))
    }

    /// The mode occurrence and its local spec for a spec in the spell's combined target list.
    pub fn target(&self, picks: ModePicks, spec: SpecIx) -> Option<(&'static Mode, SpecIx)> {
        let mut index = spec.index();
        for mode in self.chosen(picks) {
            if index < mode.targets.len() {
                return Some((
                    mode,
                    SpecIx::new(u8::try_from(index).expect("an index within the spell's specs")),
                ));
            }
            index -= mode.targets.len();
        }
        None
    }
}
