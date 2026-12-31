//! The rule changes that give spells another cost: none or some mana
//! ([`Governed::AlternativeCost`]), a keyword's ([`Governed::KeyedCost`], [`Governed::GrantWarp`]),
//! emerge's ([`Governed::GrantEmerge`]), or evidence collected
//! ([`Governed::CollectEvidenceInstead`]). And the terms of those that let spells be cast from a
//! graveyard ([`GraveyardCasts`]).

use crate::cost::{CostKeyword, CostPart, GrantedKeyword, KeyedGrant};
use crate::effect::Players;
use crate::filter::Filter;
use crate::mana::ManaCost;

use super::{Governed, RuleChange, When};

/// What a permission to cast spells from a graveyard says of them
/// ([`Governed::CastFromGraveyard`], [`Governed::CastOnceFromGraveyard`],
/// [`Governed::CastFromAnyGraveyard`]).
#[allow(
    clippy::struct_excessive_bools,
    reason = "five independent graveyard-casting flags"
)]
#[derive(Clone, Copy, Debug)]
pub struct GraveyardCasts {
    /// The spells it allows.
    pub spells: Filter,
    /// What each costs beside its other costs.
    pub parts: &'static [crate::CostPart],
    /// The counter the permanent such a spell becomes enters with.
    pub enters_with: Option<crate::CounterKind>,
    /// What such a spell, and the permanent it becomes, is changed to.
    pub changed: &'static [crate::Modification],
    /// Whether it is for one spell, which uses it up.
    pub once: bool,
    /// Whether it allows casting from any player's graveyard rather than only the caster's.
    pub any_graveyard: bool,
    /// Whether a spell cast this way is exiled instead of going to a graveyard.
    pub exiled_instead: bool,
    /// Whether a spell cast this way pays life equal to its mana value instead of its mana cost.
    pub pay_life: bool,
    /// Whether only the top card of the caster's graveyard may be cast.
    pub top_only: bool,
}

impl Governed {
    /// The terms of a permission to cast spells from a graveyard, if this is one.
    pub const fn graveyard_casts(&self) -> Option<GraveyardCasts> {
        if let Governed::CastFromGraveyard {
            spells,
            parts,
            enters_with,
        } = *self
        {
            Some(GraveyardCasts {
                spells,
                parts,
                enters_with,
                changed: &[],
                once: false,
                any_graveyard: false,
                exiled_instead: false,
                pay_life: false,
                top_only: false,
            })
        } else if let Governed::CastOnceFromGraveyard {
            spells,
            enters_with,
            changed,
        } = *self
        {
            Some(GraveyardCasts {
                spells,
                parts: &[],
                enters_with,
                changed,
                once: true,
                any_graveyard: false,
                exiled_instead: false,
                pay_life: false,
                top_only: false,
            })
        } else if let Governed::CastFromOwnGraveyardExiling(spells)
        | Governed::CastTopOfOwnGraveyardExiling(spells) = *self
        {
            Some(GraveyardCasts {
                spells,
                parts: &[],
                enters_with: None,
                changed: &[],
                once: false,
                any_graveyard: false,
                exiled_instead: true,
                pay_life: false,
                top_only: matches!(self, Governed::CastTopOfOwnGraveyardExiling(_)),
            })
        } else if let Governed::CastFromGraveyardForLife(spells) = *self {
            Some(GraveyardCasts {
                spells,
                parts: &[],
                enters_with: None,
                changed: &[],
                once: false,
                any_graveyard: false,
                exiled_instead: false,
                pay_life: true,
                top_only: false,
            })
        } else if let Governed::CastFromAnyGraveyard {
            spells,
            exiled_instead,
        } = *self
        {
            Some(GraveyardCasts {
                spells,
                parts: &[],
                enters_with: None,
                changed: &[],
                once: false,
                any_graveyard: true,
                exiled_instead,
                pay_life: false,
                top_only: false,
            })
        } else if let Governed::CastOnceFromGraveyardOf { filter, .. } = *self {
            // Whose graveyard it is, and the mana of any color, are read of the variant itself.
            Some(GraveyardCasts {
                spells: filter,
                parts: &[],
                enters_with: None,
                changed: &[],
                once: true,
                any_graveyard: true,
                exiled_instead: false,
                pay_life: false,
                top_only: false,
            })
        } else {
            None
        }
    }

    /// The cost that this gives spells or cards in a hand, if it gives one, with the
    /// keyword that names it, if one does.
    pub const fn keyed_grant(&self) -> Option<KeyedGrant> {
        if let Governed::KeyedCost { keyword, cost, .. }
        | Governed::GraveyardKeyed { keyword, cost, .. } = *self
        {
            Some(KeyedGrant {
                keyword: GrantedKeyword::Keyed(keyword),
                cost,
                parts: &[],
            })
        } else if let Governed::GrantWarp { cost, .. } = *self {
            Some(KeyedGrant {
                keyword: GrantedKeyword::Warp,
                cost,
                parts: &[],
            })
        } else if let Governed::GrantEvoke { cost, .. } = *self {
            Some(KeyedGrant {
                keyword: GrantedKeyword::Evoke,
                cost,
                parts: &[],
            })
        } else if let Governed::GrantBlitzAtManaCost(spells) = *self {
            Some(KeyedGrant::blitz(spells.least_mana_value()))
        } else if let Governed::PayManaValueInstead(_) = *self {
            Some(KeyedGrant::MANA_VALUE)
        } else if let Governed::GrantMadness(_) = *self {
            Some(KeyedGrant::MADNESS)
        } else if let Governed::CastFreeOnceEachTurn { from, .. } = *self {
            Some(KeyedGrant {
                keyword: GrantedKeyword::FreeFrom(from),
                cost: ManaCost::NONE,
                parts: &[],
            })
        } else if let Governed::LifeForManaValueOnce { from, .. } = *self {
            Some(KeyedGrant {
                keyword: GrantedKeyword::LifeForManaValueFrom(from),
                cost: ManaCost::NONE,
                parts: &[],
            })
        } else if let Governed::AlternativeCost {
            from,
            cost: Some(cost),
            parts,
            ..
        } = *self
        {
            Some(KeyedGrant {
                keyword: match from {
                    Some(zone) => GrantedKeyword::CostFrom(zone),
                    None => GrantedKeyword::Cost,
                },
                cost,
                parts,
            })
        } else if let Governed::CollectEvidenceInstead { evidence, .. } = *self {
            Some(KeyedGrant {
                keyword: GrantedKeyword::Evidence(evidence),
                cost: ManaCost::NONE,
                parts: &[],
            })
        } else {
            None
        }
    }

    /// The keyword with an additional cost that this gives spells, if it gives one.
    pub const fn added_keyword(&self) -> Option<crate::AddedKeyword> {
        if let Governed::GrantOffspring { cost, .. } = *self {
            Some(crate::AddedKeyword::Offspring(cost))
        } else if let Governed::GrantStickerKicker { cost, .. } = *self {
            Some(crate::AddedKeyword::StickerKicker(cost))
        } else if let Governed::GrantConspire(_) | Governed::GrantConspireFrom { .. } = *self {
            Some(crate::AddedKeyword::Conspire)
        } else if let Some((_, minimum)) = self.given_casualty() {
            Some(crate::AddedKeyword::Casualty(minimum))
        } else {
            None
        }
    }

    /// What this asks for beside the other costs of a spell cast from a graveyard, from the top of a
    /// library or from among the cards a permanent exiled, where that is paid with objects: life is paid as the spell becomes cast, without
    /// choosing anything.
    pub const fn added_grant(&self) -> Option<crate::AddedGrant> {
        let (by, spells, parts, enters_with) = if let Governed::CastFromGraveyard {
            spells,
            parts,
            enters_with,
        } = *self
            && !matches!(parts, [] | [crate::CostPart::Life(_)])
        {
            (crate::AddedBy::GraveyardRule, spells, parts, enters_with)
        } else if let Governed::CastFromLibraryTopWithParts { spells, parts } = *self {
            (crate::AddedBy::LibraryTop, spells, parts, None)
        } else if let Governed::LinkedCast(linked) = *self
            && !linked.extra.is_empty()
        {
            (
                crate::AddedBy::LinkedExile,
                linked.filter,
                linked.extra,
                None,
            )
        } else {
            return None;
        };
        Some(crate::AddedGrant {
            by,
            spells,
            parts,
            enters_with,
            exiled_instead: false,
        })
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
                cost: None,
                parts: &[],
                nth: None,
                own_turn: false,
                once_each_turn: false,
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
                cost: None,
                parts: &[],
                nth: Some(nth),
                own_turn: true,
                once_each_turn: false,
            },
            when: When::AsUsual,
        }
    }

    /// "[Players] may pay [cost] rather than pay the mana cost for [spells] they cast": an
    /// alternative cost of mana ([`Governed::AlternativeCost`]), for spells cast from any zone
    /// (Leyline of Mutation).
    pub const fn pay_instead(players: Players, spells: Filter, cost: ManaCost) -> RuleChange {
        RuleChange {
            players,
            what: Governed::AlternativeCost {
                spells,
                from: None,
                cost: Some(cost),
                parts: &[],
                nth: None,
                own_turn: false,
                once_each_turn: false,
            },
            when: When::AsUsual,
        }
    }

    /// "You may pay {X} rather than pay the mana cost for [spells] you cast, where X is that
    /// spell's mana value" ([`Governed::PayManaValueInstead`]).
    pub const fn pay_mana_value_instead(players: Players, spells: Filter) -> RuleChange {
        RuleChange {
            players,
            what: Governed::PayManaValueInstead(spells),
            when: When::AsUsual,
        }
    }

    /// "[Players] may pay [counters] rather than pay the mana cost for [spells] [they] cast."
    /// An alternative cost ([`Governed::AlternativeCost`]) of `parts` alone, each a
    /// [`CostPart::PayCounters`], keeping each spell's own timing (Nissa, Worldsoul Speaker).
    pub const fn pay_counters_instead(
        players: Players,
        spells: Filter,
        parts: &'static [CostPart],
    ) -> RuleChange {
        RuleChange {
            players,
            what: Governed::AlternativeCost {
                spells,
                from: None,
                cost: Some(ManaCost::NONE),
                parts,
                nth: None,
                own_turn: false,
                once_each_turn: false,
            },
            when: When::AsUsual,
        }
    }

    /// "Rather than pay the mana cost for [spells], [their] controller may discard a card that shares
    /// a color with that spell." An alternative cost ([`Governed::AlternativeCost`]) of `parts`
    /// alone, which is one [`CostPart::discard`] of a [`Filter::SharesColorWithThis`] card
    /// (Dream Halls). It replaces only the mana cost ([CR 118.9]): "An alternative cost is a cost
    /// listed in a spell's text, or applied to it from another effect, that its controller may pay
    /// rather than paying the spell's mana cost."
    ///
    /// [CR 118.9]: https://yawgatog.com/resources/magic-rules/#R1189
    pub const fn discard_instead(
        players: Players,
        spells: Filter,
        parts: &'static [CostPart],
    ) -> RuleChange {
        Self::pay_counters_instead(players, spells, parts)
    }

    /// "[Players] may cast [spells] by paying [counters] rather than paying their mana costs. If you
    /// cast a spell this way, you may cast it as though it had flash." An alternative cost
    /// ([`Governed::AlternativeCost`]) of `parts` alone, each a [`CostPart::PayCounters`]. The flash
    /// goes with this cost ([CR 601.3b]): "If an effect allows a player to cast a spell with certain
    /// qualities as though it had flash, that player may consider any choices to be made during that
    /// spell's proposal that may cause that spell's qualities to change." The spell's other costs
    /// keep its own timing (Primal Prayers).
    ///
    /// [CR 601.3b]: https://yawgatog.com/resources/magic-rules/#R6013b
    pub const fn cast_by_paying_counters_as_instant(
        players: Players,
        spells: Filter,
        parts: &'static [CostPart],
    ) -> RuleChange {
        RuleChange {
            players,
            what: Governed::AlternativeCost {
                spells,
                from: None,
                cost: Some(ManaCost::NONE),
                parts,
                nth: None,
                own_turn: false,
                once_each_turn: false,
            },
            when: When::AsInstant,
        }
    }

    /// "Once each turn, you may pay [cost] rather than pay the mana cost for a [spell] you cast
    /// from [zone]": [`RuleChange::pay_instead`] for one spell each turn, which each permanent
    /// that says it counts for itself (Warped Space).
    pub const fn pay_instead_once_each_turn(
        spells: Filter,
        from: crate::ids::Zone,
        cost: ManaCost,
    ) -> RuleChange {
        RuleChange {
            players: Players::You,
            what: Governed::AlternativeCost {
                spells,
                from: Some(from),
                cost: Some(cost),
                parts: &[],
                nth: None,
                own_turn: false,
                once_each_turn: true,
            },
            when: When::AsUsual,
        }
    }

    /// "Once during each of your turns, you may cast a [spell] from [zones] without paying its mana
    /// cost" ([`Governed::CastFreeOnceEachTurn`]). From a library it is the top card, which an
    /// ability such as "You may cast spells from the top of your library" must let you cast.
    pub const fn cast_free_once_each_turn(spells: Filter, from: crate::ids::ZoneSet) -> RuleChange {
        RuleChange {
            players: Players::You,
            what: Governed::CastFreeOnceEachTurn { spells, from },
            when: When::AsUsual,
        }
    }

    /// "Once during each of your turns, you may cast a [spell] [from zones] by paying life equal
    /// to its mana value rather than paying its mana cost" ([`Governed::LifeForManaValueOnce`]).
    /// Pass [`crate::ids::ZoneSet::ALL`] when the ability names no zone, or
    /// [`crate::ids::ZoneSet::HAND`] for spells cast from your hand.
    pub const fn life_for_mana_value_once(spells: Filter, from: crate::ids::ZoneSet) -> RuleChange {
        RuleChange {
            players: Players::You,
            what: Governed::LifeForManaValueOnce { spells, from },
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

    /// "Each [spell] [players] cast has emerge. The emerge cost is equal to its mana cost."
    /// ([`Governed::GrantEmerge`]).
    pub const fn spells_have_emerge(players: Players, spells: Filter) -> RuleChange {
        RuleChange {
            players,
            what: Governed::GrantEmerge { spells },
            when: When::AsUsual,
        }
    }

    /// "[Players] may collect evidence [N] rather than pay the mana cost for [spells] [they] cast"
    /// ([`Governed::CollectEvidenceInstead`]).
    pub const fn cast_for_evidence(players: Players, spells: Filter, evidence: u8) -> RuleChange {
        RuleChange {
            players,
            what: Governed::CollectEvidenceInstead { spells, evidence },
            when: When::AsUsual,
        }
    }

    /// "Each [card] you own that isn't on the battlefield has madness. The madness cost is equal to
    /// its mana cost." ([`Governed::GrantMadness`]).
    pub const fn cards_have_madness(cards: Filter) -> RuleChange {
        RuleChange {
            players: Players::You,
            what: Governed::GrantMadness(cards),
            when: When::AsUsual,
        }
    }

    /// "[Spells] you control have rebound" ([`Governed::GrantRebound`]), as "Instant and sorcery
    /// spells you control have rebound."
    pub const fn spells_have_rebound(spells: Filter) -> RuleChange {
        RuleChange {
            players: Players::You,
            what: Governed::GrantRebound(spells),
            when: When::AsUsual,
        }
    }

    /// "[Spells] you control have split second" ([`Governed::GrantSplitSecond`]), as "Instant and
    /// sorcery spells you control have split second." With [`Filter::PaidWithManaFrom`] it is about the
    /// spells you cast, whoever controls them now: "Each spell you cast has split second if mana from
    /// an artifact was spent to cast it."
    pub const fn spells_have_split_second(spells: Filter) -> RuleChange {
        RuleChange {
            players: Players::You,
            what: Governed::GrantSplitSecond(spells),
            when: When::AsUsual,
        }
    }

    /// "Each [spell] you cast has conspire" ([`Governed::GrantConspire`]), as "Each red or green
    /// instant or sorcery spell you cast has conspire."
    pub const fn spells_have_conspire(spells: Filter) -> RuleChange {
        RuleChange {
            players: Players::You,
            what: Governed::GrantConspire(spells),
            when: When::AsUsual,
        }
    }

    /// "Each [spell] you cast from [zones] has conspire" ([`Governed::GrantConspireFrom`]), as "Each
    /// noncreature spell you cast from exile has conspire."
    pub const fn spells_cast_from_have_conspire(
        spells: Filter,
        from: crate::ids::ZoneSet,
    ) -> RuleChange {
        RuleChange {
            players: Players::You,
            what: Governed::GrantConspireFrom { spells, from },
            when: When::AsUsual,
        }
    }

    /// "Each [spell] you cast has casualty [minimum]" ([`Governed::GrantCasualty`]), as "Each
    /// instant and sorcery spell you cast has casualty 1."
    pub const fn spells_have_casualty(spells: Filter, minimum: u8) -> RuleChange {
        RuleChange {
            players: Players::You,
            what: Governed::GrantCasualty { spells, minimum },
            when: When::AsUsual,
        }
    }

    /// "[Permanent spells] you cast from [zone] gain evoke [cost] as you cast them"
    /// ([`Governed::GrantEvoke`]), as "Elemental permanent spells you cast from your hand gain evoke
    /// {4} as you cast them." The face lists [`Ability::evoke`](crate::Ability::evoke) in its
    /// [`Face::grants`](crate::Face::grants) too.
    pub const fn spells_gain_evoke(
        filter: Filter,
        from: crate::ids::Zone,
        cost: ManaCost,
    ) -> RuleChange {
        RuleChange {
            players: Players::You,
            what: Governed::GrantEvoke { filter, from, cost },
            when: When::AsUsual,
        }
    }

    /// "Each [creature spell] you cast has blitz. The blitz cost is equal to its mana cost."
    /// ([`Governed::GrantBlitzAtManaCost`]). The face lists
    /// [`Ability::GIVEN_BLITZ_DRAW`](crate::Ability::GIVEN_BLITZ_DRAW) in its
    /// [`Face::grants`](crate::Face::grants) too.
    pub const fn spells_have_blitz(spells: Filter) -> RuleChange {
        RuleChange {
            players: Players::You,
            what: Governed::GrantBlitzAtManaCost(spells),
            when: When::AsUsual,
        }
    }

    /// "[Spells] you cast gain offspring [cost] as you cast them" ([`Governed::GrantOffspring`]),
    /// as "Creature spells you cast gain offspring {2} as you cast them." The face lists
    /// [`Ability::offspring`](crate::Ability::offspring) in its
    /// [`Face::grants`](crate::Face::grants) and [`CopyException::ONE_ONE`](crate::CopyException::ONE_ONE)
    /// first among its [`Face::excepts`](crate::Face::excepts).
    pub const fn spells_gain_offspring(spells: Filter, cost: ManaCost) -> RuleChange {
        RuleChange {
            players: Players::You,
            what: Governed::GrantOffspring { spells, cost },
            when: When::AsUsual,
        }
    }

    /// "[Spells] you cast have sticker kicker [cost]" ([`Governed::GrantStickerKicker`]), as "Creature
    /// spells you cast have sticker kicker {1}."
    pub const fn spells_have_sticker_kicker(spells: Filter, cost: ManaCost) -> RuleChange {
        RuleChange {
            players: Players::You,
            what: Governed::GrantStickerKicker { spells, cost },
            when: When::AsUsual,
        }
    }

    /// "As an additional cost to cast [spells], you may pay any amount of mana. If you do, that
    /// permanent enters with that many additional [counter] counters on it"
    /// ([`Governed::PayMoreForCounters`]).
    pub const fn pay_more_for_counters(spells: Filter, counter: crate::CounterKind) -> RuleChange {
        RuleChange {
            players: Players::You,
            what: Governed::PayMoreForCounters { spells, counter },
            when: When::AsUsual,
        }
    }

    /// "Each [spell] you cast has replicate. The replicate cost is equal to its mana cost"
    /// ([`Governed::GrantReplicate`]).
    pub const fn spells_have_replicate(spells: Filter) -> RuleChange {
        RuleChange {
            players: Players::You,
            what: Governed::GrantReplicate(spells),
            when: When::AsUsual,
        }
    }

    /// "[Spells] you cast have replicate [cost]" ([`Governed::GrantReplicateCost`]), as "Artifact
    /// spells you cast have replicate {2}{U}."
    pub const fn spells_have_replicate_for(spells: Filter, cost: ManaCost) -> RuleChange {
        RuleChange {
            players: Players::You,
            what: Governed::GrantReplicateCost { spells, cost },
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
