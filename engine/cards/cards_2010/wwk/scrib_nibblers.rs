// Generated from the card store by `just card header`: notes go below the end marker.
//! Scrib Nibblers {2}{B}
//! Creature — Rat, 1/1
//!
//! {T}: Exile the top card of target player's library. If it's a land card, you gain 1 life.
//! Landfall — Whenever a land you control enters, you may untap this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ScribNibblers
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                exile(top_of_library(&target_player(), 1)),
                if_then(
                    Condition::Is(those(), Filter::Types(Types::LAND)),
                    &gain_life(you(), 1),
                ),
            ])),
        Ability::triggered(&TRIGGER_0)
            .landfall()
            .effect(&may(you(), &Effect::Untap(this()))),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
