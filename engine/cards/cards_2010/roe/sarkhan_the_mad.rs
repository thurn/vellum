// Generated from the card store by `just card header`: notes go below the end marker.
//! Sarkhan the Mad {3}{B}{R}
//! Legendary Planeswalker — Sarkhan, loyalty 7
//!
//! 0: Reveal the top card of your library and put it into your hand. Sarkhan deals damage to
//! himself equal to that card's mana value.
//! −2: Target creature's controller sacrifices it, then that player creates a 5/5 red Dragon
//! creature token with flying.
//! −4: Each Dragon creature you control deals damage equal to its power to target player or
//! planeswalker.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DRAGONS: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Subtype(Subtype::Dragon),
    Filter::Whose(&Players::You),
]));
static DRAGON: CardDef = Token::DragonToken.keywords(Keywords::FLYING).card();
pub static CARD: CardDef = Printed::SarkhanTheMad
    .abilities(&[
        Ability::activated(Cost::loyalty(0)).effect(&sequence(&[
            reveal(top_of_library(&you(), 1)),
            return_to_hand(those()),
            Effect::DealDamage {
                to: Recipients::Permanents(this()),
                amount: Amount::ManaValue(those()),
            },
        ])),
        Ability::activated(Cost::loyalty(-2))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                sacrifice(Objects::Matching(&target(), Filter::Any)),
                create_tokens(controller_of(target()), &DRAGON, 1),
            ])),
        Ability::activated(Cost::loyalty(-4))
            .target(&TargetSpec::one(
                TargetKind::PermanentOrPlayer,
                Filter::Types(Types::PLANESWALKER),
            ))
            .effect(&damage_from(
                DRAGONS,
                &Recipients::target(vellum_card::SpecIx::new(0)),
                Amount::Power(DRAGONS),
            )),
    ])
    .card()
    .creating(&[&DRAGON]);
