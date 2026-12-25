// Generated from the card store by `just card header`: notes go below the end marker.
//! Fall of the First Civilization {2}{W}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — You and target opponent each draw two cards.
//! II — Exile target artifact an opponent controls.
//! III — Each player chooses three nonland permanents they control. Destroy all other nonland
//! permanents.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static NONLAND_PERMANENTS: Objects = permanents(nonland());

pub static CARD: CardDef = Printed::FallOfTheFirstCivilization
    .abilities(&[
        Ability::chapter(1)
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[draw(you(), 2), draw(target_player(), 2)])),
        Ability::chapter(2)
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::EachOpponent),
            ])))
            .effect(&exile(target())),
        Ability::chapter(3).effect(&sequence(&[
            for_each_player(
                each_player(),
                &choose_cards_among(
                    that_player(),
                    permanents_controlled_by(&that_player(), nonland()),
                    3,
                ),
            ),
            destroy(except_those(&NONLAND_PERMANENTS)),
        ])),
    ])
    .card();
