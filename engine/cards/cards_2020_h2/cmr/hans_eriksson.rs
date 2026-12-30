// Generated from the card store by `just card header`: notes go below the end marker.
//! Hans Eriksson {2}{R}{G}
//! Legendary Creature — Human Scout, 1/4
//!
//! Whenever Hans Eriksson attacks, reveal the top card of your library. If it's a creature card,
//! put it onto the battlefield tapped and attacking defending player or a planeswalker they
//! control. Otherwise, put that card into your hand. When you put a creature card onto the
//! battlefield this way, it fights Hans Eriksson.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use vellum_card::Defenders;

use crate::prelude::*;

pub static CARD: CardDef = Printed::HansEriksson
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS).effect(&sequence(&[
            reveal(top_of_library(&Players::You, 1)),
            if_else(
                Condition::Is(those(), creature()),
                &put_onto_battlefield(&PutOnto {
                    tapped: true,
                    attacking: Some(Attacking::Players(Defenders::DefendingPlayer)),
                    ..onto_battlefield(those())
                }),
                &return_to_hand(those()),
            ),
            reflexive_carrying_objects(Condition::Is(those(), creature()), 1, &Objects::Those),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&fight(Objects::Carried, this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HANS: &str = Card::HansEriksson;
    const LIONS: &str = Card::SavannahLions;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Hans Eriksson fights the creature his attack puts onto the battlefield")
                .battlefield(P0, &[HANS])
                .library(P0, &[LIONS])
                .actions(&[
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(HANS),
                    Resolve,
                    Resolve,
                    ME.has(Zone::Graveyard, LIONS, 1),
                    ME.has(Zone::Battlefield, HANS, 1),
                ]),
        ];
}
