// Generated from the card store by `just card header`: notes go below the end marker.
//! Mourner's Surprise {1}{B}
//! Sorcery
//!
//! Return up to one target creature card from your graveyard to your hand. Create a 1/1 red
//! Mercenary creature token with "{T}: Target creature you control gets +1/+0 until end of turn.
//! Activate only as a sorcery."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The 1/1 red Mercenary creature token.
static MERCENARY: CardDef = Token::MercenaryToken
    .abilities(&[Ability::activated(Cost::TAP)
        .as_a_sorcery()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))])
    .card();

pub static CARD: CardDef = Printed::MournersSurprise
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to_one(
            TargetKind::GraveyardCard,
            Filter::All(&[creature(), yours()]),
        ))
        .effect(&sequence(&[
            return_to_hand(target()),
            create_tokens(you(), &MERCENARY, 1),
        ]))])
    .card()
    .creating(&[&MERCENARY]);
