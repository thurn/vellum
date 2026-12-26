// Generated from the card store by `just card header`: notes go below the end marker.
//! Dakkon, Shadow Slayer {W}{U}{B}
//! Legendary Planeswalker — Dakkon, loyalty 0
//!
//! Dakkon enters with a number of loyalty counters on him equal to the number of lands you control.
//! +1: Surveil 2.
//! −3: Exile target creature.
//! −6: You may put an artifact card from your hand or graveyard onto the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DakkonShadowSlayer
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Loyalty,
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ]))),
        )),
        Ability::activated(Cost::loyalty(1)).effect(&surveil(you(), 2)),
        Ability::activated(Cost::loyalty(-3))
            .target(&TargetSpec::creature())
            .effect(&exile(target())),
        Ability::activated(Cost::loyalty(-6)).effect(&sequence(&[
            may_choose(
                you(),
                Objects::And(
                    &cards_in(Zone::Hand, &Players::You, Filter::Types(Types::ARTIFACT)),
                    &cards_in(
                        Zone::Graveyard,
                        &Players::You,
                        Filter::Types(Types::ARTIFACT),
                    ),
                ),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&onto_battlefield_under(those(), Players::You)),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
