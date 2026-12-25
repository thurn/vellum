//! The rule changes that instructions of many cards start, each one `static` that the game numbers by
//! its address.

use super::{Governed, RuleChange, When};
use crate::characteristics::Keywords;
use crate::effect::{Objects, Players};
use crate::filter::Filter;

/// The rule change [`crate::Effect::Goad`] starts on each creature it goads ([`Governed::Goaded`]).
/// The game numbers it as any rule change an ability names, by its address.
pub static GOADED: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::Goaded,
    when: When::AsUsual,
};

/// What [`crate::KeywordEffect::Detain`] starts on each permanent it detains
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

const fn never(players: Players, what: Governed) -> RuleChange {
    RuleChange {
        players,
        what,
        when: When::Never,
    }
}

/// "[Spell] can't be countered", said of one spell ([`Governed::Counter`]): what
/// [`crate::KeywordEffect::NextSpellCantBeCountered`] marks a player with, and then starts on the
/// spell they cast.
pub static CANT_BE_COUNTERED: RuleChange = RuleChange {
    players: Players::EachPlayer,
    what: Governed::Counter(Objects::This),
    when: When::Never,
};

/// "The next spell you cast this turn has delve" (or convoke, or improvise): what
/// [`crate::KeywordEffect::NextSpellHas`] starts on a player, in this order. The player keeps it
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

/// The rule of [`NEXT_SPELL_HAS`] that gives `keyword`, if it is one of the three.
pub(crate) const fn next_spell_has_rule(keyword: Keywords) -> Option<&'static RuleChange> {
    match keyword {
        Keywords::DELVE => Some(&NEXT_SPELL_HAS[0]),
        Keywords::CONVOKE => Some(&NEXT_SPELL_HAS[1]),
        Keywords::IMPROVISE => Some(&NEXT_SPELL_HAS[2]),
        _ => None,
    }
}
