// Generated from the card store by `just card header`: notes go below the end marker.
//! Jaya Ballard {2}{R}{R}{R}
//! Legendary Planeswalker — Jaya, loyalty 5
//!
//! +1: Add {R}{R}{R}. Spend this mana only to cast instant or sorcery spells.
//! +1: Discard up to three cards, then draw that many cards.
//! −8: You get an emblem with "You may cast instant and sorcery spells from your graveyard. If a
//! spell cast this way would be put into your graveyard, exile it instead."
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SPELL_MANA: ManaRestriction = ManaRestriction {
    cast: instant_or_sorcery(),
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};

pub static CARD: CardDef = Printed::JayaBallard
    .abilities(&[
        Ability::loyalty(1).effect(&Effect::Mana(ManaGain::OfKind {
            player: you(),
            kind: ManaColor::Red,
            amount: Amount::Fixed(3),
            spent_only: Some(&SPELL_MANA),
        })),
        Ability::loyalty(1).effect(&sequence(&[
            discard_up_to(you(), 3),
            Effect::Draw {
                player: you(),
                count: Amount::ThatMany,
            },
        ])),
        Ability::loyalty(-8).effect(&get_emblem(you(), &EMBLEM)),
    ])
    .card()
    .creating(&[&EMBLEM]);

pub static EMBLEM: CardDef = card(
    "Jaya Ballard Emblem",
    &[Face::EMPTY.abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::CastFromOwnGraveyardExiling(instant_or_sorcery()),
        when: When::AsUsual,
    })])],
);
