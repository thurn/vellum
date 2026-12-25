// Generated from the card store by `just card header`: notes go below the end marker.
//! Kasmina, Enigmatic Mentor {3}{U}
//! Legendary Planeswalker — Kasmina, loyalty 5
//!
//! Spells your opponents cast that target a creature or planeswalker you control cost {2} more to
//! cast.
//! −2: Create a 2/2 blue Wizard creature token. Draw a card, then discard a card.
// End of the generated card header.
// Provisional (unread e02527116eaf, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Kasmina, Enigmatic Mentor
static WIZARD: CardDef = Token::WizardToken.card();

pub static CARD: CardDef = Printed::KasminaEnigmaticMentor
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::EachOpponent,
            Filter::Targets {
                what: &Recipients::Permanents(Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::AnyOf(&[
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ]),
                        Filter::All(&[
                            Filter::Types(Types::PLANESWALKER),
                            Filter::Whose(&Players::You),
                        ]),
                    ]),
                }),
                only: false,
            },
            SpellCost::More(2),
        )),
        Ability::activated(Cost::loyalty(-2))
            .joined(&[vellum_card::Join::Stop, vellum_card::Join::Then])
            .effect(&sequence(&[
                create_tokens(you(), &WIZARD, 1),
                draw(you(), 1),
                discard(you(), 1),
            ])),
    ])
    .card()
    .creating(&[&WIZARD]);
