//! The rule changes that instructions of many cards start, each one `static` that the game numbers by
//! its address.

use super::{AbilitySources, Governed, RuleChange, SpellCost, When};
use crate::characteristics::{Keywords, Types};
use crate::effect::{Amount, Objects, Players};
use crate::filter::Filter;
use crate::ids::{Zone, ZoneSet};
use crate::mana::ManaCost;

/// The rule change [`crate::Effect::Goad`] starts on each creature it goads ([`Governed::Goaded`]).
/// The game numbers it as any rule change an ability names, by its address.
pub static GOADED: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::Goaded,
    when: When::AsUsual,
};

/// The rule change [`crate::KeywordEffect::IgnoreThis`] starts on the permanent whose effect a player
/// ignores ([`Governed::Ignored`]).
pub static IGNORED: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::Ignored,
    when: When::AsUsual,
};

impl RuleChange {
    /// "[This permanent] can't have more than `limit` [kind] counters on it."
    /// ([`super::PermanentRule::CountersAtMost`]) Rasputin Dreamweaver.
    pub const fn counters_at_most(kind: crate::CounterKind, limit: u8) -> RuleChange {
        RuleChange {
            players: Players::You,
            what: Governed::OfPermanents {
                permanents: Objects::This,
                rule: super::PermanentRule::CountersAtMost(kind, limit),
            },
            when: When::AsUsual,
        }
    }

    /// "For one spell this turn, you may spend mana as though it were mana of any type to pay that
    /// spell's mana cost." ([`Governed::SpendAnyTypeForOneSpell`]) North Star.
    pub const SPEND_ANY_TYPE_FOR_ONE_SPELL: RuleChange = RuleChange {
        players: Players::You,
        what: Governed::SpendAnyTypeForOneSpell,
        when: When::AsUsual,
    };

    /// "You may pay [cost] to end this effect.", as [`crate::KeywordEffect::MayPayToEnd`] starts it
    /// ([`Governed::EndedFor`]).
    pub const fn ended_for(cost: ManaCost) -> RuleChange {
        RuleChange {
            players: Players::You,
            what: Governed::EndedFor(cost),
            when: When::AsUsual,
        }
    }
}

/// What [`crate::DesignationEffect::Detain`] starts on each permanent it detains
/// ([CR 701.35a](https://yawgatog.com/resources/magic-rules/#R70135a)): "that permanent can’t
/// attack or block and its activated abilities can’t be activated." Mana abilities are activated
/// abilities too.
pub static DETAINED: [RuleChange; 3] = [
    never(Players::You, Governed::Attack(Objects::Those)),
    never(Players::You, Governed::Block(Objects::Those)),
    never(
        Players::EachPlayer,
        Governed::ActivateAbilitiesOf(Objects::Those),
    ),
];

/// What a player is under while an effect has them play a card on
/// [`crate::CastTerms::mana_only_from_lands`]: "the player can activate mana abilities only if
/// they're from lands that player controls". The rules read that the mana has to be spent, and that
/// cards in other zones make none, from this rule change being in force
/// ([CR 101.2]): "When a rule or effect allows or directs something to happen, and another effect
/// states that it can't happen, the "can't" effect takes precedence."
///
/// [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
pub static MANA_ONLY_FROM_LANDS: RuleChange = never(
    Players::EachPlayer,
    Governed::ActivateAbilities {
        sources: AbilitySources::Matching(Filter::Not(&Filter::Types(Types::LAND))),
        mana_abilities: true,
    },
);

/// What [`crate::KeywordEffect::CombatOnly`] starts for the combat phase it is about: "Only the
/// chosen creatures can attack during that combat phase." Each creature it spares keeps this rule
/// change itself, with the number of the phase.
pub static ONLY_CHOSEN_ATTACK: RuleChange = never(
    Players::You,
    Governed::Attack(Objects::All {
        zone: Zone::Battlefield,
        filter: Filter::Types(Types::CREATURE),
    }),
);

const fn never(players: Players, what: Governed) -> RuleChange {
    RuleChange {
        players,
        what,
        when: When::Never,
    }
}

/// "[Spell] can't be countered", said of one spell ([`Governed::Counter`]): what
/// [`crate::NextSpellEffect::NextSpellCantBeCountered`] marks a player with, and then starts on the
/// spell they cast, and what [`crate::KeywordEffect::CantBeCountered`] starts on a spell at once.
pub static CANT_BE_COUNTERED: RuleChange = RuleChange {
    players: Players::EachPlayer,
    what: Governed::Counter(Objects::This),
    when: When::Never,
};

/// "The next spell you cast this turn has delve" (or convoke, or improvise): what
/// [`crate::NextSpellEffect::NextSpellHas`] starts on a player, in this order. The player keeps it
/// until their next spell becomes cast. Its filter is every spell.
pub static NEXT_SPELL_HAS: [RuleChange; 3] = [
    next_spell_has(Keywords::DELVE),
    next_spell_has(Keywords::CONVOKE),
    next_spell_has(Keywords::IMPROVISE),
];

const fn next_spell_has(keyword: Keywords) -> RuleChange {
    RuleChange {
        players: Players::You,
        what: Governed::GrantPayment {
            spells: Filter::Any,
            keyword,
        },
        when: When::AsUsual,
    }
}

/// "The next spell you cast this turn costs {N} less to cast", for each N from 1 to 5: what
/// [`crate::NextSpellEffect::NextSpellCostsLess`] starts on a player, in this order. The player
/// keeps it until their next spell becomes cast. Its filter is every spell.
pub static NEXT_SPELL_COSTS_LESS: [RuleChange; 5] = [
    next_spell_costs_less(1),
    next_spell_costs_less(2),
    next_spell_costs_less(3),
    next_spell_costs_less(4),
    next_spell_costs_less(5),
];

const fn next_spell_costs_less(less: u8) -> RuleChange {
    RuleChange::spell_costs(Players::You, Filter::Any, SpellCost::Less(less))
}

/// "The next spell you cast this turn costs {1} less to cast for each ...": what
/// [`crate::NextSpellEffect::NextSpellReduction`] starts on a player with the resolved amount as its
/// number, without capping at 5. The player keeps it until their next spell becomes cast.
pub static NEXT_SPELL_REDUCTION: RuleChange = RuleChange::spell_costs(
    Players::You,
    Filter::Any,
    SpellCost::NextLessBy(&Amount::Fixed(0)),
);

/// "Rather than pay the mana cost of the next spell you cast this turn, you may pay life equal to
/// that spell's mana value": what [`crate::NextSpellEffect::NextSpellLifeCost`] starts on a player
/// until end of turn or until their next spell becomes cast.
pub static NEXT_SPELL_LIFE_COST: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::LifeForManaValueOnce {
        spells: Filter::Any,
        from: ZoneSet::ALL,
    },
    when: When::AsUsual,
};

/// "The next spell you cast this turn of the chosen type can be cast without paying its mana cost",
/// for each card type: what [`crate::NextSpellEffect::NextSpellFree`] starts on a player where its
/// rule change names [`crate::ChosenKind::CardType`]. The type is the one that the ability's source
/// chose, read as the ability resolves, so the player keeps the offer whatever becomes of the source.
pub static NEXT_SPELL_OF_TYPE_FREE: [RuleChange; 9] = [
    next_spell_of_type_free(Types::ARTIFACT),
    next_spell_of_type_free(Types::BATTLE),
    next_spell_of_type_free(Types::CREATURE),
    next_spell_of_type_free(Types::ENCHANTMENT),
    next_spell_of_type_free(Types::INSTANT),
    next_spell_of_type_free(Types::KINDRED),
    next_spell_of_type_free(Types::LAND),
    next_spell_of_type_free(Types::PLANESWALKER),
    next_spell_of_type_free(Types::SORCERY),
];

const fn next_spell_of_type_free(types: Types) -> RuleChange {
    RuleChange::cast_without_paying(Players::You, Filter::Types(types), None)
}

/// The rule of [`NEXT_SPELL_OF_TYPE_FREE`] for the card type `types`, if it is one card type.
pub fn next_spell_of_type_free_rule(types: Types) -> Option<&'static RuleChange> {
    NEXT_SPELL_OF_TYPE_FREE.iter().find(|rule| {
        matches!(rule.what, Governed::AlternativeCost { spells: Filter::Types(of), .. } if of == types)
    })
}

/// The rule of [`NEXT_SPELL_COSTS_LESS`] that takes off `less`, if there is one.
pub(crate) const fn next_spell_costs_less_rule(less: u8) -> Option<&'static RuleChange> {
    if less == 0 || less as usize > NEXT_SPELL_COSTS_LESS.len() {
        return None;
    }
    Some(&NEXT_SPELL_COSTS_LESS[less as usize - 1])
}

/// The rule of [`NEXT_SPELL_HAS`] that gives `keyword`, if it is one of the three.
pub(crate) const fn next_spell_has_rule(keyword: Keywords) -> Option<&'static RuleChange> {
    match keyword {
        Keywords::DELVE => Some(&NEXT_SPELL_HAS[0]),
        Keywords::CONVOKE => Some(&NEXT_SPELL_HAS[1]),
        Keywords::IMPROVISE => Some(&NEXT_SPELL_HAS[2]),
        _ => None,
    }
}

/// The name of a keyword that [`Governed::GrantPayment`] gives.
pub fn payment_keyword(keyword: Keywords) -> &'static str {
    match () {
        () if keyword.contains(Keywords::DELVE) => "delve",
        () if keyword.contains(Keywords::CONVOKE) => "convoke",
        () => "improvise",
    }
}
