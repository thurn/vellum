// Generated from the card store by `just card header`: notes go below the end marker.
//! Cruel Ultimatum {U}{U}{B}{B}{B}{R}{R}
//! Sorcery
//!
//! Target opponent sacrifices a creature of their choice, discards three cards, then loses 5 life.
//! You return a creature card from your graveyard to your hand, draw three cards, then gain 5 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CruelUltimatum
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            sacrifice_chosen(target_player(), Filter::Types(Types::CREATURE), 1),
            discard(target_player(), 3),
            lose_life(target_player(), 5),
            choose(
                you(),
                cards_in(Zone::Graveyard, &you(), Filter::Types(Types::CREATURE)),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
            draw(you(), 3),
            gain_life(you(), 5),
        ]))])
    .card();
