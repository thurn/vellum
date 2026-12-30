// Generated from the card store by `just card header`: notes go below the end marker.
//! Tempt with Immortality {4}{B}
//! Sorcery
//!
//! Tempting offer — Return a creature card from your graveyard to the battlefield. Each opponent
//! may return a creature card from their graveyard to the battlefield. For each opponent who does,
//! return a creature card from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_CREATURE_CARDS: Objects = cards_in(Zone::Graveyard, &Players::You, creature());

/// The opponents who have a creature card to return: nobody else can accept the offer (see CR
/// 608.2d).
const OPPONENTS_WHO_CAN: Players =
    Players::Who(&Players::EachOpponent, &exists(&YOUR_CREATURE_CARDS));

/// "Return a creature card from your graveyard to the battlefield."
static RETURN_YOURS: Effect = sequence(&[
    choose(
        you(),
        YOUR_CREATURE_CARDS,
        Prompt::new(Purpose::Choose)
            .most(1)
            .places(Place::Battlefield, Place::None),
    ),
    return_to_battlefield(those()),
]);

pub static CARD: CardDef = Printed::TemptWithImmortality
    .abilities(&[Ability::spell().effect(&sequence(&[
        RETURN_YOURS,
        offer_each(
            OPPONENTS_WHO_CAN,
            &sequence(&[
                choose(
                    that_player(),
                    cards_in(Zone::Graveyard, &Players::ThatPlayer, creature()),
                    Prompt::new(Purpose::Choose)
                        .most(1)
                        .places(Place::Battlefield, Place::None),
                ),
                return_to_battlefield(those()),
            ]),
            &RETURN_YOURS,
        ),
    ]))])
    .flavor_words(&[FlavorWord::new(0, "Tempting offer")])
    .card();
