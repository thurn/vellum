// Generated from the card store by `just card header`: notes go below the end marker.
//! Kishla Trawlers {2}{U}
//! Creature — Human Citizen, 3/2
//!
//! When this creature enters, you may exile a creature card from your graveyard. When you do,
//! return target instant or sorcery card from your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static EXILE_A_CREATURE_CARD: Effect = sequence(&[
    may_choose(
        you(),
        cards_in(Zone::Graveyard, &Players::You, creature()),
        Prompt::new(Purpose::Choose).most(1),
    ),
    exile(those()),
    reflexive(Condition::Did, 1),
]);

pub static CARD: CardDef = Printed::KishlaTrawlers
    .abilities(&[
        when_enters(&EXILE_A_CREATURE_CARD),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                instant_or_sorcery(),
                Filter::Whose(&Players::You),
            ])))
            .effect(&return_to_hand(target())),
    ])
    .card();
