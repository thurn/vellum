// Generated from the card store by `just card header`: notes go below the end marker.
//! Here Comes a New Hero! {X}{2}{U}
//! Sorcery
//!
//! Target player draws X cards. Create a token that's a copy of up to one target creature with mana
//! value X or less.
// End of the generated card header.
// Provisional (unread 51658023bf92, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HereComesANewHero
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::player(),
            TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), mana_value_at_most_x()]),
            ),
        ])
        .effect(&sequence(&[
            Effect::Draw {
                player: target_player(),
                count: Amount::X,
            },
            create_copy(you(), nth_target(1)),
        ]))])
    .card();
