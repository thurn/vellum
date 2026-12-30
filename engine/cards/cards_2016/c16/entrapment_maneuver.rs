// Generated from the card store by `just card header`: notes go below the end marker.
//! Entrapment Maneuver {3}{W}
//! Instant
//!
//! Target player sacrifices an attacking creature of their choice. You create X 1/1 white Soldier
//! creature tokens, where X is that creature's toughness.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Entrapment Maneuver
static SOLDIER: CardDef = Token::SoldierTokenW11.card();

pub static CARD: CardDef = Printed::EntrapmentManeuver
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            sacrifice_chosen(
                target_player(),
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
                1,
            ),
            create_tokens_arriving(
                you(),
                &SOLDIER,
                Amount::Toughness(Objects::Sacrificed),
                Arrival::NONE,
            ),
        ]))])
    .wordings(&[Wording::of(0).says_you()])
    .card()
    .creating(&[&SOLDIER]);
