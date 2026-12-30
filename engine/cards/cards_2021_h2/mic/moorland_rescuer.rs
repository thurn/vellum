// Generated from the card store by `just card header`: notes go below the end marker.
//! Moorland Rescuer {5}{W}
//! Creature — Human Knight, 4/4
//!
//! When this creature dies, return any number of other creature cards with total power X or less
//! from your graveyard to the battlefield, where X is this creature's power. Exile this card.
// End of the generated card header.

use crate::prelude::*;

/// "Other creature cards from your graveyard".
static OTHERS: Objects = Objects::Other(&cards_in(
    Zone::Graveyard,
    &Players::You,
    Filter::Types(Types::CREATURE),
));

pub static CARD: CardDef = Printed::MoorlandRescuer
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .where_x()
        .effect(&sequence(&[
            Effect::Choice(ChoiceEffect::ReturnWithinPower {
                among: &OTHERS,
                most: Amount::Power(Objects::This),
            }),
            exile(that_card_from_your_graveyard()),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
