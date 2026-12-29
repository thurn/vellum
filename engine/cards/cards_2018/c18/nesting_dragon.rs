// Generated from the card store by `just card header`: notes go below the end marker.
//! Nesting Dragon {3}{R}{R}
//! Creature — Dragon, 5/4
//!
//! Flying
//! Landfall — Whenever a land you control enters, create a 0/2 red Dragon Egg creature token with
//! defender and "When this token dies, create a 2/2 red Dragon creature token with flying and '{R}:
//! This token gets +1/+0 until end of turn.'"
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LAND_YOU_CONTROL_ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[land(), yours()])),
);

static DRAGON: CardDef = Token::DragonToken
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))],
    )
    .card();

static DRAGON_EGG: CardDef = unprinted_token(
    "Dragon Egg Token",
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Dragon, Subtype::Egg]),
    Colors::RED,
    Some((0, 2)),
)
.keywords(Keywords::DEFENDER)
.abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &DRAGON, 1))])
.card()
.creating(&[&DRAGON]);

pub static CARD: CardDef = Printed::NestingDragon
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&LAND_YOU_CONTROL_ENTERS)
        .landfall()
        .effect(&create_tokens(you(), &DRAGON_EGG, 1))])
    .card()
    .creating(&[&DRAGON_EGG]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
