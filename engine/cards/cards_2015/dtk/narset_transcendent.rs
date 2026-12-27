// Generated from the card store by `just card header`: notes go below the end marker.
//! Narset Transcendent {2}{W}{U}
//! Legendary Planeswalker — Narset, loyalty 6
//!
//! +1: Look at the top card of your library. If it's a noncreature, nonland card, you may reveal it
//! and put it into your hand.
//! −2: When you next cast an instant or sorcery spell from your hand this turn, it gains rebound.
//! (Exile the spell as it resolves. At the beginning of your next upkeep, you may cast that card
//! from exile without paying its mana cost.)
//! −9: You get an emblem with "Your opponents can't cast noncreature spells."
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static EMBLEM: CardDef = card(
    "Narset Transcendent Emblem",
    &[Face::EMPTY.abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachOpponent,
        what: Governed::CastSpells(noncreature()),
        when: When::Never,
    })])],
);

pub static CARD: CardDef = Printed::NarsetTranscendent
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&dig_choose(
            you(),
            1,
            &Choose {
                count: 1,
                up_to: true,
                filter: Filter::All(&[noncreature(), Filter::Not(&Filter::Types(Types::LAND))]),
                to: PutTo::Hand { reveal: true },
                different: None,
            },
            LibraryRest::Top,
        )),
        Ability::activated(Cost::loyalty(-2)).effect(&delay(3)),
        Ability::activated(Cost::loyalty(-9)).effect(&get_emblem(you(), &EMBLEM)),
        Ability::triggered(
            &Trigger::casts_from(Players::You, instant_or_sorcery(), Zone::Hand).next_this_turn(),
        )
        .effect(&Effect::OnStack(StackEffect::GainsRebound(
            Objects::TriggeredOn,
        ))),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&EMBLEM]);
