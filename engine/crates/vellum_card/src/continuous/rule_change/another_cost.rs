//! The rule changes that give spells another cost: none ([`Governed::AlternativeCost`]), or a
//! keyword's ([`Governed::KeyedCost`]).

use crate::cost::CostKeyword;
use crate::effect::Players;
use crate::filter::Filter;
use crate::mana::ManaCost;

use super::{Governed, RuleChange, When};

impl RuleChange {
    /// "[Players] may cast [spells] from [zone] without paying their mana costs": the
    /// alternative cost of no mana a rule gives ([`Governed::AlternativeCost`]), as
    /// Omniscience's "You may cast spells from your hand without paying their mana costs."
    pub const fn cast_without_paying(
        players: Players,
        spells: Filter,
        from: Option<crate::ids::Zone>,
    ) -> RuleChange {
        RuleChange {
            players,
            what: Governed::AlternativeCost {
                spells,
                from,
                cost: ManaCost::NONE,
                nth: None,
                own_turn: false,
            },
            when: When::AsUsual,
        }
    }

    /// "The first [spell] each player casts during each of their turns may be cast without
    /// paying its mana cost", or the nth: [`RuleChange::cast_without_paying`] for only the `nth`
    /// spell that `spells` accepts, cast from any zone during its caster's own turn (Weftwalking).
    pub const fn nth_spell_without_paying(nth: u8, players: Players, spells: Filter) -> RuleChange {
        RuleChange {
            players,
            what: Governed::AlternativeCost {
                spells,
                from: None,
                cost: ManaCost::NONE,
                nth: Some(nth),
                own_turn: true,
            },
            when: When::AsUsual,
        }
    }

    /// Lets players cast matching spells as though they had flash when they use this
    /// rule's free alternative cost.
    pub const fn cast_without_paying_as_instant(
        players: Players,
        spells: Filter,
        from: Option<crate::ids::Zone>,
    ) -> RuleChange {
        RuleChange {
            when: When::AsInstant,
            ..Self::cast_without_paying(players, spells, from)
        }
    }

    /// "Each [spell] [players] cast has [keyword] [cost]" ([`Governed::KeyedCost`]), as
    /// "Each legendary spell you cast that's one or more colors has web-slinging {G}{W}{U}."
    pub const fn spells_have(
        players: Players,
        spells: Filter,
        keyword: CostKeyword,
        cost: ManaCost,
    ) -> RuleChange {
        RuleChange {
            players,
            what: Governed::KeyedCost {
                spells,
                keyword,
                cost,
            },
            when: When::AsUsual,
        }
    }
}
