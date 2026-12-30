//! The next spell of some kind that a player casts may be cast as though it had flash
//! ([`NextSpellFlash`]) or without paying its mana cost ([`free_spells`]), or has storm
//! ([`storm_spells`]).

use super::Players;
use crate::continuous::{ChosenKind, Governed, RuleChange, When};
use crate::counter::CounterKind;
use crate::filter::Filter;

/// "The next [kind of] spell [player] casts this turn can be cast as though it had flash", with
/// what the same card says of that spell ([`crate::NextSpellEffect::NextSpellMayFlash`]).
///
/// It is a mark on the player until end of turn. The next spell they cast that the rule change
/// accepts takes the mark as it becomes cast, whether or not it needed the flash
/// ([CR 611.2f]): such effects "begin to apply at the time that player next puts an appropriate
/// spell on the stack". A spell of another kind leaves it. Several marks all go to one spell, and
/// each gives it a counter. A copy of a spell is not cast, so it takes no mark.
///
/// [CR 611.2f]: https://yawgatog.com/resources/magic-rules/#R6112f
#[derive(Clone, Copy, Debug)]
pub struct NextSpellFlash {
    /// Whose next spell it is.
    pub players: Players,
    /// The permission: [`Governed::CastSpells`] of the kind of spell for "you", any time an
    /// instant could be cast. [`When::AsUsual`] gives no permission and only names the kind of
    /// spell: "The next creature spell you cast this turn can't be countered." (Insist).
    pub flash: &'static RuleChange,
    /// "That spell can't be countered."
    pub cant_be_countered: bool,
    /// "That creature enters with an additional [kind] counter on it."
    pub enters_with: Option<CounterKind>,
}

impl NextSpellFlash {
    /// Which spells it is about, if [`NextSpellFlash::flash`] is the permission it should be.
    pub const fn spells(&self) -> Option<&'static Filter> {
        if let RuleChange {
            players: Players::You,
            what: Governed::CastSpells(spells),
            when: When::AsInstant | When::AsUsual,
        } = self.flash
        {
            Some(spells)
        } else {
            None
        }
    }
}

/// The spells that `rule` lets "you" cast from any zone without paying their mana costs, if that is
/// all it says, as [`crate::NextSpellEffect::NextSpellFree`] needs.
pub const fn free_spells(rule: &'static RuleChange) -> Option<&'static Filter> {
    if let RuleChange {
        players: Players::You,
        what:
            Governed::AlternativeCost {
                spells,
                from: None,
                cost: None,
                parts: [],
                nth: None,
                own_turn: false,
                once_each_turn: false,
            },
        when: When::AsUsual,
    } = rule
    {
        Some(spells)
    } else {
        None
    }
}

/// Whether `rule`, which a [`crate::NextSpellEffect::NextSpellFree`] has, is about spells "of the chosen
/// type": the card type that the permanent with the ability chose
/// ([`crate::ChosenKind::CardType`]). It starts the one of [`crate::NEXT_SPELL_OF_TYPE_FREE`] for
/// that type. Apex Observatory.
pub const fn names_chosen_card_type(rule: &'static RuleChange) -> bool {
    matches!(
        free_spells(rule),
        Some(Filter::Chosen(ChosenKind::CardType))
    )
}

/// "The next [kind of] spell [player] casts this turn has storm"
/// ([`crate::NextSpellEffect::NextSpellHasStorm`]): the spells that `rule` names, if it is the mark
/// that needs, [`Governed::CastSpells`] of them for "you" with [`When::AsUsual`], which permits
/// nothing.
///
/// Until end of turn, or until such a spell becomes cast, the player is under the mark. The spell
/// takes every such mark at once, since each was about their next spell ([CR 611.2f]), and has one
/// instance of storm for each ([CR 702.40b]): "If a spell has multiple instances of storm, each
/// triggers separately." The ability is the spell's, so it goes on whatever becomes of the source
/// of the mark or of the spell. A spell of another kind leaves the mark, and a copy that is put on
/// the stack is not cast, so it takes none. Storm, Force of Nature.
///
/// [CR 611.2f]: https://yawgatog.com/resources/magic-rules/#R6112f
/// [CR 702.40b]: https://yawgatog.com/resources/magic-rules/#R70240b
pub const fn storm_spells(rule: &'static RuleChange) -> Option<&'static Filter> {
    if let RuleChange {
        players: Players::You,
        what: Governed::CastSpells(spells),
        when: When::AsUsual,
    } = rule
    {
        Some(spells)
    } else {
        None
    }
}
