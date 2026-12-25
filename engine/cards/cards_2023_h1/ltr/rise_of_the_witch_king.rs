// Generated from the card store by `just card header`: notes go below the end marker.
//! Rise of the Witch-king {2}{B}{G}
//! Sorcery
//!
//! Each player sacrifices a creature of their choice. If you sacrificed a creature this way, you
//! may return another permanent card from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static PERMANENT_CARD: Filter = Filter::Types(Types::PERMANENT);

pub static CARD: CardDef = Printed::RiseOfTheWitchKing
    .abilities(&[Ability::spell().effect(&sequence(&[
        sacrifice_chosen(each_player(), creature(), 1),
        if_then(
            Condition::Compare(
                Amount::ThoseOf(Players::You),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            &sequence(&[
                may_choose(
                    you(),
                    except_those_of(
                        &cards_in(Zone::Graveyard, &Players::You, PERMANENT_CARD),
                        &Players::You,
                    ),
                    Prompt::new(Purpose::Choose)
                        .most(1)
                        .places(Place::Battlefield, Place::None),
                ),
                return_to_battlefield(those()),
            ]),
        ),
    ]))])
    .card();
