// Generated from the card store by `just card header`: notes go below the end marker.
//! Karn, Scion of Urza {4}
//! Legendary Planeswalker — Karn, loyalty 5
//!
//! +1: Reveal the top two cards of your library. An opponent chooses one of them. Put that card
//! into your hand and exile the other with a silver counter on it.
//! −1: Put a card you own with a silver counter on it from exile into your hand.
//! −2: Create a 0/0 colorless Construct artifact creature token with "This token gets +1/+1 for
//! each artifact you control."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const REVEALED: Objects = Objects::RevealedBy(&Players::You);
const SILVER: Objects = Objects::All {
    zone: Zone::Exile,
    filter: Filter::All(&[
        Filter::Owned(&Players::You),
        with_counter(CounterKind::Silver),
    ]),
};

// Token printings as made by: Karn, Scion of Urza
static CONSTRUCT: CardDef = Token::ConstructTokenC00
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::pt_by(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ]))),
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ]))),
            PtSigns::Plus,
        )],
    })])
    .card();

pub static CARD: CardDef = Printed::KarnScionOfUrza
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&sequence(&[
            reveal(top_of_library(&Players::You, 2)),
            choose(
                Players::EachOpponent,
                REVEALED,
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Hand, Place::Exile),
            ),
            return_to_hand(those()),
            exile(REVEALED),
            add_counters(those(), CounterKind::Silver, 1),
        ])),
        Ability::activated(Cost::loyalty(-1)).effect(&sequence(&[
            choose(
                you(),
                SILVER,
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ])),
        Ability::activated(Cost::loyalty(-2)).effect(&create_tokens(you(), &CONSTRUCT, 1)),
    ])
    .card()
    .creating(&[&CONSTRUCT]);
