// Generated from the card store by `just card header`: notes go below the end marker.
//! Kabira Evangel {2}{W}
//! Creature — Human Cleric Ally, 2/3
//!
//! Whenever this creature or another Ally you control enters, you may choose a color. If you do,
//! Allies you control gain protection from the chosen color until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Ally),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::KabiraEvangel
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&sequence(&[
        may(you(), &choose_value(you(), ChosenKind::Color)),
        if_then(
            Condition::Did,
            &modify(
                permanents(Filter::All(&[
                    Filter::Whose(&Players::You),
                    Filter::Subtype(Subtype::Ally),
                ])),
                &[Modification::AddProtection(Protection::ChosenColor)],
                Duration::EndOfTurn,
            ),
        ),
    ]))])
    .card();
