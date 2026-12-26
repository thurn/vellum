// Generated from the card store by `just card header`: notes go below the end marker.
//! Start {2}{W}
//! Instant
//!
//! Create two 1/1 white Warrior creature tokens with vigilance.
//!
//! Finish {2}{B}
//! Sorcery
//!
//! Aftermath (Cast this spell only from your graveyard. Then exile it.)
//! As an additional cost to cast this spell, sacrifice a creature.
//! Destroy target creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static WARRIOR: CardDef = Token::WarriorToken.keywords(Keywords::VIGILANCE).card();

pub static CARD: CardDef = card_with_shape(
    Card::StartFinish,
    PrintedShape::Start,
    &[
        Printed::Start.abilities(&[Ability::spell().effect(&create_tokens(you(), &WARRIOR, 2))]),
        Printed::Finish
            .additional_cost(&[CostPart::sacrifice(creature())])
            .abilities(&[Ability::spell()
                .target(&TargetSpec::creature())
                .effect(&destroy(target()))])
            .casting(&[CastingOption::Aftermath]),
    ],
)
.creating(&[&WARRIOR]);
