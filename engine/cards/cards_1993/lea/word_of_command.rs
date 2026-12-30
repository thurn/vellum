// Generated from the card store by `just card header`: notes go below the end marker.
//! Word of Command {B}{B}
//! Instant
//!
//! Look at target opponent's hand and choose a card from it. You control that player until Word of
//! Command finishes resolving. The player plays that card if able. While doing so, the player can
//! activate mana abilities only if they're from lands that player controls and only if mana they
//! produce is spent to activate other mana abilities of lands the player controls and/or to play
//! that card. If the chosen card is cast as a spell, you control the player while that spell is
//! resolving.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WordOfCommand
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            look_at(you(), hand_of(&target_player())),
            choose(
                you(),
                cards_in(Zone::Hand, &target_player(), Filter::Any),
                Prompt::new(Purpose::Look).most(1),
            ),
            control_player_until_resolved(target_player()),
            must_play_with_lands_mana(target_player(), those()),
            control_player_as_it_resolves(target_player()),
        ]))])
    .card();
