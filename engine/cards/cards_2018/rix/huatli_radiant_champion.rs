// Generated from the card store by `just card header`: notes go below the end marker.
//! Huatli, Radiant Champion {2}{G}{W}
//! Legendary Planeswalker — Huatli, loyalty 3
//!
//! +1: Put a loyalty counter on Huatli for each creature you control.
//! −1: Target creature gets +X/+X until end of turn, where X is the number of creatures you
//! control.
//! −8: You get an emblem with "Whenever a creature you control enters, you may draw a card."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const CREATURES_YOU_CONTROL: Filter =
    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]);
const CREATURE_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(CREATURES_YOU_CONTROL),
);
static HOW_MANY: Amount = Amount::Count(&permanents(CREATURES_YOU_CONTROL));

pub static EMBLEM: CardDef = card(
    "Huatli, Radiant Champion Emblem",
    &[Face::EMPTY
        .abilities(&[Ability::triggered(&CREATURE_ENTERS).effect(&may(you(), &draw(you(), 1)))])],
);

pub static CARD: CardDef = Printed::HuatliRadiantChampion
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&Effect::AddCounters {
            objects: this(),
            kind: CounterKind::Loyalty,
            count: Amount::Count(&permanents(CREATURES_YOU_CONTROL)),
        }),
        Ability::activated(Cost::loyalty(-1))
            .where_x()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::plus_pt_by(&HOW_MANY, &HOW_MANY)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::loyalty(-8)).effect(&get_emblem(you(), &EMBLEM)),
    ])
    .card()
    .creating(&[&EMBLEM]);
