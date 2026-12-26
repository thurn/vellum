// Generated from the card store by `just card header`: notes go below the end marker.
//! Fumulus, the Infestation {3}{B}
//! Legendary Creature — Vampire Insect, 2/2
//!
//! Flying, deathtouch
//! Whenever a player sacrifices a nontoken creature, create a 1/1 black Insect creature token with
//! flying.
//! Whenever an Insect, Leech, Slug, or Worm you control attacks, defending player loses 1 life and
//! you gain 1 life.
// End of the generated card header.
// Provisional (unread 48975e191d1c, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Fumulus, the Infestation
const TRIGGER_0: Trigger = Trigger::sacrifices(
    Players::EachPlayer,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
    ])),
);
static INSECT: CardDef = Token::InsectTokenB.keywords(Keywords::FLYING).card();
const TRIGGER_2: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::AnyOf(&[
        Filter::All(&[
            Filter::Subtype(Subtype::Insect),
            Filter::Whose(&Players::You),
        ]),
        Filter::All(&[
            Filter::Subtype(Subtype::Leech),
            Filter::Whose(&Players::You),
        ]),
        Filter::All(&[Filter::Subtype(Subtype::Slug), Filter::Whose(&Players::You)]),
        Filter::All(&[Filter::Subtype(Subtype::Worm), Filter::Whose(&Players::You)]),
    ])),
);

pub static CARD: CardDef = Printed::FumulusTheInfestation
    .keywords(Keywords::DEATHTOUCH.union(Keywords::FLYING))
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &INSECT, 1)),
        Ability::triggered(&TRIGGER_2).effect(&sequence(&[
            lose_life(defending_player(), 1),
            gain_life(you(), 1),
        ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .card()
    .creating(&[&INSECT]);
