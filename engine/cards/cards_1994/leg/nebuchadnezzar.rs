// Generated from the card store by `just card header`: notes go below the end marker.
//! Nebuchadnezzar {3}{U}{B}
//! Legendary Creature — Human Wizard, 3/3
//!
//! {X}, {T}: Choose a card name. Target opponent reveals X cards at random from their hand. Then
//! that player discards all cards with that name revealed this way. Activate only during your turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Nebuchadnezzar
    .abilities(
        &[Ability::activated(Cost::of(mana("{X}"), &[CostPart::TAP]))
            .during_your_turn()
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                choose_value(you(), ChosenKind::CardName),
                choose_random_up_to(hand_of(&target_player()), Amount::X),
                reveal(those()),
                discard_cards(matching(
                    &Objects::Those,
                    Filter::Chosen(ChosenKind::CardName),
                )),
            ]))],
    )
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
