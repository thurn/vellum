// Generated from the card store by `just card header`: notes go below the end marker.
//! Stray from History {2}{B}
//! Sorcery
//!
//! Choose one —
//! • Rewrite the Past — Return one or two target creature and/or Spacecraft cards from your
//! graveyard to your hand.
//! • Repair the Timeline — Target opponent reveals their hand. You choose a nonland card from it.
//! Exile that card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StrayFromHistory
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &return_to_hand(target()),
            &[TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::AnyOf(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Subtype(Subtype::Spacecraft),
                    ]),
                    Filter::Whose(&Players::You),
                ]),
            )
            .range(1, 2)],
        )
        .costed(ManaCost::NONE, Some("Rewrite the Past")),
        Mode::new(
            &sequence(&[
                reveal(hand_of(&target_player())),
                choose(
                    you(),
                    cards_in(Zone::Hand, &target_player(), nonland()),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                exile(those()),
            ]),
            &[TargetSpec::opponent()],
        )
        .costed(ManaCost::NONE, Some("Repair the Timeline")),
    ]))])
    .card();
