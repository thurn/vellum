//! Triggers on a player activating an ability: any ability, one of some permanents, or one with a
//! keyword, such as exhaust, boast or power-up ([`TriggerEvent::Acts`]).

use super::{Act, Acts};
use crate::effect::{Players, Recipients};
use crate::filter::Filter;
use crate::trigger::{Subject, Trigger, TriggerEvent};

impl Trigger {
    /// "Whenever [whose] activate an exhaust ability", mana abilities included: Adrenaline
    /// Jockey's and Rangers' Refueler's.
    pub const fn activates_exhaust(whose: Players) -> Trigger {
        Trigger::player_acts(whose, Acts::EXHAUSTS)
    }

    /// "Whenever [whose] activate an exhaust ability that isn't a mana ability": Pit Automaton's
    /// "When you next activate an exhaust ability that isn't a mana ability this turn, copy it",
    /// where "it" is [`crate::Objects::TriggeredOn`].
    pub const fn activates_exhaust_not_for_mana(whose: Players) -> Trigger {
        Trigger::player_acts(whose, Acts::of(Act::ActivatesExhaust))
    }

    /// "Whenever [whose] activate an ability that isn't a mana ability"
    /// ([`Act::ActivatesAbility`]): Locus of Enlightenment's "Whenever you activate an ability that
    /// isn't a mana ability, copy it", where "it" is [`crate::Objects::TriggeredOn`].
    pub const fn activates(whose: Players) -> Trigger {
        Trigger::player_acts(whose, Acts::of(Act::ActivatesAbility))
    }

    /// "Whenever [whose] activate an ability", a mana ability or not, of a trigger that only an
    /// ability with {X} in its activation cost satisfies ([`crate::Condition::ActivationCostHasX`]):
    /// Unbound Flourishing's "copy that ability", where "that ability" is
    /// [`crate::Objects::TriggeredOn`] ([`Act::ActivatesAbility`], [`Act::ActivatesManaWithX`]).
    pub const fn activates_with_x(whose: Players) -> Trigger {
        let acts = Acts::of(Act::ActivatesAbility).or(Acts::of(Act::ActivatesManaWithX));
        Trigger::player_acts(whose, acts)
    }

    /// "Whenever [whose] activate an ability of [a permanent `of` accepts] that isn't a mana
    /// ability" ([`Act::ActivatesAbility`]): Immolation Shaman's "of an artifact, creature, or
    /// land". Only an ability of a permanent counts, so none activated from a hand or a graveyard.
    pub const fn activates_ability_of(whose: Players, of: Filter) -> Trigger {
        let activates = TriggerEvent::Acts(Acts::of(Act::ActivatesAbility));
        Trigger::of(activates, Subject::A(of)).whose(whose)
    }

    /// "Whenever [whose] activate an ability of [a permanent `of` accepts] that isn't a mana
    /// ability, if one or more permanents were sacrificed to activate it"
    /// ([`Act::ActivatesBySacrifice`]): Ashnod the Uncaring's, where "that ability" is
    /// [`crate::Objects::TriggeredOn`].
    pub const fn activates_by_sacrifice(whose: Players, of: Filter) -> Trigger {
        let activates = TriggerEvent::Acts(Acts::of(Act::ActivatesBySacrifice));
        Trigger::of(activates, Subject::A(of)).whose(whose)
    }

    /// "Whenever [whose] activate an ability of [a permanent `of` accepts]", a mana ability or not
    /// ([`Act::ActivatesAbility`], [`Act::ActivatesMana`]): Sarkhan's Whelp's, of a Sarkhan
    /// planeswalker. A mana ability never uses the stack, so the effect can't name the ability.
    pub const fn activates_any_ability_of(whose: Players, of: Filter) -> Trigger {
        let acts = Acts::of(Act::ActivatesAbility).or(Acts::of(Act::ActivatesMana));
        Trigger::of(TriggerEvent::Acts(acts), Subject::A(of)).whose(whose)
    }

    /// "Whenever [whose] activate an ability of [a permanent `of` accepts] without {T} in its
    /// activation cost" ([`Act::ActivatesWithoutTap`]), a mana ability or not: Haunting Wind's "a
    /// player activates an artifact's ability without {T} in its activation cost", which
    /// [`Trigger::also`] joins to the artifact becoming tapped.
    pub const fn activates_without_tap_of(whose: Players, of: Filter) -> Trigger {
        let activates = TriggerEvent::Acts(Acts::of(Act::ActivatesWithoutTap));
        Trigger::of(activates, Subject::A(of)).whose(whose)
    }

    /// "Whenever [whose] activate a ninjutsu ability" ([`Act::ActivatesNinjutsu`]): Satoru
    /// Umezawa's.
    pub const fn activates_ninjutsu(whose: Players) -> Trigger {
        Trigger::player_acts(whose, Acts::of(Act::ActivatesNinjutsu))
    }

    /// "Whenever [whose] activate a boast ability" ([`Act::ActivatesBoast`]): Frenzied Raider's.
    pub const fn activates_boast(whose: Players) -> Trigger {
        Trigger::player_acts(whose, Acts::of(Act::ActivatesBoast))
    }

    /// "Whenever [whose] activate a power-up ability" ([`Act::ActivatesPowerUp`]): Marvel Boy,
    /// Noh-Varr's.
    pub const fn activates_power_up(whose: Players) -> Trigger {
        Trigger::player_acts(whose, Acts::of(Act::ActivatesPowerUp))
    }

    /// "Whenever you activate this creature's outlast ability" ([`Act::ActivatesOutlast`]), one it
    /// prints or one an effect gives it, and no other creature's: Herald of Anafenza's.
    pub const ACTIVATES_OWN_OUTLAST: Trigger = Trigger::of(
        TriggerEvent::Acts(Acts::of(Act::ActivatesOutlast)),
        Subject::This,
    )
    .whose(Players::You);

    /// "Whenever [whose] activate an eternalize or embalm ability" ([`Acts::GRAVEYARD_COPIES`]):
    /// Vizier of the Anointed's.
    pub const fn activates_eternalize_or_embalm(whose: Players) -> Trigger {
        Trigger::player_acts(whose, Acts::GRAVEYARD_COPIES)
    }

    /// "Whenever [whose] activate a loyalty ability of [a permanent `of` accepts]"
    /// ([`Act::ActivatesLoyalty`]): Keral Keep Disciples's, of a Chandra planeswalker.
    pub const fn activates_loyalty(whose: Players, of: Filter) -> Trigger {
        let activates = TriggerEvent::Acts(Acts::of(Act::ActivatesLoyalty));
        Trigger::of(activates, Subject::A(of)).whose(whose)
    }

    /// "Whenever [whose] activate an ability that targets [what]" ([`Act::ActivatesAbility`]):
    /// Ertha Jo, Frontier Mentor's "Whenever you activate an ability that targets a creature or
    /// player, copy that ability", where "that ability" is [`crate::Objects::TriggeredOn`]. An
    /// ability with several such targets triggers it once ([CR 115.9b]).
    ///
    /// [CR 115.9b]: https://yawgatog.com/resources/magic-rules/#R1159b
    pub const fn activates_targeting(whose: Players, what: &'static Recipients) -> Trigger {
        let aimed = Filter::Targets { what, only: false };
        let activates = TriggerEvent::Acts(Acts::of(Act::ActivatesAbility));
        Trigger::of(activates, Subject::A(aimed)).whose(whose)
    }

    /// "Whenever [whose] activate an ability that targets only [what]": as
    /// [`Trigger::activates_targeting`], but every target of the ability is that one object or
    /// player ([CR 115.9c]). Bill Potts joins it to a cast trigger with [`Trigger::also`], and the
    /// two events then share one "triggers only once each turn".
    ///
    /// [CR 115.9c]: https://yawgatog.com/resources/magic-rules/#R1159c
    pub const fn activates_targeting_only(whose: Players, what: &'static Recipients) -> Trigger {
        let aimed = Filter::Targets { what, only: true };
        let activates = TriggerEvent::Acts(Acts::of(Act::ActivatesAbility));
        Trigger::of(activates, Subject::A(aimed)).whose(whose)
    }
}
