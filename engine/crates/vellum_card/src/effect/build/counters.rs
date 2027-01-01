//! Builders for counters on objects and mana in a player's pool.

use crate::CounterEffect;
use crate::ManaGain;
use crate::counter::CounterKind;
use crate::effect::{
    Amount, ColorChooser, DividedTotal, Effect, Objects, OneColorTerms, Players, Recipients,
};
use crate::index::SpecIx;
use crate::mana::{ManaColor, ManaSet};

/// "Remove all [kind] counters from [objects]". Each loses as many as all of them have
/// together, which is at least what it has (see CR 609.3).
pub const fn remove_all_counters_of_kind(objects: &'static Objects, kind: CounterKind) -> Effect {
    Effect::Counters(CounterEffect::RemoveCounters {
        objects: *objects,
        kind: Some(kind),
        count: Amount::AllCounters(objects),
        up_to: false,
    })
}

/// [`Effect::AddCounters`]: "put [count] [kind] counters on [objects]"
/// ([CR 122.1](https://yawgatog.com/resources/magic-rules/#R1221)): "A counter is a
/// marker placed on an object or player that modifies its characteristics and/or
/// interacts with a rule, ability, or effect."
pub const fn add_counters(objects: Objects, kind: CounterKind, count: u8) -> Effect {
    Effect::AddCounters {
        objects,
        kind,
        count: Amount::Fixed(count),
    }
}

/// [`CounterEffect::AddCountersToBoth`]: "put [count] [kind] counters on [first] and [count] [kind]
/// counters on [second]", as one instruction, so the counters are put at the same time. A
/// permanent that both name is given both numbers at once, which a replacement effect sees as one
/// placement ([CR 614.1a]): "Effects that use the word “instead” are replacement effects." Hardened
/// Scales makes two such counters three, where two instructions would make them four. Sumala
/// Sentry.
///
/// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
pub const fn add_counters_to_both(
    first: Objects,
    second: Objects,
    kind: CounterKind,
    count: u8,
) -> Effect {
    Effect::Counters(CounterEffect::AddCountersToBoth {
        first,
        second,
        kind,
        count,
    })
}

/// [`CounterEffect::AddCounterKinds`]: "put [a +1/+1 counter and a trample counter] on [objects]", as one
/// instruction, so the kinds are put at the same time and an ability that triggers on "one or more
/// counters" being put triggers once for each permanent
/// ([CR 603.2c](https://yawgatog.com/resources/magic-rules/#R6032c)): "An ability triggers only
/// once each time its trigger event occurs." `kinds` names two or more kinds, each with its number.
pub const fn add_counter_kinds(objects: Objects, kinds: &'static [(CounterKind, u8)]) -> Effect {
    Effect::Counters(CounterEffect::AddCounterKinds { objects, kinds })
}

/// [`CounterEffect::AddCountersBy`]: "[player] puts [count] [kind] counters on [objects]". The
/// named player puts them, not the ability's controller
/// ([CR 122.6](https://yawgatog.com/resources/magic-rules/#R1226)): "Some spells and abilities
/// refer to counters being put on an object."
pub const fn player_adds_counters(
    player: Players,
    objects: Objects,
    kind: CounterKind,
    count: u8,
) -> Effect {
    Effect::Counters(CounterEffect::AddCountersBy {
        player,
        objects,
        kind,
        count,
    })
}

/// [`CounterEffect::AddCountersUpTo`]: "put up to [most] [kind] counters on [objects]". The player
/// names a number from none to `most` for each permanent as the instruction is carried out
/// ([CR 608.2d]): "If an effect of a spell or ability offers any choices other than choices
/// already made as part of casting the spell, activating the ability, or otherwise putting the
/// spell or ability on the stack, the player announces these while applying the effect." That
/// many are put on it at one time, so several lore counters pass several chapters of a Saga at
/// once (see CR 715.2b). Esper Terra.
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
pub const fn add_counters_up_to(objects: Objects, kind: CounterKind, most: u8) -> Effect {
    Effect::Counters(CounterEffect::AddCountersUpTo {
        objects,
        kind,
        most,
    })
}

/// [`CounterEffect::EntersWithAdditional`]: "[spells] enter with [count] additional [kind] counters
/// on them" ([CR 614.1c]): "Effects that read '[This permanent] enters with . . . ,' 'As
/// [this permanent] enters . . . ,' or '[This permanent] enters as . . . ' are replacement
/// effects." The number is fixed as the instruction is carried out. The effect is about that
/// spell alone and lasts until it leaves the stack: a spell that is countered gives nothing,
/// and neither does its card if it enters the battlefield some other way later.
/// Summon: Fenrir, Torgal, A Fine Hound.
///
/// [CR 614.1c]: https://yawgatog.com/resources/magic-rules/#R6141c
pub const fn enters_with_additional(spells: Objects, kind: CounterKind, count: Amount) -> Effect {
    Effect::Counters(CounterEffect::EntersWithAdditional {
        spells,
        kind,
        count,
    })
}

/// [`Effect::AddCounters`] with [`Amount::Divided`]: "distribute [total] [kind] counters among
/// [targets]" of the first target spec, as Elven Rite and Abzan Charm do.
pub const fn distribute_counters(kind: CounterKind, total: u8) -> Effect {
    Effect::AddCounters {
        objects: Objects::Target(SpecIx::new(0)),
        kind,
        count: Amount::Divided {
            spec: SpecIx::new(0),
            total: DividedTotal::Fixed(total),
        },
    }
}

/// [`CounterEffect::DistributeCounters`]: "distribute [count] [kind] counters among any number of
/// [objects]", which are no targets, as Crashing Wave's "tapped creatures your opponents
/// control". You divide them as the spell or ability resolves ([CR 608.2d]): "If an effect
/// divides or distributes something, such as damage or counters, as a player chooses among any
/// number of untargeted players and/or objects, the player chooses the amount and division such
/// that each chosen player or object receives at least one of whatever is being divided."
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
pub const fn distribute_among(objects: Objects, kind: CounterKind, count: u8) -> Effect {
    Effect::Counters(CounterEffect::DistributeCounters {
        objects,
        kind,
        count,
        some: false,
    })
}

/// [`CounterEffect::DistributeCountersBy`]: [`distribute_among`] of a number counted as the spell or
/// ability resolves, as Feast of the Victorious Dead's "distribute that many +1/+1 counters".
pub const fn distribute_among_by(objects: Objects, kind: CounterKind, count: Amount) -> Effect {
    Effect::Counters(CounterEffect::DistributeCountersBy {
        objects,
        kind,
        count,
        some: false,
    })
}

/// `distribution` with at least one of its objects chosen: Awaken the Maelstrom's "among one, two,
/// or three creatures you control", or Vastwood Hydra's "you may distribute", whose "you may" has
/// already asked whether to choose any. Without this, "any number" includes none ([CR 107.1c]).
///
/// [CR 107.1c]: https://yawgatog.com/resources/magic-rules/#R1071c
pub const fn choosing_some(mut distribution: Effect) -> Effect {
    if let Effect::Counters(
        CounterEffect::DistributeCounters { some, .. }
        | CounterEffect::DistributeCountersBy { some, .. },
    ) = &mut distribution
    {
        *some = true;
    } else {
        panic!("only a distribution of counters chooses some of its objects");
    }
    distribution
}

/// [`Effect::Earthbend`]: "earthbend [count]", of the land `target` names.
pub const fn earthbend(target: Objects, count: Amount) -> Effect {
    Effect::Earthbend { target, count }
}

/// [`Effect::Monstrosity`]: "monstrosity [count]".
pub const fn monstrosity(count: u8) -> Effect {
    Effect::Monstrosity(Amount::Fixed(count))
}

/// [`CounterEffect::RemoveAllCounters`]: "remove all counters from [objects]".
pub const fn remove_all_counters(objects: Objects) -> Effect {
    Effect::Counters(CounterEffect::RemoveAllCounters(objects))
}

/// [`CounterEffect::RemoveAllCountersFrom`] of players: "[player] loses all counters", those of every
/// kind they have ([CR 122.1]): "A counter is a marker placed on an object or player". Suncleanser.
///
/// [CR 122.1]: https://yawgatog.com/resources/magic-rules/#R1221
pub const fn lose_all_counters(player: Players) -> Effect {
    Effect::Counters(CounterEffect::RemoveAllCountersFrom(Recipients::Players(
        player,
    )))
}

/// [`CounterEffect::RemovePlayerCounters`] of as many as the one player `player` names has: "[player]
/// loses all [kind] counters" ([CR 122.1]): "A counter is a marker placed on an object or player".
/// Their counters of other kinds stay. Survivor's Med Kit.
///
/// [CR 122.1]: https://yawgatog.com/resources/magic-rules/#R1221
pub const fn lose_all_counters_of_kind(player: Players, kind: CounterKind) -> Effect {
    Effect::Counters(CounterEffect::RemovePlayerCounters {
        player,
        kind: Some(kind),
        count: Amount::PlayerCounters(player, kind),
        up_to: false,
    })
}

/// [`CounterEffect::DoubleCounters`]: "double the number of [kind] counters on [objects]".
pub const fn double_counters(objects: Objects, kind: CounterKind) -> Effect {
    Effect::Counters(CounterEffect::DoubleCounters {
        objects,
        kind: Some(kind),
    })
}

/// [`CounterEffect::DoubleCounters`] of every kind: "double the number of each kind of counter on
/// [objects]".
pub const fn double_each_kind_of_counter(objects: Objects) -> Effect {
    Effect::Counters(CounterEffect::DoubleCounters {
        objects,
        kind: None,
    })
}

/// [`CounterEffect::DoublePlayerCounters`]: "double the number of [kind] counters [player] has".
pub const fn double_player_counters(player: Players, kind: CounterKind) -> Effect {
    Effect::Counters(CounterEffect::DoublePlayerCounters {
        player,
        kind: Some(kind),
    })
}

/// [`CounterEffect::DoublePlayerCounters`] of every kind: "double the number of each kind of counter
/// [player] has".
pub const fn double_each_kind_of_player_counter(player: Players) -> Effect {
    Effect::Counters(CounterEffect::DoublePlayerCounters { player, kind: None })
}

/// [`CounterEffect::MoveCounter`]: "move a [kind] counter from [from] onto [to]"
/// ([CR 122.5](https://yawgatog.com/resources/magic-rules/#R1225)): "If an effect says to
/// “move” a counter, it means to remove that counter from the object it’s currently on and put
/// it onto a second object. If either of these actions isn’t possible, it’s not possible to
/// move a counter, and no counter is removed from or put onto anything." `from` and `to` each
/// name one permanent. Graft (Aquastrand Spider,
/// Cytoplast Manipulator) moves a +1/+1 counter onto an entering creature, and Nesting
/// Grounds and Daghatar the Adamant move counters between permanents.
pub const fn move_counter(kind: CounterKind, from: Objects, to: Objects) -> Effect {
    Effect::Counters(CounterEffect::MoveCounter {
        kind: Some(kind),
        from,
        to,
    })
}

/// [`CounterEffect::MoveCounter`] of any kind: "move a counter from [from] onto [to]". The controller
/// of the spell or ability chooses the kind as it resolves
/// ([CR 608.2d](https://yawgatog.com/resources/magic-rules/#R6082d)): "If an effect of a spell
/// or ability offers any choices other than choices already made ..., the player announces these
/// while applying the effect." Nesting Grounds.
pub const fn move_any_counter(from: Objects, to: Objects) -> Effect {
    Effect::Counters(CounterEffect::MoveCounter {
        kind: None,
        from,
        to,
    })
}

/// [`CounterEffect::MoveOneOfEachMissingCounter`]: "move a counter of each kind not on [to] from [from]
/// onto [to]", for the first ability of Goldberry, River-Daughter. Both sides name one permanent.
/// One counter moves for each kind that `from` has and `to` has none of as the instruction is
/// carried out, all at once, and nobody chooses. What moving is, and when nothing moves, is on
/// [`move_counter`].
pub const fn move_one_of_each_missing_counter(from: Objects, to: Objects) -> Effect {
    Effect::Counters(CounterEffect::MoveOneOfEachMissingCounter { from, to })
}

/// [`CounterEffect::MoveSomeCounters`]: "move one or more counters from [from] onto [to]", for the second
/// ability of Goldberry, River-Daughter. Both sides name one permanent. The controller of the
/// spell or ability chooses the counters as it resolves
/// ([CR 608.2d](https://yawgatog.com/resources/magic-rules/#R6082d)), one at a time and at least
/// one, and they move at once. "If you do" after it ([`crate::Condition::Did`]) asks whether a
/// counter moved.
pub const fn move_some_counters(from: Objects, to: Objects) -> Effect {
    Effect::Counters(CounterEffect::MoveSomeCounters { from, to })
}

/// [`CounterEffect::PutCountersOf`]: "put [from]'s counters on [to]", every counter of every kind that
/// `from` has, or had as it last existed.
pub const fn put_counters_of(from: Objects, to: Objects) -> Effect {
    Effect::Counters(CounterEffect::PutCountersOf { from, to })
}

/// [`CounterEffect::PutOneOfEachTriggeredCounterKind`]: "put one of each of those kinds of counters on
/// [objects]", in an ability that triggers on "one or more counters" being put on a permanent
/// ([`crate::TriggerEvent::CountersPut`], batched). "Those kinds" are the kinds its event put,
/// one counter each however many of a kind there were, and they stay the same whatever becomes
/// of the permanent or its counters before the ability resolves. Aragorn, Company Leader.
pub const fn put_one_of_each_triggered_kind(objects: Objects) -> Effect {
    Effect::Counters(CounterEffect::PutOneOfEachTriggeredCounterKind(objects))
}

/// [`CounterEffect::PutTriggeredCounters`]: "put the same number and kind of counters on [objects]",
/// in an ability that triggers on "one or more counters" being put on a permanent
/// ([`crate::TriggerEvent::CountersPut`], batched). Captain Marvel, Apex Avenger.
pub const fn put_triggered_counters(objects: Objects) -> Effect {
    Effect::Counters(CounterEffect::PutTriggeredCounters(objects))
}

/// [`CounterEffect::RemoveCounters`]: "remove [count] [kind] counters from [objects]".
pub const fn remove_counters(objects: Objects, kind: CounterKind, count: u8) -> Effect {
    Effect::Counters(CounterEffect::RemoveCounters {
        objects,
        kind: Some(kind),
        count: Amount::Fixed(count),
        up_to: false,
    })
}

/// [`CounterEffect::RemoveCounters`] of every counter of one kind: "remove all [kind] counters from
/// this". It removes as many as there are counters of all kinds, and so every counter of
/// `kind` ([CR 609.3](https://yawgatog.com/resources/magic-rules/#R6093)): "If an effect
/// attempts to do something impossible, it does only as much as possible." The outcome is the
/// counters removed, so [`crate::Condition::Did`] says whether any were.
pub const fn remove_all_counters_of_kind_from_this(kind: CounterKind) -> Effect {
    Effect::Counters(CounterEffect::RemoveCounters {
        objects: Objects::This,
        kind: Some(kind),
        count: Amount::AllCounters(&Objects::This),
        up_to: false,
    })
}

/// [`CounterEffect::RemoveCounters`] of any kinds: "remove [count] counters from [objects]", the
/// kinds chosen one counter at a time as Loch Mare's and Flitterwing Nuisance's are.
pub const fn remove_any_counters(objects: Objects, count: u8) -> Effect {
    Effect::Counters(CounterEffect::RemoveCounters {
        objects,
        kind: None,
        count: Amount::Fixed(count),
        up_to: false,
    })
}

/// [`CounterEffect::RemoveCounters`] that may stop early: "remove up to [count] [kind] counters from
/// [objects]", or of any kinds with no `kind`, as Heartless Act's "Remove up to three counters
/// from target creature".
pub const fn remove_up_to_counters(
    objects: Objects,
    kind: Option<CounterKind>,
    count: u8,
) -> Effect {
    Effect::Counters(CounterEffect::RemoveCounters {
        objects,
        kind,
        count: Amount::Fixed(count),
        up_to: true,
    })
}

/// [`CounterEffect::RemovePlayerCounters`] of one counter of any kind that its controller may decline:
/// "you may remove a counter from [player]", as Etched Slith says of "another target permanent
/// or opponent" ([CR 122.1]): "A counter is a marker placed on an object or player that modifies
/// its characteristics and/or interacts with a rule, ability, or effect. ... Counters with the
/// same name or description are interchangeable." The controller of the spell or ability chooses
/// the kind as it resolves (see CR 608.2d), and a player with no counter asks nothing.
///
/// [CR 122.1]: https://yawgatog.com/resources/magic-rules/#R1221
pub const fn remove_a_player_counter(player: Players) -> Effect {
    Effect::Counters(CounterEffect::RemovePlayerCounters {
        player,
        kind: None,
        count: Amount::Fixed(1),
        up_to: true,
    })
}

/// [`crate::ManaGain::Choice`]: "[player] adds [mana]".
pub const fn add_mana(player: Players, mana: ManaSet) -> Effect {
    Effect::Mana(ManaGain::Choice { player, mana })
}

/// [`crate::ManaGain::OfKind`]: "[player] adds [amount] mana of [kind]".
pub const fn add_mana_of_kind(player: Players, kind: ManaColor, amount: Amount) -> Effect {
    Effect::Mana(ManaGain::OfKind {
        player,
        kind,
        amount,
        spent_only: None,
    })
}

/// [`crate::ManaGain::OfKind`] with a restriction: "[player] adds [amount] mana of [kind]. Spend
/// this mana only to [what `spent_only` names]", as Smoky Lounge says (see CR 106.6).
pub const fn add_restricted_mana_of_kind(
    player: Players,
    kind: ManaColor,
    amount: Amount,
    spent_only: &'static crate::ManaRestriction,
) -> Effect {
    Effect::Mana(ManaGain::OfKind {
        player,
        kind,
        amount,
        spent_only: Some(spent_only),
    })
}

/// [`crate::ManaGain::KeptRestricted`]: "[player] adds [amount] mana of [color]. This mana can't be
/// spent to [what `spent_only` rules out]. Until end of turn, you don't lose this mana as steps
/// and phases end", as Karn, Legacy Reforged says ([CR 106.6]): "Some spells or abilities that
/// produce mana restrict how that mana can be spent". `until` is [`crate::Duration::EndOfTurn`],
/// the one duration a pool keeps restricted mana for.
///
/// [CR 106.6]: https://yawgatog.com/resources/magic-rules/#R1066
pub const fn add_mana_kept_restricted(
    player: Players,
    color: ManaColor,
    amount: Amount,
    until: crate::Duration,
    spent_only: &'static crate::ManaRestriction,
) -> Effect {
    Effect::Mana(ManaGain::KeptRestricted {
        player,
        color,
        amount,
        until,
        spent_only,
    })
}

/// [`crate::ManaGain::InAnyCombination`]: "[player] adds [amount] mana in any combination of colors".
pub const fn add_mana_in_any_combination(player: Players, amount: Amount) -> Effect {
    Effect::Mana(ManaGain::InAnyCombination {
        player,
        amount,
        colors: crate::Colors(0b1_1111),
    })
}

/// [`crate::ManaGain::KeptRestrictedCombination`]: "[player] adds [amount] mana in any
/// combination of colors. Spend this mana only to [...]. Until end of turn, you don't lose this
/// mana as steps and phases end." (Klauth, Unrivaled Ancient).
pub const fn add_kept_restricted_mana_in_any_combination(
    player: Players,
    amount: Amount,
    restriction: &'static crate::ManaRestriction,
) -> Effect {
    Effect::Mana(ManaGain::KeptRestrictedCombination {
        player,
        amount,
        restriction,
    })
}

/// [`crate::ManaGain::RestrictedCombination`]: "[player] adds [amount] mana in any
/// combination of colors. Spend this mana only to [...]" (Sarkhan, Fireblood).
pub const fn add_restricted_mana_in_any_combination(
    player: Players,
    amount: Amount,
    restriction: &'static crate::ManaRestriction,
) -> Effect {
    Effect::Mana(ManaGain::RestrictedCombination {
        player,
        amount,
        restriction,
    })
}

/// [`crate::ManaGain::InAnyCombinationOf`]: "[player] adds [count] mana in any combination of
/// [objects]'s colors".
pub const fn add_mana_in_any_combination_of(
    player: Players,
    colors_of: Objects,
    count: Amount,
) -> Effect {
    Effect::Mana(ManaGain::InAnyCombinationOf(crate::ManaInColorsOf {
        player,
        colors_of,
        count,
    }))
}

/// [`crate::ManaGain::KeptInColors`]: "[player] adds [amount] mana in any combination of [colors].
/// Until end of turn, you don't lose this mana as steps and phases end." `until` is the end of the
/// turn or of combat.
pub const fn add_kept_mana_in_colors(
    player: Players,
    amount: Amount,
    colors: crate::Colors,
    until: crate::Duration,
) -> Effect {
    Effect::Mana(ManaGain::KeptInColors(crate::KeptManaInColors {
        player,
        amount,
        colors,
        until,
    }))
}

/// [`crate::ManaGain::OfOneColor`]: "[player] adds [amount] mana of any one color".
pub const fn add_mana_of_one_color(player: Players, amount: Amount) -> Effect {
    Effect::Mana(ManaGain::OfOneColor {
        player,
        amount,
        terms: OneColorTerms::PLAIN,
    })
}

/// [`crate::ManaGain::OfOneColor`] that is kept as steps and phases end: "[player] adds [amount]
/// mana of any one color. Until end of turn, you don't lose this mana as steps and phases end."
/// (Branch of Vitu-Ghazi). `until` is the end of the turn or of combat.
pub const fn add_kept_mana_of_one_color(
    player: Players,
    amount: Amount,
    until: crate::Duration,
) -> Effect {
    Effect::Mana(ManaGain::OfOneColor {
        player,
        amount,
        terms: OneColorTerms {
            kept: Some(until),
            ..OneColorTerms::PLAIN
        },
    })
}

/// [`crate::ManaGain::OfOneColor`] with a restriction on what it pays for: "[player] adds [amount]
/// mana of any one color. Spend this mana only to [...]" (Boommobile).
pub const fn add_restricted_mana_of_one_color(
    player: Players,
    amount: Amount,
    spent_only: &'static crate::ManaRestriction,
) -> Effect {
    Effect::Mana(ManaGain::OfOneColor {
        player,
        amount,
        terms: OneColorTerms {
            spent_only: Some(spent_only),
            ..OneColorTerms::PLAIN
        },
    })
}

/// [`crate::ManaGain::OfOneColor`] among some colors, with a restriction on what it pays for: "add
/// {U}, {R}, or {W}. Spend this mana only to [...]" (Narset of the Ancient Way).
pub const fn add_restricted_mana_of_one_of(
    player: Players,
    colors: crate::Colors,
    amount: Amount,
    spent_only: &'static crate::ManaRestriction,
) -> Effect {
    Effect::Mana(ManaGain::OfOneColor {
        player,
        amount,
        terms: OneColorTerms::PLAIN.among(colors).spent_only_on(spent_only),
    })
}

/// [`crate::ManaGain::OfOneColor`] whose color you choose: "Choose a color. [player] adds [amount]
/// mana of the chosen color" (Radiant Lotus).
pub const fn choose_color_and_add_mana(player: Players, amount: Amount) -> Effect {
    Effect::Mana(ManaGain::OfOneColor {
        player,
        amount,
        terms: OneColorTerms {
            chooser: ColorChooser::You,
            ..OneColorTerms::PLAIN
        },
    })
}

/// [`Effect::AddPlayerCounters`]: "[player] gets [count] [kind] counters".
pub const fn add_player_counters(player: Players, kind: CounterKind, count: u8) -> Effect {
    Effect::AddPlayerCounters {
        player,
        kind,
        count: Amount::Fixed(count),
    }
}

/// [`Effect::MayPayAnyCounters`]: "[player] may pay any amount of [kind]", from 0 to all they
/// have (see CR 107.1c). The next instruction reads the number paid as [`Amount::ThatMany`], and
/// paying more than 0 sets [`crate::Condition::Did`].
pub const fn may_pay_any_counters(player: Players, kind: CounterKind) -> Effect {
    Effect::MayPayAnyCounters { player, kind }
}

/// "Decline or spend at least one of these counters, carrying the amount actually paid": "[player]
/// may pay one or more [kind]. If you do, ...". Choosing 0 declines, so this is
/// [`may_pay_any_counters`] followed by an [`Effect::If`] on [`crate::Condition::Did`], which holds
/// only of a payment of 1 or more. The number stays readable as [`PaidAmount::CountersPaid`] whatever
/// instructions follow ([CR 107.14]): "To pay {E}, a player removes one energy counter from
/// themselves." Localized Destruction.
///
/// [CR 107.14]: https://yawgatog.com/resources/magic-rules/#R10714
pub const fn may_pay_positive_counters(player: Players, kind: CounterKind) -> Effect {
    may_pay_any_counters(player, kind)
}

/// [`Effect::MayPayAnyLife`]: "[player] may pay any amount of life", from 0 to their life
/// total ([CR 119.4](https://yawgatog.com/resources/magic-rules/#R1194)): "the player may do so
/// only if their life total is greater than or equal to the amount of the payment". The next
/// instruction reads the amount paid as [`Amount::ThatMany`], and paying more than 0 sets
/// [`crate::Condition::Did`]. Necrodominance.
pub const fn may_pay_any_life(player: Players) -> Effect {
    Effect::MayPayAnyLife { player }
}

/// [`Effect::MayPay`]: "[player] may pay [cost]" as it resolves (see CR 118.12, CR 118.3 and
/// CR 608.2g): mana, life (Arrogant Poet), mana and life, a player's counters (Guide of
/// Souls), cards exiled from their graveyard, or permanents tapped (Rent Is Due) or
/// sacrificed, all or none. Only a player able to pay is asked. A payment sets
/// [`crate::Condition::Did`], so follow it with [`super::if_then`] on [`super::if_you_do`] for
/// "if you do", or [`super::reflexive`] on it for "when you do". An {X} is chosen as it is
/// paid (see CR 107.3f), then read as [`Amount::X`] by the rest of the effect, or as
/// [`Amount::ThatMany`] by the next instruction. A reflexive ability must carry it.
pub const fn may_pay(player: Players, cost: crate::ManaCost) -> Effect {
    Effect::MayPay {
        player,
        cost: crate::Cost::mana(cost),
    }
}

/// [`Effect::MayPay`] of any cost the load check accepts: "[player] may pay 2 life", "[player]
/// may pay {E}{E}{E}" or "[player] may pay {2} and 2 life". Follow it with [`super::if_then`] on
/// [`super::if_you_do`] for "if you do", or [`super::reflexive`] on it for "when you do".
pub const fn may_pay_cost(player: Players, cost: crate::Cost) -> Effect {
    Effect::MayPay { player, cost }
}

/// [`CounterEffect::AddCounterOfChoice`]: "put a [kind], [kind], or [kind] counter on [objects]", one
/// counter of the kind its controller chooses as the ability resolves.
pub const fn add_counter_of_choice(objects: Objects, kinds: &'static [CounterKind]) -> Effect {
    Effect::Counters(CounterEffect::AddCounterOfChoice { objects, kinds })
}

/// [`crate::CounterChoice::AddCountersOfChoice`]: "put your choice of [a +1/+1 counter or two
/// charge counters] on [objects]", choosing one `(kind, count)` pair as the ability resolves.
pub const fn add_counters_of_choice(
    objects: Objects,
    options: &'static [(CounterKind, u8)],
) -> Effect {
    Effect::Choice(crate::ChoiceEffect::Counters(
        crate::CounterChoice::AddCountersOfChoice { objects, options },
    ))
}

/// [`crate::CounterChoice::PutEachKindAmong`]: "for each kind of counter among [permanents], put a
/// counter of that kind on either of [permanents]". The kinds are those that any of `among` has as
/// the instruction runs, each once however many permanents have it. The ability's controller
/// chooses one of `onto` for each kind ([CR 608.2d]), with nothing to ask where `onto` is one
/// permanent, and then all of the counters are put at the same time. Exotic Pets.
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
pub const fn put_each_kind_among(among: Objects, onto: Objects) -> Effect {
    Effect::Choice(crate::ChoiceEffect::Counters(
        crate::CounterChoice::PutEachKindAmong { among, onto },
    ))
}

/// "Choose a counter on [permanent]. Put an additional counter of that kind on that
/// permanent.": [`CounterEffect::AddCounterOfChoice`] that offers the kinds already on it, asked only
/// where it has more than one. A permanent with no counter gets none.
pub const fn add_counter_of_a_kind_on(objects: Objects) -> Effect {
    Effect::Counters(CounterEffect::AddCounterOfChoice {
        objects,
        kinds: &[],
    })
}

/// [`crate::CounterChoice::AddEachCounterKind`]: "for each kind of counter on [permanent or
/// player], give that permanent or player another counter of that kind". Gives one additional
/// counter per existing kind without raising a proliferate event. Skyship Plunderer and Maulfist
/// Revolutionary.
pub const fn add_each_counter_kind(to: Recipients) -> Effect {
    Effect::Choice(crate::ChoiceEffect::Counters(
        crate::CounterChoice::AddEachCounterKind { to },
    ))
}

/// [`crate::CounterChoice::MoveAnyNumber`]: "move any number of [kind] counters from [from] onto
/// [to]". The controller chooses a quantity from zero through the number available on resolution
/// ([CR 608.2d]), and moves only that kind together ([CR 122.5]). Scrounging Bandar.
///
/// [CR 122.5]: https://yawgatog.com/resources/magic-rules/#R1225
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
pub const fn move_any_number_counters(from: Objects, to: Objects, kind: CounterKind) -> Effect {
    Effect::Choice(crate::ChoiceEffect::Counters(
        crate::CounterChoice::MoveAnyNumber {
            from,
            to,
            kind: Some(kind),
        },
    ))
}

/// [`crate::CounterChoice::MoveAnyNumber`] of counters of every kind: "move any number of counters
/// from [from] onto [to]", none and a mix of kinds included ([CR 122.5]). Resourceful Defense.
///
/// [CR 122.5]: https://yawgatog.com/resources/magic-rules/#R1225
pub const fn move_any_number_of_counters(from: Objects, to: Objects) -> Effect {
    Effect::Choice(crate::ChoiceEffect::Counters(
        crate::CounterChoice::MoveAnyNumber {
            from,
            to,
            kind: None,
        },
    ))
}

/// [`crate::CounterChoice::MoveCountersAmong`]: "Move any number of [kind] counters from [from]
/// onto [to]".
pub const fn move_counters_among(from: Objects, to: Objects, kind: CounterKind) -> Effect {
    Effect::Choice(crate::ChoiceEffect::Counters(
        crate::CounterChoice::MoveCountersAmong { from, to, kind },
    ))
}

/// [`crate::CounterChoice::RepeatPlacedCounters`]: "they put the same number and kind of counters
/// on [objects]", in an ability that triggers on a player putting "one or more counters on a
/// creature they control" ([`crate::Trigger::is_on_putters_own`]).
pub const fn repeat_placed_counters(objects: Objects) -> Effect {
    Effect::Choice(crate::ChoiceEffect::Counters(
        crate::CounterChoice::RepeatPlacedCounters(objects),
    ))
}

/// [`crate::ChoiceEffect::ChooseForManaValue`]: the choice that "X is the mana value of [one of
/// these objects]" asks for. Follow it with [`super::with_saved_count`] of the mana value of
/// [`Objects::Those`], so that X stays the same through every instruction that reads it.
pub const fn choose_for_mana_value(among: Objects) -> Effect {
    Effect::Choice(crate::ChoiceEffect::ChooseForManaValue(among))
}

/// [`crate::KeywordEffect::MoveCounters`], to be put in an [`Effect::Keyword`]: "Move X [kind] counters from [from] onto [to]" in a reflexive ability, where X is what was
/// paid: the number that [`super::reflexive_carrying`] carries out of a
/// [`may_pay`] of a cost with {X} in it ([CR 603.12]). Tester of the Tangential.
///
/// [CR 603.12]: https://yawgatog.com/resources/magic-rules/#R60312
pub const fn move_paid_counters(
    from: Objects,
    to: Objects,
    kind: CounterKind,
) -> crate::KeywordEffect {
    crate::KeywordEffect::MoveCounters {
        from,
        to,
        kind,
        count: Amount::Carried,
    }
}

/// [`crate::CounterChoice::DuplicateCounterKind`]: "Choose a counter on [to]. Give that permanent
/// or player another counter of that kind."
pub const fn duplicate_counter_kind(to: Recipients) -> Effect {
    Effect::Choice(crate::ChoiceEffect::Counters(
        crate::CounterChoice::DuplicateCounterKind { to },
    ))
}

/// [`crate::CounterChoice::AddOrRemoveCounterKind`]: "Choose a counter on [to]. Remove that counter
/// from that permanent or card or put another of those counters on it."
pub const fn add_or_remove_counter_kind(to: Recipients) -> Effect {
    Effect::Choice(crate::ChoiceEffect::Counters(
        crate::CounterChoice::AddOrRemoveCounterKind { to },
    ))
}

/// "Time travel." You may put or remove one time counter on each permanent you control with one
/// and each suspended card you own ([`crate::CounterChoice::TimeTravel`]).
pub const fn time_travel() -> Effect {
    Effect::Choice(crate::ChoiceEffect::Counters(
        crate::CounterChoice::TimeTravel(Players::You),
    ))
}

/// [`crate::CounterChoice::MoveChosenCounters`]: "move a counter from [from] onto [to]".
pub const fn move_a_chosen_counter(from: Objects, to: Objects) -> Effect {
    move_chosen_counters(from, to, true)
}

/// [`crate::CounterChoice::MoveChosenCounters`]: "move any number of counters from among
/// [from] onto [to]".
pub const fn move_any_number_of_chosen_counters(from: Objects, to: Objects) -> Effect {
    move_chosen_counters(from, to, false)
}

const fn move_chosen_counters(from: Objects, to: Objects, one: bool) -> Effect {
    Effect::Choice(crate::ChoiceEffect::Counters(
        crate::CounterChoice::MoveChosenCounters { from, to, one },
    ))
}

/// [`crate::CounterChoice::SpreadChosenKind`]: "choose a counter on [from]. Put a counter of
/// that kind on [to] if it doesn't have a counter of that kind on it".
pub const fn put_chosen_kind_if_absent(from: Objects, to: Objects) -> Effect {
    spread_chosen_kind(from, to, true)
}

/// [`crate::CounterChoice::SpreadChosenKind`]: "choose a kind of counter on [from]. Put a
/// counter of that kind on each other [to]".
pub const fn put_chosen_kind_on_others(from: Objects, to: Objects) -> Effect {
    spread_chosen_kind(from, to, false)
}

const fn spread_chosen_kind(from: Objects, to: Objects, absent_only: bool) -> Effect {
    Effect::Choice(crate::ChoiceEffect::Counters(
        crate::CounterChoice::SpreadChosenKind {
            from,
            to,
            absent_only,
        },
    ))
}

/// [`crate::CounterChoice::SubstituteEachKind`]: "for each kind of counter on [among], you may
/// put your choice of [an `instead` counter] or a counter of that kind on [onto]".
pub const fn may_put_each_kind_or(among: Objects, onto: Objects, instead: CounterKind) -> Effect {
    Effect::Choice(crate::ChoiceEffect::Counters(
        crate::CounterChoice::SubstituteEachKind {
            among,
            onto,
            instead,
        },
    ))
}
