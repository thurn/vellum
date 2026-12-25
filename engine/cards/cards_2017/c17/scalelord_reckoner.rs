// Generated from the card store by `just card header`: notes go below the end marker.
//! Scalelord Reckoner {3}{W}{W}
//! Creature — Dragon, 4/4
//!
//! Flying
//! Whenever a Dragon you control becomes the target of a spell or ability an opponent controls,
//! destroy target nonland permanent that player controls.
// End of the generated card header.
// Provisional (unread 27352f6c305f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::BecomesTargetOfSpellOrAbility,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Dragon),
        Filter::Whose(&Players::You),
    ])),
)
.whose(Players::EachOpponent);

pub static CARD: CardDef = Printed::ScalelordReckoner
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::LAND)),
            )
            .that_player_controls(),
        )
        .effect(&destroy(target()))])
    .card();
