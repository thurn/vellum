//! Builders for what a resolved effect does this turn to the damage that some source would deal: it is
//! prevented, multiplied, made one amount, or dealt to that source's controller or to a target.

use super::{prevent_all_damage_from, prevent_damage};
use crate::continuous::{DamageMatch, Duration, Rewrite};
use crate::counter::CounterKind;
use crate::effect::{Effect, Objects, Players, PreventSide, Prevention, Recipients};
use crate::filter::Filter;
use crate::index::SpecIx;

/// "The next time an instant or sorcery spell would deal damage to you this turn, that spell deals
/// that damage to its controller instead" ([`Rewrite::RedirectNextToController`]), as Aegis of Honor
/// says. No spell is chosen or targeted: the next one that would deal you damage uses it up. An
/// ability of an instant or sorcery card is no spell. It is no prevention, so damage that can't be
/// prevented is dealt to the controller too. Damage from your own spell stays yours.
pub const fn redirect_next_spell_to_its_controller() -> Effect {
    const SPELL_TO_YOU: &DamageMatch = &DamageMatch {
        source: Filter::All(&[
            crate::phrases::instant_or_sorcery(),
            Filter::InZone(crate::Zone::Stack),
        ]),
        to: Some(Recipients::Players(Players::You)),
        combat: None,
    };
    Effect::ReplaceDamage {
        matching: SPELL_TO_YOU,
        rewrite: Rewrite::RedirectNextToController {
            choose_source: false,
        },
        duration: Duration::EndOfTurn,
    }
}

/// "The next time a source of your choice would deal damage this turn, that damage is dealt to that
/// source's controller instead" ([`Rewrite::RedirectNextToController`]), as Reflect Damage says: all the
/// damage that the source deals at one time, to however many recipients. The source is chosen as the
/// effect begins (see CR 609.7a). It is no prevention, and the same source deals the damage.
pub const fn redirect_next_from_chosen_source_to_its_controller() -> Effect {
    Effect::ReplaceDamage {
        matching: &DamageMatch::ANY,
        rewrite: Rewrite::RedirectNextToController {
            choose_source: true,
        },
        duration: Duration::EndOfTurn,
    }
}

/// Damage from any source to you.
const TO_YOU: &DamageMatch = &DamageMatch {
    source: Filter::Any,
    to: Some(Recipients::Players(Players::You)),
    combat: None,
};

/// "The next time a source of your choice would deal damage to you this turn, instead that source deals
/// that much damage to you and [this] deals that much damage to that source's controller"
/// ([`Rewrite::AlsoDealtToController`]), as Eye for an Eye says.
pub const fn next_damage_to_you_also_to_its_controller() -> Effect {
    Effect::ReplaceDamage {
        matching: TO_YOU,
        rewrite: Rewrite::AlsoDealtToController,
        duration: Duration::EndOfTurn,
    }
}

/// "For each 1 damage that would be dealt to you [until your next upkeep], you remove [an echo] counter
/// from this permanent instead" ([`Rewrite::RemoveCountersInstead`]), as Soul Echo says. "You" is the
/// controller of the ability that starts it, also where another player decides whether it starts.
pub const fn remove_counters_instead_of_damage_to_you(
    kind: CounterKind,
    duration: Duration,
) -> Effect {
    Effect::ReplaceDamage {
        matching: TO_YOU,
        rewrite: Rewrite::RemoveCountersInstead(kind),
        duration,
    }
}

/// "If a creature would deal combat damage to a creature this turn, it deals double that damage to that
/// creature instead" ([`Rewrite::Multiply`]), as Blind Fury says: also of creatures that arrive later
/// this turn, since the effect changes no object (see CR 611.2c).
pub const fn multiply_combat_damage_between_creatures(times: u8) -> Effect {
    const CREATURE: Filter = Filter::Types(crate::Types::CREATURE);
    Effect::ReplaceDamage {
        matching: &DamageMatch {
            source: CREATURE,
            to: Some(Recipients::Permanents(Objects::All {
                zone: crate::Zone::Battlefield,
                filter: CREATURE,
            })),
            combat: Some(true),
        },
        rewrite: Rewrite::Multiply(times),
        duration: Duration::EndOfTurn,
    }
}

/// "If any source would deal 1 or more damage to a permanent or player this turn, it deals [n] damage
/// to that permanent or player instead" ([`Rewrite::SetDamage`]), as Equal Treatment says.
pub const fn set_all_damage(n: u8) -> Effect {
    Effect::ReplaceDamage {
        matching: &DamageMatch::ANY,
        rewrite: Rewrite::SetDamage(n),
        duration: Duration::EndOfTurn,
    }
}

/// "The next time [creature] would deal combat damage this turn, it deals [double] that damage
/// instead" ([`Rewrite::MultiplyNext`]), as Impulsive Maneuvers says. Combat damage that the creature
/// deals to several recipients is dealt at one time (see CR 510.2), so all of it is multiplied.
pub const fn multiply_next_combat_damage(creature: Objects, times: u8) -> Effect {
    Effect::ReplaceDamage {
        matching: &DamageMatch {
            combat: Some(true),
            ..DamageMatch::ANY
        },
        rewrite: Rewrite::MultiplyNext {
            times,
            by: creature,
        },
        duration: Duration::EndOfTurn,
    }
}

/// "The next time [creature] would deal combat damage this turn, prevent that damage", as Impulsive
/// Maneuvers says: all of it, to however many recipients.
pub const fn prevent_next_combat_damage_by(creature: Objects) -> Effect {
    prevent_damage(
        Recipients::Permanents(creature),
        Prevention::NextTime,
        None,
        PreventSide::By,
        true,
    )
}

/// "The next time that source would deal damage this turn, it deals [double] that damage instead"
/// ([`Rewrite::MultiplyNext`]), of the source that [`crate::ChoiceEffect::ChooseSource`] chose, combat
/// damage or not. All that it deals at one time is multiplied. Desperate Gambit.
pub const fn multiply_next_damage_by_that_source(times: u8) -> Effect {
    Effect::ReplaceDamage {
        matching: &DamageMatch::ANY,
        rewrite: Rewrite::MultiplyNext {
            times,
            by: Objects::Those,
        },
        duration: Duration::EndOfTurn,
    }
}

/// "The next time it would deal damage this turn, prevent that damage", of the source that
/// [`crate::ChoiceEffect::ChooseSource`] chose, combat damage or not. Desperate Gambit.
pub const fn prevent_next_damage_by_that_source() -> Effect {
    prevent_next_damage_by_chosen_source(&Filter::OneOf(&Objects::Those))
}

/// [`crate::ChoiceEffect::ChooseSource`]: "choose [a source `among` accepts]", which the rest of the
/// effect calls "that source".
pub const fn choose_damage_source(among: &'static Filter) -> Effect {
    Effect::Choice(crate::ChoiceEffect::ChooseSource(among))
}

/// "The next time a [filter] source of your choice would deal damage this turn, prevent that damage",
/// as Pilgrim of Justice says of a red source. The source is chosen as this resolves and is no
/// target. All that it deals at one time is prevented, whoever and whatever it would be dealt to.
/// [`prevent_next_damage_from_chosen_source`] protects players alone.
pub const fn prevent_next_damage_by_chosen_source(filter: &'static Filter) -> Effect {
    prevent_damage(
        EVERYTHING,
        Prevention::NextTime,
        Some(filter),
        PreventSide::To,
        false,
    )
}

/// "Prevent all damage that [sources] would deal this turn" to anything
/// ([`prevent_all_damage_from`]). With [`Filter::Chosen`] of a color it is "that sources of the color
/// of your choice would deal", as Prismatic Strands says.
pub const fn prevent_all_damage_by_sources(sources: &'static Filter) -> Effect {
    prevent_all_damage_from(sources, EVERYTHING)
}

/// Every player and every permanent ([`Recipients::are_everything`]).
const EVERYTHING: Recipients = Recipients::Both(
    Players::EachPlayer,
    Objects::InZoneOf {
        zone: crate::Zone::Battlefield,
        players: &Players::EachPlayer,
        filter: Filter::Any,
    },
);

/// "The next [amount] damage that would be dealt to target creature this turn is dealt to another
/// target creature instead" ([`Rewrite::RedirectNext`]), as Carom says: damage from any source,
/// combat or not, that would be dealt to the first target is dealt to the second. It prevents
/// nothing. Declare the second target with [`crate::TargetSpec::distinct`].
pub const fn redirect_next_between_targets(amount: u8) -> Effect {
    const TO_FIRST: &DamageMatch = &DamageMatch {
        source: Filter::Any,
        to: Some(Recipients::Permanents(Objects::Target(SpecIx::new(0)))),
        combat: None,
    };
    Effect::ReplaceDamage {
        matching: TO_FIRST,
        rewrite: Rewrite::RedirectNext {
            amount: crate::RedirectedAmount::Fixed(amount),
            to: Recipients::Permanents(Objects::Target(SpecIx::new(1))),
            choose_source: false,
        },
        duration: Duration::EndOfTurn,
    }
}

/// "The next [amount] damage that would be dealt to target creature this turn is dealt to this
/// creature instead" ([`Rewrite::RedirectNext`]), as Daughter of Autumn says: damage from any source,
/// combat or not, that would be dealt to the first target. It prevents nothing.
pub const fn redirect_next_from_target_to_this(amount: crate::RedirectedAmount) -> Effect {
    const TO_TARGET: &DamageMatch = &DamageMatch {
        source: Filter::Any,
        to: Some(Recipients::Permanents(Objects::Target(SpecIx::new(0)))),
        combat: None,
    };
    next_to_this(TO_TARGET, amount)
}

/// [`redirect_next_from_target_to_this`] of a target that may be a player: "The next [amount] damage
/// that would be dealt to target creature, planeswalker, or player this turn is dealt to this
/// creature instead." Martyrdom.
pub const fn redirect_next_from_any_target_to_this(amount: crate::RedirectedAmount) -> Effect {
    const TO_TARGET: &DamageMatch = &DamageMatch {
        source: Filter::Any,
        to: Some(Recipients::target(SpecIx::new(0))),
        combat: None,
    };
    next_to_this(TO_TARGET, amount)
}

const fn next_to_this(matching: &'static DamageMatch, amount: crate::RedirectedAmount) -> Effect {
    Effect::ReplaceDamage {
        matching,
        rewrite: Rewrite::RedirectNext {
            amount,
            to: Recipients::Permanents(Objects::This),
            choose_source: false,
        },
        duration: Duration::EndOfTurn,
    }
}

/// "Until end of turn, if damage would be dealt to any creature, you may have that damage dealt to
/// you instead" ([`Rewrite::MayBeDealtToYou`]), as Blood of the Martyr says: creatures of every
/// player, also those that enter later. It prevents nothing.
pub const fn may_take_damage_to_creatures() -> Effect {
    const TO_CREATURES: &DamageMatch = &DamageMatch {
        source: Filter::Any,
        to: Some(Recipients::Permanents(Objects::All {
            zone: crate::Zone::Battlefield,
            filter: Filter::Types(crate::Types::CREATURE),
        })),
        combat: None,
    };
    Effect::ReplaceDamage {
        matching: TO_CREATURES,
        rewrite: Rewrite::MayBeDealtToYou,
        duration: Duration::EndOfTurn,
    }
}
