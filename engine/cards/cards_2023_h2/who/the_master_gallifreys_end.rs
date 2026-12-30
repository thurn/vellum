// Generated from the card store by `just card header`: notes go below the end marker.
//! The Master, Gallifrey's End {2}{B}{R}
//! Legendary Creature — Time Lord Rogue, 4/3
//!
//! Make Them Pay — Whenever a nontoken artifact creature you control dies, you may exile it. If you
//! do, choose an opponent with the most life among your opponents. That player faces a villainous
//! choice — They lose 4 life, or you create a token that's a copy of that card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static MACHINE_DIES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        creature(),
        nontoken(),
        yours(),
    ])),
);

pub static CARD: CardDef = Printed::TheMasterGallifreysEnd
    .abilities(&[Ability::triggered(&MACHINE_DIES).effect(&sequence(&[
        may(you(), &exile(that_card_from_your_graveyard())),
        if_then(
            Condition::Did,
            &sequence(&[
                choose_player_with_most_life(Players::EachOpponent),
                villainous_choice(
                    Players::Chosen,
                    &[lose_life(Players::Chosen, 4), create_copy(you(), those())],
                ),
            ]),
        ),
    ]))])
    .flavor_words(&[FlavorWord::new(0, "Make Them Pay")])
    .card();
