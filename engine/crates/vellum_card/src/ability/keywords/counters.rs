//! Keywords that put counters on a permanent as it enters, and those that count them down in
//! its controller's upkeep: fading, vanishing, sunburst, compleated, bloodthirst and graft.
//!
//! Fading and vanishing are several abilities each, written as consecutive abilities from
//! separate builders. The first one says the keyword line with its reminder text, and the
//! renderer says nothing of the ones that follow it. Each builder's numbered entry comes from a
//! static table, because a `const fn` cannot make a static from its argument; the renderer
//! recognizes a keyword by the address of its table entry.

use crate::continuous::{Replacement, Rewrite};
use crate::counter::CounterKind;
use crate::effect::{Amount, Comparison, Condition, Effect, Objects, Players, Span, Tally};
use crate::trigger::{Subject, Trigger, TriggerEvent};

use super::YOUR_UPKEEP;
use crate::ability::{Ability, Behavior};

/// The largest N of fading, vanishing and bloodthirst: no printed card's is above 12, which is Regenerations Restored's vanishing.
pub const COUNTERS_MOST: u8 = 12;

const ENTRIES: usize = COUNTERS_MOST as usize + 1;

/// `Amount::Fixed(n)` at index `n`, for the "enters with N counters" of the keywords here.
pub(crate) static FIXED: [Amount; ENTRIES] = {
    let mut amounts = [Amount::Fixed(0); ENTRIES];
    let mut n: u8 = 0;
    while n <= COUNTERS_MOST {
        amounts[n as usize] = Amount::Fixed(n);
        n += 1;
    }
    amounts
};

/// "This permanent enters with N [kind] counters on it", by N, for one keyword.
const fn entering_with(kind: CounterKind) -> [Replacement; ENTRIES] {
    let mut replacements = [Replacement::NONE; ENTRIES];
    let mut n = 0;
    while n < ENTRIES {
        replacements[n] = Replacement::enters_with_counters(kind, &FIXED[n]);
        n += 1;
    }
    replacements
}

/// Fading's replacements, by N (CR 702.32a).
pub(crate) static FADING: [Replacement; ENTRIES] = entering_with(CounterKind::Fade);

/// Vanishing's replacements, by N (CR 702.63a).
pub(crate) static VANISHING: [Replacement; ENTRIES] = entering_with(CounterKind::Time);

/// Bloodthirst's replacements, by N (CR 702.54a).
pub(crate) static BLOODTHIRST: [Replacement; ENTRIES] = entering_with(CounterKind::PlusOne);

/// Bloodthirst X's replacement (CR 702.54b).
pub(crate) static BLOODTHIRST_X: Replacement = Replacement::enters_with_counters(
    CounterKind::PlusOne,
    &Amount::Tally(Players::EachOpponent, Tally::DamageTaken, Span::ThisTurn),
);

/// Graft's replacements, by N (CR 702.58a).
pub(crate) static GRAFT: [Replacement; ENTRIES] = entering_with(CounterKind::PlusOne);

/// Graft's "you may move a +1/+1 counter from this permanent onto that creature"
/// (CR 702.58a).
pub static GRAFT_MOVE: Effect = Effect::May {
    player: Players::You,
    effect: &MOVE_PLUS_ONE,
};

const MOVE_PLUS_ONE: Effect =
    crate::effect::build::move_counter(CounterKind::PlusOne, Objects::This, Objects::TriggeredOn);

/// Graft's "Whenever another creature enters" (CR 702.58a).
const ANOTHER_CREATURE_ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::Another(crate::effect::build::creature()),
);

/// Graft's intervening "if this permanent has a +1/+1 counter on it" (CR 702.58a).
static HAS_PLUS_ONE_COUNTER: Condition = has_counter(CounterKind::PlusOne);

/// Sunburst's replacement (CR 702.44a).
pub(crate) static SUNBURST: Replacement = Replacement::this_enters(Rewrite::Sunburst);

/// Compleated's replacement (CR 702.150a).
pub(crate) static COMPLEATED: Replacement = Replacement::this_enters(Rewrite::Compleated);

/// "If it has a [kind] counter on it".
const fn has_counter(kind: CounterKind) -> Condition {
    Condition::Compare(
        Amount::Counters(Objects::This, kind),
        Comparison::AtLeast,
        Amount::Fixed(1),
    )
}

const REMOVE_FADE: Effect = Effect::RemoveCounters {
    objects: Objects::This,
    kind: Some(CounterKind::Fade),
    count: Amount::Fixed(1),
    up_to: false,
};

/// Fading's upkeep effect (CR 702.32a): "remove a fade counter from this permanent. If you
/// can't, sacrifice the permanent."
pub static FADING_UPKEEP: Effect = Effect::If {
    condition: has_counter(CounterKind::Fade),
    then: &REMOVE_FADE,
    otherwise: Some(&Effect::Sacrifice(Objects::This)),
};

/// Vanishing's upkeep effect (CR 702.63a): "remove a time counter from it".
pub static VANISHING_UPKEEP: Effect = Effect::RemoveCounters {
    objects: Objects::This,
    kind: Some(CounterKind::Time),
    count: Amount::Fixed(1),
    up_to: false,
};

/// Vanishing's intervening "if it has a time counter on it" (CR 702.63a).
static HAS_TIME_COUNTER: Condition = has_counter(CounterKind::Time);

/// Vanishing's "When the last time counter is removed from this permanent" (CR 702.63a).
const LAST_TIME_COUNTER: Trigger = Trigger::of(
    TriggerEvent::LastCounterRemoved(CounterKind::Time),
    Subject::This,
);

/// Vanishing's "sacrifice it" (CR 702.63a).
pub static VANISHING_SACRIFICE: Effect = Effect::Sacrifice(Objects::This);

/// Bloodthirst's "If an opponent was dealt damage this turn" (CR 702.54a).
static OPPONENT_DEALT_DAMAGE: Condition = Condition::DealtDamageThisTurn(Players::EachOpponent);

impl Ability {
    /// Fading N's replacement ([CR 702.32a]): "Fading is a keyword that represents two
    /// abilities. “Fading N” means “This permanent enters with N fade counters on it” and “At
    /// the beginning of your upkeep, remove a fade counter from this permanent. If you can't,
    /// sacrifice the permanent.”" The face lists [`Ability::fading_upkeep`] right after it.
    /// Parallax Wave, Blastoderm and Parallax Nexus have fading. N runs from 0 to
    /// [`COUNTERS_MOST`]; a larger N fails to build.
    ///
    /// [CR 702.32a]: https://yawgatog.com/resources/magic-rules/#R70232a
    pub const fn fading(n: u8) -> Ability {
        assert!(n <= COUNTERS_MOST, "fading runs from 0 to 12");
        Ability::replacing(&FADING[n as usize])
    }

    /// Fading's upkeep trigger (CR 702.32a): "At the beginning of your upkeep, remove a fade
    /// counter from this permanent. If you can't, sacrifice the permanent." It follows
    /// [`Ability::fading`] in the face's list.
    pub const fn fading_upkeep() -> Ability {
        Ability::triggered(&YOUR_UPKEEP).effect(&FADING_UPKEEP)
    }

    /// Vanishing N's replacement ([CR 702.63a]): "Vanishing is a keyword that represents three
    /// abilities. “Vanishing N” means “This permanent enters with N time counters on it,” “At
    /// the beginning of your upkeep, if this permanent has a time counter on it, remove a time
    /// counter from it,” and “When the last time counter is removed from this permanent,
    /// sacrifice it.”" The face lists [`Ability::vanishing_upkeep`] and
    /// [`Ability::vanishing_sacrifice`] right after it. A card with vanishing and no number
    /// ([CR 702.63b]: "Vanishing without a number means “At the beginning of your upkeep,
    /// if this permanent has a time counter on it, remove a time counter from it” and “When
    /// the last time counter is removed from this permanent, sacrifice it.”"), as Tidewalker
    /// has, lists only those two, after its own way of getting time counters. Keldon
    /// Marauders and Calciderm have vanishing. N runs from 0 to [`COUNTERS_MOST`].
    ///
    /// [CR 702.63a]: https://yawgatog.com/resources/magic-rules/#R70263a
    /// [CR 702.63b]: https://yawgatog.com/resources/magic-rules/#R70263b
    pub const fn vanishing(n: u8) -> Ability {
        assert!(n <= COUNTERS_MOST, "vanishing runs from 0 to 12");
        Ability::replacing(&VANISHING[n as usize])
    }

    /// Vanishing's upkeep trigger (CR 702.63a): "At the beginning of your upkeep, if this
    /// permanent has a time counter on it, remove a time counter from it". It follows
    /// [`Ability::vanishing`], or opens a card's vanishing without a number, and
    /// [`Ability::vanishing_sacrifice`] follows it.
    pub const fn vanishing_upkeep() -> Ability {
        Ability::triggered(&YOUR_UPKEEP)
            .only_if(&HAS_TIME_COUNTER)
            .effect(&VANISHING_UPKEEP)
    }

    /// Vanishing's last trigger (CR 702.63a): "When the last time counter is removed from this
    /// permanent, sacrifice it." It follows [`Ability::vanishing_upkeep`]. Whatever removes the
    /// last counter, an upkeep or another effect, makes it trigger at once.
    pub const fn vanishing_sacrifice() -> Ability {
        Ability::triggered(&LAST_TIME_COUNTER).effect(&VANISHING_SACRIFICE)
    }

    /// Graft N's replacement ([CR 702.58a]): "Graft represents both a static ability and a
    /// triggered ability. “Graft N” means “This permanent enters with N +1/+1 counters on it”
    /// and “Whenever another creature enters, if this permanent has a +1/+1 counter on it, you
    /// may move a +1/+1 counter from this permanent onto that creature.”" The face lists
    /// [`Ability::graft_move`] right after it. Aquastrand Spider, Cytoplast Manipulator and
    /// Vigean Hydropon have graft. N runs from 0 to [`COUNTERS_MOST`].
    ///
    /// [CR 702.58a]: https://yawgatog.com/resources/magic-rules/#R70258a
    pub const fn graft(n: u8) -> Ability {
        assert!(n <= COUNTERS_MOST, "graft runs from 0 to 12");
        Ability::replacing(&GRAFT[n as usize])
    }

    /// Graft's trigger (CR 702.58a): "Whenever another creature enters, if this permanent has
    /// a +1/+1 counter on it, you may move a +1/+1 counter from this permanent onto that
    /// creature." It follows [`Ability::graft`]; each instance of graft works separately (see
    /// CR 702.58b).
    pub const fn graft_move() -> Ability {
        Ability::triggered(&ANOTHER_CREATURE_ENTERS)
            .only_if(&HAS_PLUS_ONE_COUNTER)
            .effect(&GRAFT_MOVE)
    }

    /// Whether this is [`Ability::graft_move`]. It moves a counter off its own permanent,
    /// which a permanent that has left the battlefield can't give.
    #[must_use]
    pub fn is_graft_move(&self) -> bool {
        self.data_effects()
            .any(|effect| std::ptr::eq(effect, &raw const GRAFT_MOVE))
    }

    /// Sunburst ([`Rewrite::Sunburst`]): "This permanent enters with a +1/+1 counter on it
    /// for each color of mana spent to cast it" if it enters as a creature, and with that
    /// many charge counters otherwise. Pentad Prism and Arcbound Wanderer have it.
    pub const fn sunburst() -> Ability {
        Ability::replacing(&SUNBURST)
    }

    /// Compleated ([CR 702.150a]): "Compleated is a static ability found on some planeswalker
    /// cards. Compleated means “If this permanent would enter with one or more loyalty counters
    /// on it and the player who cast it chose to pay life for any part of its cost represented by
    /// Phyrexian mana symbols, it instead enters the battlefield with that many loyalty counters
    /// minus two for each of those mana symbols.”"
    ///
    /// [CR 702.150a]: https://yawgatog.com/resources/magic-rules/#R702150a
    pub const fn compleated() -> Ability {
        Ability::replacing(&COMPLEATED)
    }

    /// Bloodthirst N ([CR 702.54a]): "Bloodthirst is a static ability. “Bloodthirst N” means
    /// “If an opponent was dealt damage this turn, this permanent enters with N +1/+1 counters
    /// on it.”" Stormblood Berserker, Bloodrage Vampire and Bloodlord of Vaasgoth have it. N
    /// runs from 0 to [`COUNTERS_MOST`].
    ///
    /// [CR 702.54a]: https://yawgatog.com/resources/magic-rules/#R70254a
    pub const fn bloodthirst(n: u8) -> Ability {
        assert!(n <= COUNTERS_MOST, "bloodthirst runs from 0 to 12");
        Ability::replacing(&BLOODTHIRST[n as usize]).only_if(&OPPONENT_DEALT_DAMAGE)
    }

    /// Bloodthirst X ([CR 702.54b]): "“Bloodthirst X” is a special form of bloodthirst.
    /// “Bloodthirst X” means “This permanent enters with X +1/+1 counters on it, where X is the
    /// total damage your opponents have been dealt this turn.”" An opponent who has left the game
    /// counts with the damage they were dealt. Petrified Wood-Kin has it.
    ///
    /// [CR 702.54b]: https://yawgatog.com/resources/magic-rules/#R70254b
    pub const fn bloodthirst_x() -> Ability {
        Ability::replacing(&BLOODTHIRST_X)
    }
}

/// The counter keyword whose replacement `replacement` is, by the address of its table entry,
/// with its N.
pub fn counter_keyword(replacement: &Replacement) -> Option<(CounterKeyword, u8)> {
    let index = |table: &[Replacement; ENTRIES]| {
        table
            .iter()
            .position(|entry| core::ptr::eq(entry, replacement))
            .and_then(|n| u8::try_from(n).ok())
    };
    if core::ptr::eq(replacement, &raw const SUNBURST) {
        return Some((CounterKeyword::Sunburst, 0));
    }
    if core::ptr::eq(replacement, &raw const COMPLEATED) {
        return Some((CounterKeyword::Compleated, 0));
    }
    if core::ptr::eq(replacement, &raw const BLOODTHIRST_X) {
        return Some((CounterKeyword::BloodthirstX, 0));
    }
    [
        (CounterKeyword::Fading, &FADING),
        (CounterKeyword::Vanishing, &VANISHING),
        (CounterKeyword::Bloodthirst, &BLOODTHIRST),
        (CounterKeyword::Graft, &GRAFT),
    ]
    .into_iter()
    .find_map(|(keyword, table)| Some((keyword, index(table)?)))
}

impl Ability {
    /// Whether this is an ability that `keyword` stands for and that every instance of it has: the
    /// replacement that puts its counters, or for vanishing the trigger that sacrifices the
    /// permanent, which vanishing without a number has too (see CR 702.63b).
    pub fn is_counter_keyword(&self, keyword: CounterKeyword) -> bool {
        let sacrifices = matches!(keyword, CounterKeyword::Vanishing)
            && matches!(self.body(), Behavior::Data(effect) if core::ptr::eq(effect, &raw const VANISHING_SACRIFICE));
        sacrifices
            || (self.replacement().and_then(counter_keyword))
                .is_some_and(|(found, _)| found == keyword)
    }
}

/// A keyword of this file, as [`counter_keyword`] finds it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CounterKeyword {
    Fading,
    Vanishing,
    Sunburst,
    Compleated,
    Bloodthirst,
    BloodthirstX,
    Graft,
}

impl CounterKeyword {
    /// The keyword as a sentence says it, without its number.
    pub const fn name(self) -> &'static str {
        match self {
            CounterKeyword::Fading => "fading",
            CounterKeyword::Vanishing => "vanishing",
            CounterKeyword::Sunburst => "sunburst",
            CounterKeyword::Compleated => "compleated",
            CounterKeyword::Bloodthirst | CounterKeyword::BloodthirstX => "bloodthirst",
            CounterKeyword::Graft => "graft",
        }
    }
}
