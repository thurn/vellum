// Generated from the card store by `just card header`: notes go below the end marker.
//! Hatchery Spider {5}{G}{G}
//! Creature — Spider, 5/7
//!
//! Reach
//! Undergrowth — When you cast this spell, reveal the top X cards of your library, where X is the
//! number of creature cards in your graveyard. You may put a green permanent card with mana value X
//! or less from among them onto the battlefield. Put the rest on the bottom of your library in a
//! random order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DEAD_CREATURES: Amount = Amount::Count(&cards_in(
    Zone::Graveyard,
    &Players::You,
    Filter::Types(Types::CREATURE),
));

static ONE_GREEN_PERMANENT: Choose = Choose {
    count: 1,
    up_to: true,
    filter: Filter::All(&[
        Filter::Types(Types::PERMANENT),
        Filter::Colors(Colors::GREEN),
        Filter::stat(
            Stat::ManaValue,
            Comparison::AtMost,
            StatValue::Amount(&DEAD_CREATURES),
        ),
    ]),
    to: PutTo::Battlefield { tapped: false },
    different: None,
};

pub static CARD: CardDef = Printed::HatcherySpider
    .keywords(Keywords::REACH)
    .abilities(&[Ability::triggered(&Trigger::CAST)
        .on_the_stack()
        .effect(&Effect::Dig {
            player: you(),
            library: None,
            look: DEAD_CREATURES,
            take: Taken::ChooseRevealed(&ONE_GREEN_PERMANENT),
            top: 0,
            top_optional: false,
            rest: LibraryRest::Bottom(LibraryOrder::Random),
        })])
    .flavor_words(&[FlavorWord::new(0, "Undergrowth")])
    .card();
