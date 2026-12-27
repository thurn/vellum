// Generated from the card store by `just card header`: notes go below the end marker.
//! Druidic Satchel {3}
//! Artifact
//!
//! {2}, {T}: Reveal the top card of your library. If it's a creature card, create a 1/1 green
//! Saproling creature token. If it's a land card, put that card onto the battlefield under your
//! control. If it's a noncreature, nonland card, you gain 2 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SAPROLING: CardDef = Token::SaprolingToken.card();
const REVEALED: Objects = top_of_library(&you(), 1);

pub static CARD: CardDef = Printed::DruidicSatchel
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP])).effect(&sequence(&[
            reveal(REVEALED),
            if_then(
                Condition::Is(those(), creature()),
                &create_tokens(you(), &SAPROLING, 1),
            ),
            // The token becomes what "it" names, so the later clauses read the top card, which
            // is still the revealed one until a land leaves the library.
            if_else(
                Condition::Is(REVEALED, Filter::Types(Types::LAND)),
                &put_onto_battlefield(&onto_battlefield_under(REVEALED, you())),
                &if_then(
                    Condition::Is(
                        REVEALED,
                        Filter::Not(&Filter::Types(Types::CREATURE.union(Types::LAND))),
                    ),
                    &gain_life(you(), 2),
                ),
            ),
        ])),
    ])
    .card()
    .creating(&[&SAPROLING]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SATCHEL: &str = Card::DruidicSatchel;
    const ARBOR: &str = Card::DryadArbor;
    const SAPROLING: &str = "Saproling Token";

    const fn satchel(name: &'static str) -> Scenario {
        Scenario::new(name).battlefield(P0, &[SATCHEL, Card::Mountain, Card::Mountain])
    }

    pub const SCENARIOS: &[Scenario] = &[
        satchel("a land creature card makes a Saproling and enters")
            .interaction(&[ARBOR])
            .library(P0, &[ARBOR])
            .actions(&[
                ME.activates(SATCHEL, 0),
                Resolve,
                ME.controls(SAPROLING, 1),
                ME.controls(ARBOR, 1),
                ME.life(20),
            ]),
        satchel("a land card enters")
            .library(P0, &[Card::Forest, Prop::Sorcery])
            .actions(&[
                ME.activates(SATCHEL, 0),
                Resolve,
                ME.controls(Card::Forest, 1),
                ME.controls(SAPROLING, 0),
                ME.life(20),
            ]),
        satchel("a card that is neither gains 2 life")
            .library(P0, &[Prop::Sorcery])
            .actions(&[
                ME.activates(SATCHEL, 0),
                Resolve,
                ME.controls(SAPROLING, 0),
                ME.life(22),
            ]),
    ];
}
