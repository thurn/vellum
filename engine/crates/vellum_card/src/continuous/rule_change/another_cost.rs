//! The rule changes that give spells another cost: none ([`Governed::AlternativeCost`]), or a
//! keyword's ([`Governed::KeyedCost`], [`Governed::GrantWarp`]).

use crate::cost::{CostKeyword, GrantedKeyword, KeyedGrant};
use crate::effect::Players;
use crate::filter::Filter;
use crate::mana::ManaCost;

use super::{Governed, RuleChange, When};

impl Governed {
    /// The keyword and the cost that this gives spells or cards in a hand, if it gives one.
    pub const fn keyed_grant(&self) -> Option<KeyedGrant> {
        if let Governed::KeyedCost { keyword, cost, .. } = *self {
            Some(KeyedGrant {
                keyword: GrantedKeyword::Keyed(keyword),
                cost,
            })
        } else if let Governed::GrantWarp { cost, .. } = *self {
            Some(KeyedGrant {
                keyword: GrantedKeyword::Warp,
                cost,
            })
        } else {
            None
        }
    }

    /// What this asks for beside the other costs of a spell cast from a graveyard, where that is
    /// paid with objects: life is paid as the spell becomes cast, without choosing anything.
    pub const fn graveyard_grant(&self) -> Option<crate::GraveyardGrant> {
        if let Governed::CastFromGraveyard {
            spells,
            parts,
            enters_with,
        } = *self
            && !matches!(parts, [] | [crate::CostPart::Life(_)])
        {
            Some(crate::GraveyardGrant {
                spells,
                parts,
                enters_with,
            })
        } else {
            None
        }
    }
}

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

    /// "[Cards] in your hand have warp [cost]" ([`Governed::GrantWarp`]), as "Artifact cards and
    /// red creature cards in your hand have warp {2}{R}."
    pub const fn hand_has_warp(cards: Filter, cost: ManaCost) -> RuleChange {
        RuleChange {
            players: Players::You,
            what: Governed::GrantWarp { cards, cost },
            when: When::AsUsual,
        }
    }
}
