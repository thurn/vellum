// Generated from the card store by `just card header`: notes go below the end marker.
//! Deadly Brew {B}{G}
//! Sorcery
//!
//! Each player sacrifices a creature or planeswalker of their choice. If you sacrificed a permanent
//! this way, you may return another permanent card from your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static PERMANENT_CARD: Filter = Filter::Types(Types::PERMANENT);

pub static CARD: CardDef = Printed::DeadlyBrew
    .abilities(&[Ability::spell().effect(&sequence(&[
        sacrifice_chosen(
            each_player(),
            Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
            1,
        ),
        if_then(
            Condition::Compare(
                Amount::ThoseOf(Players::You),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            &sequence(&[
                may_choose(
                    you(),
                    // A card of yours that another player sacrificed may be returned.
                    except_those_of(
                        &cards_in(Zone::Graveyard, &Players::You, PERMANENT_CARD),
                        &Players::You,
                    ),
                    Prompt::new(Purpose::Choose)
                        .most(1)
                        .places(Place::Hand, Place::None),
                ),
                return_to_hand(those()),
            ]),
        ),
    ]))])
    .card();
