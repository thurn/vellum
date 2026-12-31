//! Sticker sheet 46, "Elemental Time Flamingo".
//!
//! {TK}{TK} — Exile this permanent: You may cast target nonland card from your graveyard this turn.
//! {TK}{TK}{TK}{TK} — Whenever a creature you control dies, each opponent loses 1 life and you gain
//! 1 life.

use super::prelude::*;
use vellum_card::Subject;

const DIES: Trigger = Trigger::of(
    TriggerEvent::Dies,
    Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static SHEET: SheetEntry = SheetEntry::new(
    &[Ability::activated(Cost::of_parts(&[CostPart::EXILE]))
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            Filter::Not(&Filter::Types(Types::LAND)),
            yours(),
        ])))
        .effect(&permit_cast(
            you(),
            target(),
            Duration::EndOfTurn,
            CastTerms::PLAIN,
        ))],
    &[Ability::triggered(&DIES)
    .effect(&sequence(&[
        lose_life(each_opponent(), 1),
        gain_life(you(), 1),
    ]))],
);
