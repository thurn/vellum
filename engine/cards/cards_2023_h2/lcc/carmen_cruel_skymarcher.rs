// Generated from the card store by `just card header`: notes go below the end marker.
//! Carmen, Cruel Skymarcher {3}{W}{B}
//! Legendary Creature — Vampire Soldier, 2/2
//!
//! Flying
//! Whenever a player sacrifices a permanent, put a +1/+1 counter on Carmen and you gain 1 life.
//! Whenever Carmen attacks, return up to one target permanent card with mana value less than or
//! equal to Carmen's power from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Permanent card with mana value less than or equal to Carmen's power from your graveyard".
static RETURNABLE: TargetSpec = TargetSpec::up_to_one(
    TargetKind::GraveyardCard,
    Filter::All(&[
        Filter::Types(Types::PERMANENT),
        Filter::Whose(&Players::You),
        Filter::stat(Stat::ManaValue, Comparison::AtMost, StatValue::SourcePower),
    ]),
);

pub static CARD: CardDef =
    Printed::CarmenCruelSkymarcher
        .keywords(Keywords::FLYING)
        .abilities(
            &[
                Ability::triggered(
                    &const {
                        Trigger::sacrifices(
                            Players::EachPlayer,
                            vellum_card::Subject::A(Filter::Any),
                        )
                    },
                )
                .effect(&sequence(&[
                    add_counters(this(), CounterKind::PlusOne, 1),
                    gain_life(you(), 1),
                ])),
                Ability::triggered(&Trigger::ATTACKS)
                    .target(&RETURNABLE)
                    .effect(&return_to_battlefield(target())),
            ],
        )
        .wordings(&[Wording::of(0).joined(&[Join::And])])
        .card();
