// Generated from the card store by `just card header`: notes go below the end marker.
//! Aethermage's Touch {2}{W}{U}
//! Instant
//!
//! Reveal the top four cards of your library. You may put a creature card from among them onto the
//! battlefield. It gains "At the beginning of your end step, return this creature to its owner's
//! hand." Then put the rest of the cards revealed this way on the bottom of your library in any
//! order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AethermagesTouch
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Dig {
            player: you(),
            library: None,
            look: Amount::Fixed(4),
            take: Taken::ChooseRevealed(&Choose {
                count: 1,
                up_to: true,
                filter: Filter::Types(Types::CREATURE),
                to: PutTo::Battlefield { tapped: false },
                different: None,
            }),
            top: 0,
            top_optional: false,
            rest: LibraryRest::Bottom(LibraryOrder::Any),
        },
        modify(those(), &[Modification::grant(0)], Duration::Indefinite),
    ]))])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .effect(&return_to_hand(this())),
    ])
    .card();
