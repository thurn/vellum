// Generated from the card store by `just card header`: notes go below the end marker.
//! Sarkhan the Masterless {3}{R}{R}
//! Legendary Planeswalker — Sarkhan, loyalty 5
//!
//! Whenever a creature attacks you or a planeswalker you control, each Dragon you control deals 1
//! damage to that creature.
//! +1: Until end of turn, each planeswalker you control becomes a 4/4 red Dragon creature and gains
//! flying.
//! −3: Create a 4/4 red Dragon creature token with flying.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Sarkhan the Masterless
static DRAGON: CardDef = Token::DragonToken.keywords(Keywords::FLYING).card();

const A_CREATURE_ATTACKING_YOU: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::AttackingYouOrYourPlaneswalkers,
    ])),
);

pub static CARD: CardDef = Printed::SarkhanTheMasterless
    .abilities(&[
        Ability::triggered(&A_CREATURE_ATTACKING_YOU).effect(&damage_from(
            permanents(Filter::All(&[
                Filter::Subtype(Subtype::Dragon),
                Filter::Whose(&Players::You),
            ])),
            &Recipients::Permanents(Objects::TriggeredOn),
            Amount::Fixed(1),
        )),
        Ability::activated(Cost::loyalty(1)).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::PLANESWALKER),
                Filter::Whose(&Players::You),
            ])),
            &[
                Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
                Modification::SetColors(Colors::RED),
                Modification::SetTypes(Types::CREATURE),
                Modification::SetSubtype(Subtype::Dragon),
                Modification::AddKeywords(Keywords::FLYING),
            ],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::loyalty(-3)).effect(&create_tokens(you(), &DRAGON, 1)),
    ])
    .card()
    .creating(&[&DRAGON]);
