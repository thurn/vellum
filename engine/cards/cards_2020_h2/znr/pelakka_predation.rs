// Generated from the card store by `just card header`: notes go below the end marker.
//! Pelakka Predation {2}{B}
//! Sorcery
//!
//! Target opponent reveals their hand. You choose a card from it with mana value 3 or greater. That
//! player discards that card.
//!
//! Pelakka Caverns
//! Land
//!
//! This land enters tapped.
//! {T}: Add {B}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::PelakkaPredation,
    PrintedShape::PelakkaPredation,
    &[
        Printed::PelakkaPredation.abilities(&[Ability::spell()
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                reveal(hand_of(&target_player())),
                choose(
                    you(),
                    cards_in(
                        Zone::Hand,
                        &target_player(),
                        Filter::stat(Stat::ManaValue, Comparison::AtLeast, StatValue::Number(3)),
                    ),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                discard_cards(those()),
            ]))]),
        Printed::PelakkaCaverns.abilities(&[
            Ability::replacing(&Replacement::ENTERS_TAPPED),
            Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        ]),
    ],
);
