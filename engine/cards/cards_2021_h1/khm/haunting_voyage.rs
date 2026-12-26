// Generated from the card store by `just card header`: notes go below the end marker.
//! Haunting Voyage {4}{B}{B}
//! Sorcery
//!
//! Choose a creature type. Return up to two creature cards of that type from your graveyard to the
//! battlefield. If this spell was foretold, return all creature cards of that type from your
//! graveyard to the battlefield instead.
//! Foretell {5}{B}{B} (During your turn, you may pay {2} and exile this card from your hand face
//! down. Cast it on a later turn for its foretell cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const OF_THE_TYPE: Objects = cards_in(
    Zone::Graveyard,
    &Players::You,
    Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Chosen(ChosenKind::CreatureType),
    ]),
);

pub static CARD: CardDef = Printed::HauntingVoyage
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            choose_value(you(), ChosenKind::CreatureType),
            if_else(
                Condition::Paid(CastingKind::Foretell),
                &return_to_battlefield(OF_THE_TYPE),
                &sequence(&[
                    Effect::ChooseCards {
                        player: you(),
                        among: OF_THE_TYPE,
                        count: Amount::Fixed(2),
                        limit: PickLimit::UpTo,
                        prompt: Prompt::new(Purpose::Choose),
                    },
                    return_to_battlefield(those()),
                ]),
            ),
        ])),
        Ability::foretell(),
    ])
    .casting(&[CastingOption::Foretell(mana("{5}{B}{B}"))])
    .card();
