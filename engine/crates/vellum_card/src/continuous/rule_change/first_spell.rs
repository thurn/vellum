//! The keywords that a rule gives only the first matching spell a player casts each turn.

use super::{Governed, RuleChange, When};
use crate::characteristics::Keywords;
use crate::effect::Players;
use crate::filter::Filter;

/// What [`Governed::GrantFirstCastKeyword`] gives a spell.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FirstKeyword {
    /// Delve, convoke or improvise, as [`Governed::GrantPayment`] gives.
    Payment(Keywords),
    /// Casualty with this number, as [`Governed::GrantCasualty`] gives.
    Casualty(u8),
    /// Assist ([`crate::CastingOption::Assist`]).
    Assist,
}

impl Governed {
    /// The spells this gives a keyword that pays with objects, and the keyword: convoke, delve or
    /// improvise, given to every matching spell or to the first of each turn.
    pub const fn given_payment(&self) -> Option<(Filter, Keywords)> {
        if let Governed::GrantPayment { spells, keyword }
        | Governed::GrantFirstCastKeyword {
            spells,
            keyword: FirstKeyword::Payment(keyword),
        } = *self
        {
            Some((spells, keyword))
        } else {
            None
        }
    }

    /// The spells this gives casualty, and its number, whether it is given to every matching spell
    /// or to the first of each turn.
    pub const fn given_casualty(&self) -> Option<(Filter, u8)> {
        if let Governed::GrantCasualty { spells, minimum }
        | Governed::GrantFirstCastKeyword {
            spells,
            keyword: FirstKeyword::Casualty(minimum),
        } = *self
        {
            Some((spells, minimum))
        } else {
            None
        }
    }

    /// The spells to the first of which each turn this gives assist.
    pub const fn given_assist(&self) -> Option<Filter> {
        if let Governed::GrantFirstCastKeyword {
            spells,
            keyword: FirstKeyword::Assist,
        } = *self
        {
            Some(spells)
        } else {
            None
        }
    }

    /// The spells of which this gives only the first that a player casts each turn something.
    pub const fn first_cast_of(&self) -> Option<Filter> {
        if let Governed::GrantFirstCastAbility { spells, .. }
        | Governed::GrantFirstCastKeyword { spells, .. } = *self
        {
            Some(spells)
        } else {
            None
        }
    }
}

impl RuleChange {
    /// "The first [spell] you cast each turn has [convoke, delve or improvise]"
    /// ([`Governed::GrantFirstCastKeyword`]), as "The first historic spell you cast each turn has
    /// convoke."
    pub const fn first_spell_pays_with(spells: Filter, keyword: Keywords) -> RuleChange {
        first_spell_has(spells, FirstKeyword::Payment(keyword))
    }

    /// "The first [spell] you cast each turn has casualty [minimum]"
    /// ([`Governed::GrantFirstCastKeyword`]), as "The first nonlegendary artifact spell you cast
    /// each turn has casualty 2."
    pub const fn first_spell_has_casualty(spells: Filter, minimum: u8) -> RuleChange {
        first_spell_has(spells, FirstKeyword::Casualty(minimum))
    }

    /// "The first [spell] you cast each turn has assist" ([`Governed::GrantFirstCastKeyword`]). With
    /// [`crate::Ability::only_if`] of [`crate::Condition::TurnOf`] you, "The first spell you cast during
    /// each of your turns has assist." Yume, Chronicler of Valor.
    pub const fn first_spell_has_assist(spells: Filter) -> RuleChange {
        first_spell_has(spells, FirstKeyword::Assist)
    }
}

const fn first_spell_has(spells: Filter, keyword: FirstKeyword) -> RuleChange {
    RuleChange {
        players: Players::You,
        what: Governed::GrantFirstCastKeyword { spells, keyword },
        when: When::AsUsual,
    }
}
