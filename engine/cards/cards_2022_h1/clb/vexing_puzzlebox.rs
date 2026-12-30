// Generated from the card store by `just card header`: notes go below the end marker.
//! Vexing Puzzlebox {3}
//! Artifact
//!
//! Whenever you roll one or more dice, put a number of charge counters on this artifact equal to
//! the result.
//! {T}: Add one mana of any color. Roll a d20.
//! {T}, Remove 100 charge counters from this artifact: Search your library for an artifact card,
//! put that card onto the battlefield, then shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VexingPuzzlebox
    .abilities(&[
        Ability::triggered(&Trigger::dice_kept(Players::You)).effect(&Effect::AddCounters {
            objects: this(),
            kind: CounterKind::Charge,
            count: Amount::Carried,
        }),
        Ability::mana_then(
            Cost::TAP,
            &sequence(&[
                add_mana(you(), ManaSet::any_color(1)),
                Effect::roll_d(20, &[]),
            ]),
        ),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::remove_n(CounterKind::Charge, 100),
        ]))
        .effect(&search(
            you(),
            Filter::Types(Types::ARTIFACT),
            Found::ThatCardOntoBattlefield,
        )),
    ])
    .card();
