// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood for Bones {3}{B}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice a creature.
//! Return a creature card from your graveyard to the battlefield, then return another creature card
//! from your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_CREATURE_CARDS: Objects = cards_in(Zone::Graveyard, &Players::You, creature());

pub static CARD: CardDef = Printed::BloodForBones
    .additional_cost(&[CostPart::sacrifice(creature())])
    .abilities(&[Ability::spell().effect(&sequence(&[
        choose(
            you(),
            YOUR_CREATURE_CARDS,
            Prompt::new(Purpose::Choose).most(1),
        ),
        put_onto_battlefield(&onto_battlefield(those())),
        choose(
            you(),
            YOUR_CREATURE_CARDS,
            Prompt::new(Purpose::Choose).most(1),
        ),
        return_to_hand(those()),
    ]))])
    .card();
