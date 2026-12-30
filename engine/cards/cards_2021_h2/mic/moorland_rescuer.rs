// Generated from the card store by `just card header`: notes go below the end marker.
//! Moorland Rescuer {5}{W}
//! Creature — Human Knight, 4/4
//!
//! When this creature dies, return any number of other creature cards with total power X or less
//! from your graveyard to the battlefield, where X is this creature's power. Exile this card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Other creature cards from your graveyard".
const OTHERS: Objects = Objects::Other(&cards_in(
    Zone::Graveyard,
    &Players::You,
    Filter::Types(Types::CREATURE),
));

pub static CARD: CardDef = Printed::MoorlandRescuer
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .where_x()
        .effect(&sequence(&[
            Effect::Choice(ChoiceEffect::ReturnWithinPower {
                among: OTHERS,
                most: Amount::Power(Objects::This),
            }),
            exile(that_card_from_your_graveyard()),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RESCUER: &str = Card::MoorlandRescuer;
    const BEARS: &str = Card::GrizzlyBears;
    const COURSER: &str = Card::CentaurCourser;

    pub const SCENARIOS: &[Scenario] = &[
        // Its own card is not offered, and the 3/3 is past the total once the 2/2 is chosen.
        Scenario::new("Moorland Rescuer returns other creatures within its power")
            .interaction(&[Card::AshnodsAltar])
            .battlefield(P0, &[RESCUER, Card::AshnodsAltar])
            .graveyard(P0, &[BEARS, COURSER])
            .actions(&[
                ME.activates(Card::AshnodsAltar, 0),
                Resolve,
                ME.picks_up_to(BEARS),
                ME.has(Zone::Battlefield, BEARS, 1),
                ME.has(Zone::Graveyard, COURSER, 1),
                ME.has(Zone::Exile, RESCUER, 1),
            ]),
    ];
}
