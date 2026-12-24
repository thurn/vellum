// Generated from the card store by `just card header`: notes go below the end marker.
//! Riling Dawnbreaker {4}{W}
//! Creature — Dragon, 3/4
//!
//! Flying, vigilance
//! At the beginning of combat on your turn, another target creature you control gets +1/+0 until
//! end of turn.
//!
//! Signaling Roar {1}{W}
//! Sorcery — Omen
//!
//! Create a 2/2 white Soldier creature token. (Then shuffle this card into its owner's library.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Riling Dawnbreaker // Signaling Roar
static SOLDIER: CardDef = Token::SoldierTokenW22.card();

pub static CARD: CardDef = card_with_shape(
    Card::RilingDawnbreaker,
    PrintedShape::RilingDawnbreaker,
    &[
        Printed::RilingDawnbreaker
            .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
            .abilities(&[Ability::triggered(&Trigger::step(
                TurnStep::BeginningOfCombat,
                Players::You,
            ))
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(1, 0)],
                Duration::EndOfTurn,
            ))]),
        Printed::SignalingRoar.abilities(&[Ability::spell().effect(&create_tokens(
            you(),
            &SOLDIER,
            1,
        ))]),
    ],
)
.creating(&[&SOLDIER]);
