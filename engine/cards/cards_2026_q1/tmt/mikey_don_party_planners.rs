// Generated from the card store by `just card header`: notes go below the end marker.
//! Mikey & Don, Party Planners {2}{G/U}{G/U}
//! Legendary Creature — Mutant Ninja Turtle, 3/3
//!
//! Ward {2}
//! You may look at the top card of your library any time.
//! You may play lands and cast Mutant, Ninja, or Turtle spells from the top of your library. If you
//! cast a creature spell this way, that creature enters with an additional +1/+1 counter on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static LOOK_AT_TOP: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::Player(PlayerRules::LOOK_AT_TOP_OF_LIBRARY),
    when: When::AsUsual,
};
static PLAY_LANDS_FROM_TOP: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::PlayLandsFrom(Zone::Library),
    when: When::AsUsual,
};
static CAST_FROM_TOP: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::CastTopWithCounter {
        spells: Filter::AnyOf(&[
            Filter::Subtype(Subtype::Mutant),
            Filter::Subtype(Subtype::Ninja),
            Filter::Subtype(Subtype::Turtle),
        ]),
        counter: CounterKind::PlusOne,
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::MikeyDonPartyPlanners
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::rule_change(&LOOK_AT_TOP),
        Ability::rule_change(&PLAY_LANDS_FROM_TOP),
        Ability::rule_change(&CAST_FROM_TOP),
    ])
    .card();
