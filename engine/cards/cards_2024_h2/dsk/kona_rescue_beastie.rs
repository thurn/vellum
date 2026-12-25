// Generated from the card store by `just card header`: notes go below the end marker.
//! Kona, Rescue Beastie {3}{G}
//! Legendary Creature — Beast Survivor, 4/3
//!
//! Survival — At the beginning of your second main phase, if Kona is tapped, you may put a
//! permanent card from your hand onto the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EFFECT: Effect = sequence(&[
    may_choose_hidden(
        you(),
        cards_in(Zone::Hand, &Players::You, Filter::Types(Types::PERMANENT)),
        Prompt::new(Purpose::Look)
            .most(1)
            .places(Place::Battlefield, Place::None),
    ),
    put_onto_battlefield(&PutOnto {
        objects: those(),
        under: None,
        tapped: false,
        linked: false,
        attacking: None,
        counters: &[],
        changed: &[],
        attacking_if: None,
        counters_if: None,
    }),
]);

pub static CARD: CardDef = Printed::KonaRescueBeastie
    .abilities(&[
        Ability::triggered(&Trigger::first_step(TurnStep::PostcombatMain, Players::You))
            .only_if(&Condition::Is(this(), Filter::Tapped))
            .effect(&EFFECT),
    ])
    .flavor_words(&[FlavorWord::new(0, "Survival")])
    .card();
