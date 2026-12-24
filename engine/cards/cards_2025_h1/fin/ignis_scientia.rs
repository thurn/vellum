// Generated from the card store by `just card header`: notes go below the end marker.
//! Ignis Scientia {1}{G}{U}
//! Legendary Creature — Human Advisor, 2/2
//!
//! When Ignis Scientia enters, look at the top six cards of your library. You may put a land card
//! from among them onto the battlefield tapped. Put the rest on the bottom of your library in a
//! random order.
//! I've Come Up with a New Recipe! — {1}{G}{U}, {T}: Exile target card from a graveyard. If a
//! creature card was exiled this way, create a Food token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::IgnisScientia
    .abilities(&[
        when_enters(&dig_choose(
            you(),
            6,
            &Choose {
                count: 1,
                up_to: true,
                filter: Filter::Types(Types::LAND),
                to: PutTo::Battlefield { tapped: true },
                different: None,
            },
            LibraryRest::Bottom(LibraryOrder::Random),
        )),
        Ability::activated(Cost::of(mana("{1}{G}{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
            .effect(&sequence(&[
                exile(target()),
                if_then(
                    Condition::Is(Objects::Those, Filter::Types(Types::CREATURE)),
                    &create_tokens(you(), &FOOD, 1),
                ),
            ])),
    ])
    .flavor_words(&[FlavorWord::new(1, "I've Come Up with a New Recipe!")])
    .card()
    .creating(&[&FOOD]);
