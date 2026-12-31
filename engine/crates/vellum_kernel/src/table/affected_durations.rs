//! What keeps a card's effect going where it is about the permanent the effect is on, found once for
//! the game's table: the kind of counter of "for as long as that land has a blight counter on it"
//! ([`Duration::WhileAffectedHas`]), or the filter of "for as long as that creature is enchanted"
//! ([`Duration::WhileAffectedMatches`]). The types of a spell that ends an effect of "until a player
//! casts a creature spell" ([`Duration::UntilPlayerCasts`]) are found the same way, and so is the number
//! of "until any player rolls a 1" ([`Duration::EndOfTurnOrRolled`]).
//!
//! Implements: none. Reads card definitions.

use super::capability::{Capabilities, Capability};
use crate::ids::CardId;
use vellum_card::{CardDef, CounterKind, Duration, Effect, Filter, Types};

/// What the permanent an effect is on must have or be for the effect to go on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Keeps {
    Counter(CounterKind),
    Filter(&'static Filter),
    /// Until a player casts a spell of one of these types ([`Duration::UntilPlayerCasts`]).
    NoCastOf(Types),
    /// Until a player rolls this number ([`Duration::EndOfTurnOrRolled`]).
    NoRollOf(u8),
}

/// What a game needs for an effect that ends as something is noted: one that lasts until a card is
/// cast from exile, or a control-changing effect whose duration can end in the middle of a turn.
/// Only the layer results show that a permanent went back to another player as such an effect
/// ended.
pub(super) fn noted(duration: Duration, changes_control: bool) -> Capabilities {
    Capabilities::when(
        changes_control
            && matches!(
                duration,
                Duration::WhileMonarch(_)
                    | Duration::WhileSource(_)
                    | Duration::WhileAttachedToIt(_)
                    | vellum_card::Duration::WhileTapped(_)
                    | Duration::WhileAffectedHas(_)
                    | Duration::WhileAffectedMatches(_)
                    | Duration::WhileSourceTappedAnd(_)
            ),
        Capability::StaticControl,
    ) | Capabilities::when(
        duration == Duration::UntilThisCardCastFromExile,
        Capability::UntilCastFromExile,
    ) | Capabilities::when(
        matches!(duration, Duration::UntilPlayerCasts(_)),
        Capability::UntilPlayerCasts,
    ) | Capabilities::when(
        matches!(duration, Duration::EndOfTurnOrRolled(_)),
        Capability::UntilDieRolled,
    ) | Capabilities::when(
        duration == Duration::WhileTopOfLibrary,
        Capability::FollowsTopCard,
    )
}

/// What keeps an effect of `def` going, if one lasts so.
///
/// # Panics
///
/// For a card that names two of one sort, which a stored effect could not tell apart.
fn kept_by(def: &CardDef) -> Vec<Keeps> {
    let found = std::cell::RefCell::new(Vec::new());
    for face in def.faces {
        for effect in
            (face.abilities.iter().chain(face.grants)).flat_map(vellum_card::Ability::data_effects)
        {
            effect.any(&|instruction| {
                let (Effect::Modify { duration, .. } | Effect::ChangeRule { duration, .. }) =
                    instruction
                else {
                    return false;
                };
                let keeps = if let Duration::WhileAffectedHas(kind) = duration {
                    Keeps::Counter(*kind)
                } else if let Duration::WhileAffectedMatches(filter)
                | Duration::WhileSourceTappedAnd(filter) = duration
                {
                    Keeps::Filter(filter)
                } else if let Duration::UntilPlayerCasts(Filter::Types(types)) = duration {
                    // The definition check refuses any other filter.
                    Keeps::NoCastOf(*types)
                } else if let Duration::EndOfTurnOrRolled(number) = duration {
                    Keeps::NoRollOf(*number)
                } else {
                    return false;
                };
                if !found.borrow().contains(&keeps) {
                    found.borrow_mut().push(keeps);
                }
                false
            });
        }
    }
    let found = found.into_inner();
    let counters = (found.iter()).filter(|keeps| matches!(keeps, Keeps::Counter(_)));
    assert!(
        counters.count() <= 1,
        "{}: its effects last while a permanent has counters of more than one kind",
        def.name
    );
    let filters = (found.iter()).filter(|keeps| matches!(keeps, Keeps::Filter(_)));
    assert!(
        filters.count() <= 1,
        "{}: its effects last while a permanent passes more than one filter",
        def.name
    );
    let casts = (found.iter()).filter(|keeps| matches!(keeps, Keeps::NoCastOf(_)));
    assert!(
        casts.count() <= 1,
        "{}: its effects last until a player casts spells of more than one sort",
        def.name
    );
    let rolls = (found.iter()).filter(|keeps| matches!(keeps, Keeps::NoRollOf(_)));
    assert!(
        rolls.count() <= 1,
        "{}: its effects last until a player rolls more than one number",
        def.name
    );
    found
}

/// What keeps an effect of each card of `defs` going, by its game index.
pub(super) fn of(defs: &[&CardDef]) -> Vec<(usize, Keeps)> {
    (defs.iter().enumerate())
        .flat_map(|(at, def)| kept_by(def).into_iter().map(move |keeps| (at, keeps)))
        .collect()
}

impl super::GameTable {
    /// The kind of counter that keeps an effect of `card` going, "for as long as [it] has a
    /// [kind] counter on it" ([`crate::store::Duration::WhileCounter`]). A card names one kind at
    /// most, so the effect need not say which.
    pub fn kept_by_counter(&self, card: impl CardId) -> Option<CounterKind> {
        self.kept_by.iter().find_map(|&(at, keeps)| match keeps {
            Keeps::Counter(kind) if at == card.index() => Some(kind),
            Keeps::Counter(_) | Keeps::Filter(_) | Keeps::NoCastOf(_) | Keeps::NoRollOf(_) => None,
        })
    }

    /// The filter that a permanent must pass for an effect of `card` on it to go on, "for as long
    /// as that creature is enchanted" ([`crate::store::Duration::WhileMatches`]). A card names one
    /// such filter at most.
    pub fn kept_by_filter(&self, card: impl CardId) -> Option<&'static Filter> {
        self.kept_by.iter().find_map(|&(at, keeps)| match keeps {
            Keeps::Filter(filter) if at == card.index() => Some(filter),
            Keeps::Counter(_) | Keeps::Filter(_) | Keeps::NoCastOf(_) | Keeps::NoRollOf(_) => None,
        })
    }

    /// The card types of which a spell, as a player casts it, ends an effect of `card` that lasts
    /// "until a player casts a creature spell" ([`crate::store::Duration::UntilPlayerCasts`]). A
    /// card names one sort of spell at most.
    pub fn cast_that_ends(&self, card: impl CardId) -> Option<Types> {
        self.kept_by.iter().find_map(|&(at, keeps)| match keeps {
            Keeps::NoCastOf(types) if at == card.index() => Some(types),
            Keeps::Counter(_) | Keeps::Filter(_) | Keeps::NoCastOf(_) | Keeps::NoRollOf(_) => None,
        })
    }
    /// The number that, as a player rolls it, ends an effect of `card` that lasts "until any player
    /// rolls a 1" ([`crate::store::Duration::EndOfTurnOrRolled`]). A card names one number at most.
    pub fn roll_that_ends(&self, card: impl CardId) -> Option<u8> {
        self.kept_by.iter().find_map(|&(at, keeps)| match keeps {
            Keeps::NoRollOf(number) if at == card.index() => Some(number),
            Keeps::Counter(_) | Keeps::Filter(_) | Keeps::NoCastOf(_) | Keeps::NoRollOf(_) => None,
        })
    }
}
