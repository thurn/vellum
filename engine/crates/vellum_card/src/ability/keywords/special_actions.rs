//! Abilities that are special actions, which don't use the stack
//! ([CR 116.2](https://yawgatog.com/resources/magic-rules/#R1162)): "There are twelve special
//! actions". Plot, foretell and suspend each exile their card from its owner's hand, plotted,
//! face down or with time counters. One card instead lets its owner discard it. Paying to ignore the effect of a permanent is one that any
//! player takes of a permanent.
//!
//! Each is an activated ability with [`OfKind::SpecialAction`]. The keywords work in the hand, so
//! the scan that offers cycling offers them. Once its cost is paid its effect happens at once and
//! its player keeps priority.
//!
//! Suspend is three abilities, written as consecutive abilities from separate builders, as
//! vanishing is. The first says the keyword line with its reminder text, and the renderer says
//! nothing of the two triggered abilities that follow it. Each N has its own entry in a static
//! table, because a `const fn` cannot make a static from its argument; the renderer recognizes
//! suspend by the address of its table entry, and reads N from the entry's index. "Suspend X" has
//! one effect of its own, whose X is the {X} paid.

use crate::Ability;
use crate::CounterEffect;
use crate::characteristics::{Keywords, Types};
use crate::continuous::{Duration, Modification};
use crate::cost::Cost;
use crate::counter::CounterKind;
use crate::effect::build::{
    add_counters, exile, if_then, may_play_free, modify, permit_cast, sequence,
};
use crate::effect::{
    Amount, CastTerms, Comparison, Condition, Effect, FaceDownEffect, KeywordEffect, Objects,
    Players,
};
use crate::filter::Filter;
use crate::ids::{Zone, ZoneSet};
use crate::mana::{ManaCost, mana};
use crate::trigger::{Subject, Trigger, TriggerEvent};

use super::super::{Behavior, OfKind, Timing};
use super::YOUR_UPKEEP;

/// What plotting does: the card is exiled, and while it stays there its owner may cast it on a
/// later turn as a plotted card ([`CastTerms::PLOTTED`]).
static PLOT_EFFECT: Effect = sequence(&[
    exile(Objects::This),
    permit_cast(
        Players::You,
        Objects::Those,
        Duration::Indefinite,
        CastTerms::PLOTTED,
    ),
]);

/// What foretelling does: the card is exiled face down, and while it stays there its owner may
/// cast it on a later turn for its foretell cost ([`CastTerms::FORETOLD`]).
static FORETELL_EFFECT: Effect = sequence(&[
    Effect::Keyword(&KeywordEffect::FaceDown(FaceDownEffect::ExileFaceDown(
        Objects::This,
    ))),
    permit_cast(
        Players::You,
        Objects::Those,
        Duration::Indefinite,
        CastTerms::FORETOLD,
    ),
]);

/// [`FORETELL_EFFECT`] of the foretell that Dream Devourer gives a card, whose foretell cost is its
/// mana cost reduced by {2} ([`CastTerms::FORETOLD_FOR_LESS`]).
static FORETELL_FOR_LESS_EFFECT: Effect = sequence(&[
    Effect::Keyword(&KeywordEffect::FaceDown(FaceDownEffect::ExileFaceDown(
        Objects::This,
    ))),
    permit_cast(
        Players::You,
        Objects::Those,
        Duration::Indefinite,
        CastTerms::FORETOLD_FOR_LESS,
    ),
]);

/// What discarding a card as a special action does.
static DISCARD_THIS_EFFECT: Effect = Effect::DiscardCards(Objects::This);

/// What paying to ignore the effect of a permanent does.
static IGNORE_THIS_EFFECT: Effect = Effect::Keyword(&KeywordEffect::IgnoreThis);

/// What paying to ignore the effect of an Aura on your creature does: a static of its own, so
/// that the ability is told from [`IGNORE_THIS_EFFECT`]'s.
static IGNORE_AS_ENCHANTED_EFFECT: Effect = Effect::Keyword(&KeywordEffect::IgnoreThis);

/// The same of a player whom the permanent's effect applies to, for a sacrifice.
static IGNORE_AS_AFFECTED_EFFECT: Effect = Effect::Keyword(&KeywordEffect::IgnoreThis);

/// What foretelling costs ([CR 116.2h]): "A player who has a card with foretell in their hand
/// may pay {2} and exile that card face down."
///
/// [CR 116.2h]: https://yawgatog.com/resources/magic-rules/#R1162h
const FORETELL_COST: ManaCost = mana("{2}");

/// The most time counters suspend puts on a card: Greater Gargadon's ten.
pub const SUSPEND_MOST: u8 = 10;

const SUSPENDS: usize = SUSPEND_MOST as usize + 1;

/// What suspending does, as two instructions, by N: the card is exiled, then it gets N time
/// counters ([CR 702.62a]): "you may pay [cost] and exile it with N time counters on it."
///
/// [CR 702.62a]: https://yawgatog.com/resources/magic-rules/#R70262a
static SUSPEND_STEPS: [[Effect; 2]; SUSPENDS] = {
    let mut steps = [[Effect::NOTHING, Effect::NOTHING]; SUSPENDS];
    let mut n: u8 = 0;
    while n <= SUSPEND_MOST {
        steps[n as usize] = [
            exile(Objects::This),
            add_counters(Objects::Those, CounterKind::Time, n),
        ];
        n += 1;
    }
    steps
};

/// [`SUSPEND_STEPS`] as one effect each, by N.
pub(crate) static SUSPEND_EFFECTS: [Effect; SUSPENDS] = {
    let mut effects = [Effect::NOTHING; SUSPENDS];
    let mut n = 0;
    while n < SUSPENDS {
        effects[n] = sequence(&SUSPEND_STEPS[n]);
        n += 1;
    }
    effects
};

/// What "suspend X" does, as [`SUSPEND_EFFECTS`] do: the card is exiled, then it gets a time counter
/// for each {1} that its player chose to pay for {X} ([CR 107.3d]): "If a cost associated with a
/// special action, such as a suspend cost or a morph cost, has an {X} or an X in it, the value of X
/// is chosen by the player taking the special action immediately before they pay that cost."
///
/// [CR 107.3d]: https://yawgatog.com/resources/magic-rules/#R1073d
static SUSPEND_X_EFFECT: Effect = sequence(&[
    exile(Objects::This),
    Effect::AddCounters {
        objects: Objects::Those,
        kind: CounterKind::Time,
        count: Amount::X,
    },
]);

/// Suspend's "if this card is suspended": it has a time counter on it, and the ability works
/// only in exile ([CR 702.62b]): "A card is “suspended” if it's in the exile zone, has suspend,
/// and has a time counter on it."
///
/// [CR 702.62b]: https://yawgatog.com/resources/magic-rules/#R70262b
static HAS_TIME_COUNTER: Condition = Condition::Compare(
    Amount::Counters(Objects::This, CounterKind::Time),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

/// Suspend's upkeep effect: "remove a time counter from it".
pub(crate) static SUSPEND_UPKEEP_EFFECT: Effect = Effect::Counters(CounterEffect::RemoveCounters {
    objects: Objects::This,
    kind: Some(CounterKind::Time),
    count: Amount::Fixed(1),
    up_to: false,
});

/// Suspend's "When the last time counter is removed from this card".
const LAST_TIME_COUNTER: Trigger = Trigger::of(
    TriggerEvent::LastCounterRemoved(CounterKind::Time),
    Subject::This,
);

/// Suspend's last effect: "you may play it without paying its mana cost if able. ... If you cast
/// a creature spell this way, it gains haste until you lose control of the spell or the
/// permanent it becomes." Playing it casts a spell or plays a land, so a card with a land face,
/// which only a granted suspend can put here, may be played as that land.
pub(crate) static SUSPEND_CAST_EFFECT: Effect = sequence(&[
    may_play_free(Players::You, Objects::This),
    if_then(
        Condition::All(&[
            Condition::Did,
            Condition::Is(Objects::Those, Filter::Types(Types::CREATURE)),
        ]),
        &modify(
            Objects::Those,
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::WhileControlled,
        ),
    ),
]);

/// Suspend's upkeep trigger ([CR 702.62a]): "At the beginning of your upkeep, if this card is
/// suspended, remove a time counter from it". It follows [`Ability::suspend`] in the face's
/// list, and [`SUSPEND_CAST`] follows it. Living End and Rift Bolt have both triggers.
///
/// [CR 702.62a]: https://yawgatog.com/resources/magic-rules/#R70262a
pub const SUSPEND_UPKEEP: Ability = Ability::triggered(&YOUR_UPKEEP)
    .in_zones(ZoneSet::of(Zone::Exile))
    .only_if(&HAS_TIME_COUNTER)
    .effect(&SUSPEND_UPKEEP_EFFECT);

/// Suspend's last trigger ([CR 702.62a]): "When the last time counter is removed from this card,
/// if it's exiled, you may play it without paying its mana cost if able. If you don't, it
/// remains exiled. If you cast a creature spell this way, it gains haste until you lose control
/// of the spell or the permanent it becomes." It works only in exile, and whatever removes the
/// last counter, an upkeep or another effect, makes it trigger. It follows [`SUSPEND_UPKEEP`],
/// as on Living End and Rift Bolt.
///
/// [CR 702.62a]: https://yawgatog.com/resources/magic-rules/#R70262a
pub const SUSPEND_CAST: Ability = Ability::triggered(&LAST_TIME_COUNTER)
    .in_zones(ZoneSet::of(Zone::Exile))
    .effect(&SUSPEND_CAST_EFFECT);

impl Ability {
    /// "Plot [cost]" ([CR 702.170a]): "Any time you have priority during your main phase while
    /// the stack is empty, you may exile this card from your hand and pay [cost]. It becomes a
    /// plotted card." Slickshot Show-Off, Highway Robbery and Stingerback Terror.
    ///
    /// [CR 702.170a]: https://yawgatog.com/resources/magic-rules/#R702170a
    pub const fn plot(cost: ManaCost) -> Ability {
        Self::special_action(Zone::Hand, Cost::mana(cost), &PLOT_EFFECT).as_a_sorcery()
    }

    /// Foretell's special action ([CR 702.143a]): "Foretell is a keyword that functions while
    /// the card with foretell is in a player's hand. Any time a player has priority during their
    /// turn, that player may pay {2} and exile a card with foretell from their hand face down."
    /// The face also lists [`crate::CastingOption::Foretell`], the cost the foretold card is
    /// cast for. Saw It Coming, Doomskar and Behold the Multiverse.
    ///
    /// [CR 702.143a]: https://yawgatog.com/resources/magic-rules/#R702143a
    pub const fn foretell() -> Ability {
        Self::special_action(Zone::Hand, Cost::mana(FORETELL_COST), &FORETELL_EFFECT)
            .during_your_turn()
    }

    /// The foretell an effect gives a card whose "foretell cost is equal to its mana cost reduced
    /// by {2}": [`Ability::foretell`], but the permission it starts carries that cost, since the
    /// face lists none. The mana cost is that of the face cast. Dream Devourer lists it among its
    /// grants.
    pub const fn foretell_for_less() -> Ability {
        Self::special_action(
            Zone::Hand,
            Cost::mana(FORETELL_COST),
            &FORETELL_FOR_LESS_EFFECT,
        )
        .during_your_turn()
    }

    /// Suspend N's special action ([CR 702.62a]): "If you could begin to cast this card by
    /// putting it onto the stack from your hand, you may pay [cost] and exile it with N time
    /// counters on it. This action doesn’t use the stack". The face lists [`SUSPEND_UPKEEP`] and
    /// [`SUSPEND_CAST`] right after it. Rift Bolt, Ancestral Vision, Lotus Bloom, Living End.
    /// N runs from 1 to [`SUSPEND_MOST`]; another N fails to build.
    ///
    /// [CR 702.62a]: https://yawgatog.com/resources/magic-rules/#R70262a
    pub const fn suspend(time: u8, cost: ManaCost) -> Ability {
        assert!(
            time >= 1 && time <= SUSPEND_MOST,
            "suspend runs from 1 to 10"
        );
        Self::suspends(cost, &SUSPEND_EFFECTS[time as usize])
    }

    /// "Suspend X—[cost]. X can't be 0.": as [`Ability::suspend`], with as many time counters as
    /// the {X} that the player pays ([CR 107.3d]): "the value of X is chosen by the player taking
    /// the special action immediately before they pay that cost." The face lists [`SUSPEND_UPKEEP`]
    /// and [`SUSPEND_CAST`] right after it. Aeon Chronicler.
    ///
    /// [CR 107.3d]: https://yawgatog.com/resources/magic-rules/#R1073d
    pub const fn suspend_x(cost: ManaCost) -> Ability {
        assert!(cost.x > 0, "the cost of suspend X has an X");
        Self::suspends(cost, &SUSPEND_X_EFFECT).x_not_zero()
    }

    const fn suspends(cost: ManaCost, effect: &'static Effect) -> Ability {
        Ability {
            timing: Timing::AsCastable,
            ..Self::special_action(Zone::Hand, Cost::mana(cost), effect)
        }
    }

    /// "You may discard this card any time you could cast an instant." ([CR 116.2e]): "Doing so
    /// is a special action. A player can take such an action any time they have priority." It
    /// is no activated ability, so what stops the activation of abilities doesn't stop it.
    /// Circling Vultures.
    ///
    /// [CR 116.2e]: https://yawgatog.com/resources/magic-rules/#R1162e
    pub const fn discard_as_special_action() -> Ability {
        Self::special_action(Zone::Hand, Cost::NONE, &DISCARD_THIS_EFFECT)
    }

    /// Whether this ability is [`Ability::discard_as_special_action`].
    pub fn is_discard_as_special_action(&self) -> bool {
        self.is_special_action()
            && matches!(self.body(), Behavior::Data(effect) if std::ptr::eq(effect, &raw const DISCARD_THIS_EFFECT))
    }

    /// "Any player may pay [cost] for that player to ignore this effect until end of turn."
    /// ([CR 116.2d]): "Doing so is a special action. A player can take such an action any time they
    /// have priority." It follows the static ability whose effect it is about, and works on the
    /// battlefield, for every player whoever controls the permanent. No effect that stops the
    /// activation of abilities stops it. Leonin Arbiter.
    ///
    /// [CR 116.2d]: https://yawgatog.com/resources/magic-rules/#R1162d
    pub const fn pay_to_ignore(cost: ManaCost) -> Ability {
        Self::special_action(Zone::Battlefield, Cost::mana(cost), &IGNORE_THIS_EFFECT)
    }

    /// "Its controller may [cost] for that player to ignore this effect until end of turn."
    /// ([CR 116.2d]), of an Aura: only the controller of the enchanted creature may take it. A
    /// player who has ignores the bans of the Aura on attacking, blocking and activating. Lost
    /// in Thought.
    ///
    /// [CR 116.2d]: https://yawgatog.com/resources/magic-rules/#R1162d
    pub const fn pay_to_ignore_as_enchanted(cost: Cost) -> Ability {
        Self::special_action(Zone::Battlefield, cost, &IGNORE_AS_ENCHANTED_EFFECT)
    }

    /// Whether this ability is [`Ability::pay_to_ignore_as_enchanted`].
    pub fn is_pay_to_ignore_as_enchanted(&self) -> bool {
        self.is_special_action()
            && matches!(self.body(), Behavior::Data(effect) if std::ptr::eq(effect, &raw const IGNORE_AS_ENCHANTED_EFFECT))
    }

    /// "That player may sacrifice a permanent of their choice for that player to ignore this effect
    /// until end of turn." ([CR 116.2d]): only a player whom the static ability before it applies to
    /// now may take it. `cost` is the sacrifice, of permanents of the player who takes it, which may
    /// be of the permanent itself. Damping Engine.
    ///
    /// [CR 116.2d]: https://yawgatog.com/resources/magic-rules/#R1162d
    pub const fn sacrifice_to_ignore(cost: Cost) -> Ability {
        Self::special_action(Zone::Battlefield, cost, &IGNORE_AS_AFFECTED_EFFECT)
    }

    /// Whether this ability is [`Ability::sacrifice_to_ignore`].
    pub fn is_sacrifice_to_ignore(&self) -> bool {
        self.is_special_action()
            && matches!(self.body(), Behavior::Data(effect) if std::ptr::eq(effect, &raw const IGNORE_AS_AFFECTED_EFFECT))
    }

    const fn special_action(zone: Zone, cost: Cost, effect: &'static Effect) -> Ability {
        Ability {
            of_kind: OfKind::SpecialAction,
            ..Ability::activated(cost)
                .in_zones(ZoneSet::of(zone))
                .effect(effect)
        }
    }

    /// Whether this ability is a special action: plot, foretell, suspend or discarding from the
    /// hand, or one that ignores the effect of a permanent ([`OfKind::SpecialAction`]).
    pub const fn is_special_action(&self) -> bool {
        matches!(self.of_kind, OfKind::SpecialAction)
    }

    /// Whether this ability is a special action that any player may take of a permanent
    /// ([`Ability::pay_to_ignore`]), which the scans for activated abilities pass over.
    pub const fn is_special_action_of_a_permanent(&self) -> bool {
        self.is_special_action() && self.zones().contains(Zone::Battlefield)
    }

    /// Whether this ability is foretell's special action: [`Ability::foretell`], which the face's
    /// [`crate::CastingOption::Foretell`] line says, or [`Ability::foretell_for_less`].
    pub fn is_foretell(&self) -> bool {
        self.is_special_action()
            && matches!(self.body(), Behavior::Data(effect) if std::ptr::eq(effect, &raw const FORETELL_EFFECT))
            || self.is_foretell_for_less()
    }

    /// Whether this ability is [`Ability::foretell_for_less`].
    pub fn is_foretell_for_less(&self) -> bool {
        self.is_special_action()
            && matches!(self.body(), Behavior::Data(effect) if std::ptr::eq(effect, &raw const FORETELL_FOR_LESS_EFFECT))
    }

    /// The N of suspend's special action ([`Ability::suspend`]), if this ability is one whose N is
    /// a number ([`Ability::is_suspend_x`] is the other).
    pub fn suspend_time(&self) -> Option<u8> {
        if !self.is_special_action() {
            return None;
        }
        let Behavior::Data(effect) = self.body() else {
            return None;
        };
        SUSPEND_EFFECTS
            .iter()
            .position(|entry| std::ptr::eq(entry, effect))
            .and_then(|n| u8::try_from(n).ok())
    }

    /// Whether this ability is the special action of [`Ability::suspend_x`].
    pub fn is_suspend_x(&self) -> bool {
        self.is_special_action()
            && matches!(self.body(), Behavior::Data(effect) if std::ptr::eq(effect, &raw const SUSPEND_X_EFFECT))
    }

    /// The suspend cost, if this ability is the special action of suspend.
    pub fn suspend_cost(&self) -> Option<ManaCost> {
        (self.suspend_time().is_some() || self.is_suspend_x()).then(|| self.cost().mana)
    }

    /// Whether this ability is one of the two triggered abilities that follow suspend's special
    /// action ([`SUSPEND_UPKEEP`], [`SUSPEND_CAST`]), which its keyword line says.
    pub fn is_suspend_trigger(&self) -> bool {
        matches!(self.body(), Behavior::Data(effect)
            if std::ptr::eq(effect, &raw const SUSPEND_UPKEEP_EFFECT)
                || std::ptr::eq(effect, &raw const SUSPEND_CAST_EFFECT))
    }

    /// Whether this ability is plot's special action ([`Ability::plot`]).
    pub fn is_plot(&self) -> bool {
        self.is_special_action()
            && matches!(self.body(), Behavior::Data(effect) if std::ptr::eq(effect, &raw const PLOT_EFFECT))
    }
}

impl crate::Face {
    /// The suspend cost of this face, if it has suspend. One of {0}, as Lotus Bloom's, is a cost.
    pub fn suspend_cost(&self) -> Option<ManaCost> {
        self.abilities.iter().find_map(Ability::suspend_cost)
    }

    /// The least X that this face's suspend cost may be paid with: 1 for "Suspend X—[cost]. X can't
    /// be 0.", and otherwise 0.
    pub fn suspend_least_x(&self) -> u8 {
        (self.abilities.iter())
            .find(|ability| ability.suspend_cost().is_some())
            .map_or(0, Ability::least_x)
    }
}
