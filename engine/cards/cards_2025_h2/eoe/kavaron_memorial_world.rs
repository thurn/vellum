// Generated from the card store by `just card header`: notes go below the end marker.
//! Kavaron, Memorial World
//! Land — Planet
//!
//! This land enters tapped.
//! {T}: Add {R}.
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Planet. Station only as a sorcery.)
//! 12+ | {1}{R}, {T}, Sacrifice a land: Create a 2/2 colorless Robot artifact creature token, then
//! creatures you control get +1/+0 and gain haste until end of turn.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Kavaron, Memorial World
static ROBOT: CardDef = Token::RobotTokenC22.card();

pub static CARD: CardDef = Printed::KavaronMemorialWorld
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<12>(&[Modification::grant(0)])),
    ])
    .grants(&[Ability::activated(Cost::of(
        mana("{1}{R}"),
        &[CostPart::TAP, CostPart::sacrifice(land())],
    ))
    .effect(&sequence(&[
        create_tokens(you(), &ROBOT, 1),
        modify(
            permanents(creature_you_control()),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::HASTE),
            ],
            Duration::EndOfTurn,
        ),
    ]))])
    .card()
    .creating(&[&ROBOT]);
