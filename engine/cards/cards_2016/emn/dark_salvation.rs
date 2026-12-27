// Generated from the card store by `just card header`: notes go below the end marker.
//! Dark Salvation {X}{X}{B}
//! Sorcery
//!
//! Target player creates X 2/2 black Zombie creature tokens, then up to one target creature gets
//! -1/-1 until end of turn for each Zombie that player controls.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Dark Salvation
static ZOMBIE: CardDef = Token::ZombieTokenB22.card();

/// "Each Zombie that player controls", counted after the tokens are created.
static ZOMBIES: Amount = Amount::Count(&permanents_controlled_by(
    &const { target_player() },
    Filter::Subtype(Subtype::Zombie),
));

pub static CARD: CardDef = Printed::DarkSalvation
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::player(),
            TargetSpec::up_to_one(TargetKind::Permanent, creature()),
        ])
        .effect(&sequence(&[
            create_tokens_arriving(target_player(), &ZOMBIE, Amount::X, Arrival::NONE),
            modify(
                nth_target(1),
                &[Modification::minus_pt_by(&ZOMBIES, &ZOMBIES)],
                Duration::EndOfTurn,
            ),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card()
    .creating(&[&ZOMBIE]);
