//! A spell or ability with modes (CR 700.2).

use crate::{
    Ability, AbilityKind, Amount, Condition, Effect, ManaCost, ModeIx, SpecIx, TargetSpec,
};

use super::Interface;

/// Additional mode picks unlocked when a condition holds as the spell is cast (CR 700.2).
#[derive(Clone, Copy, Debug)]
pub struct ExtraModes {
    pub condition: Condition,
    pub max: u8,
    pub optional: bool,
}

/// How many modes are chosen ([CR 700.2]): "A spell or ability is modal if it has two or more
/// options in a bulleted list preceded by instructions for a player to choose a number of those
/// options, such as “Choose one —.”" Exactly one is `{1, 1}` ("Choose one —"), exactly two
/// `{2, 2}` (Kozilek's Command), "one or both" `{1, 2}` (Overwhelming Surge, Winterflame) and
/// "one or more" `{1, n}` with `n` modes (Farewell, spree's Three Steps Ahead).
///
/// [CR 700.2]: https://yawgatog.com/resources/magic-rules/#R7002
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModeCount {
    pub min: u8,
    pub max: u8,
    /// "Choose up to X", where X is this amount, read as the modes are chosen and never more
    /// than `max` ([`ModeCount::up_to`]).
    pub up_to: Option<&'static Amount>,
    /// "Choose one that hasn't been chosen": a mode chosen for the ability before can't be
    /// chosen again while its source is the same object ([`ModeCount::ONE_UNCHOSEN`]).
    pub unchosen: bool,
}

impl ModeCount {
    /// "Choose one —".
    pub const ONE: ModeCount = ModeCount::exactly(1);

    /// "Choose one that hasn't been chosen —", of a triggered ability: Demonic Pact and Zuko,
    /// Conflicted. The object that has the ability remembers each mode chosen, until it
    /// changes zones and is a new object ([CR 400.7]). With every mode chosen, none can be, and
    /// the ability is removed from the stack ([CR 700.2b]).
    ///
    /// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
    /// [CR 700.2b]: https://yawgatog.com/resources/magic-rules/#R7002b
    pub const ONE_UNCHOSEN: ModeCount = ModeCount {
        unchosen: true,
        ..ModeCount::ONE
    };

    /// "Choose two —", "Choose three —": exactly `n` modes.
    pub const fn exactly(n: u8) -> ModeCount {
        ModeCount::range(n, n)
    }

    /// From `min` to `max` modes: "Choose one or both —" is `range(1, 2)`, "Choose one or
    /// more —" `range(1, n)` for a spell of `n` modes.
    pub const fn range(min: u8, max: u8) -> ModeCount {
        ModeCount {
            min,
            max,
            up_to: None,
            unchosen: false,
        }
    }

    /// "Choose up to X —", where X is `amount`, of a triggered ability of `modes` modes: Bumi,
    /// King of Three Trials. With X at 0 no mode is chosen, so the ability is removed from the
    /// stack without asking ([CR 700.2b]): "If no mode is chosen, the ability is removed from
    /// the stack."
    ///
    /// [CR 700.2b]: https://yawgatog.com/resources/magic-rules/#R7002b
    pub const fn up_to(amount: &'static Amount, modes: u8) -> ModeCount {
        ModeCount {
            up_to: Some(amount),
            ..ModeCount::range(0, modes)
        }
    }

    /// Whether the player chooses how many modes, from `min` to `max`.
    pub const fn is_range(self) -> bool {
        self.min < self.max
    }
}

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
}

impl Mode {
    pub const fn new(effect: &'static Effect, targets: &'static [TargetSpec]) -> Self {
        Self {
            effect,
            targets,
            cost: ManaCost::NONE,
            label: None,
        }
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
    /// A spell ability that chooses which instructions it will follow as it is cast.
    pub const fn modal(modal: &'static Modal) -> Ability {
        Ability {
            interface: Interface::Modal(modal),
            ..Ability::spell()
        }
    }

    /// An activated ability with cost `cost` whose controller chooses its modes as they
    /// activate it ([CR 700.2a]): "The controller of a modal spell or activated ability chooses
    /// the mode(s) as part of casting that spell or activating that ability." Ransom Note's
    /// "{2}, Sacrifice this artifact: Choose one —" and Cankerbloom's "{1}, Sacrifice this
    /// creature: Choose one —".
    ///
    /// [CR 700.2a]: https://yawgatog.com/resources/magic-rules/#R7002a
    ///
    /// A mode may start a rule change, as goad does: the ability's own rule
    /// ([`Ability::rule`]) is that mode's, so the game numbers it. At most one mode may start
    /// one (`vellum_kernel`'s payable check).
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
    /// chosen and you lose 2 life —". As for [`Ability::activated_modal`], at most one mode may
    /// start a rule change.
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
        Ability {
            interface: Interface::Modal(modal),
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
            Interface::Modal(modal) => Some(modal),
            Interface::Targets(_) | Interface::Product { .. } => None,
        }
    }
}

/// The chosen modes, packed into four nibbles. Each nibble holds a mode's printed index
/// plus one, or zero for an unused pick. Picks are stored in printed order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ModePicks([u8; 2]);

impl ModePicks {
    pub const MAX_MODES: usize = 8;
    pub const MAX_PICKS: u8 = 4;

    pub fn len(self) -> u8 {
        let used = u16::BITS - u16::from_le_bytes(self.0).leading_zeros();
        u8::try_from(used.div_ceil(4)).expect("the number of used nibbles in a u16")
    }

    pub const fn is_empty(self) -> bool {
        u16::from_le_bytes(self.0) == 0
    }

    pub fn iter(self) -> impl Iterator<Item = ModeIx> {
        let packed = u16::from_le_bytes(self.0);
        (0..self.len()).map(move |at| {
            let digit = ((packed >> (4 * at)) & 0xf) as u8;
            ModeIx::new(digit - 1)
        })
    }

    pub fn count(self, mode: ModeIx) -> u8 {
        self.iter()
            .fold(0, |count, picked| count + u8::from(picked == mode))
    }

    /// Adds one pick and keeps the picks in printed order.
    #[must_use]
    pub fn with(self, mode: ModeIx) -> Self {
        assert!(self.len() < Self::MAX_PICKS && mode.index() < Self::MAX_MODES);
        let at = self
            .iter()
            .take_while(|old| old.index() <= mode.index())
            .count();
        let shift = at * 4;
        let lower = (1 << shift) - 1;
        let digit = u16::from(mode.get()) + 1;
        let packed = u16::from_le_bytes(self.0);
        Self(((packed & lower) | (digit << shift) | ((packed & !lower) << 4)).to_le_bytes())
    }
}

impl Modal {
    /// "Choose one —" and `modes`, with no cost for a mode: Red Elemental Blast.
    pub const fn choose_one(modes: &'static [Mode]) -> Self {
        Self::choose(ModeCount::ONE, modes)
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
        }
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

    pub const fn has_mode_costs(&self) -> bool {
        let mut i = 0;
        while i < self.modes.len() {
            if !self.modes[i].cost.is_empty() {
                return true;
            }
            i += 1;
        }
        self.tiered
    }

    /// The chosen modes, repeated as picked and in printed order.
    pub fn chosen(&self, picks: ModePicks) -> impl Iterator<Item = &'static Mode> + use<> {
        let modes = self.modes;
        picks.iter().map(move |ix| &modes[ix.index()])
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
