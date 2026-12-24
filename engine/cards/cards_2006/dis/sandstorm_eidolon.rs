// Generated from the card store by `just card header`: notes go below the end marker.
//! Sandstorm Eidolon {3}{R}
//! Creature — Spirit, 2/2
//!
//! {R}, Sacrifice this creature: Target creature can't block this turn.
//! Whenever you cast a multicolored spell, you may return this card from your graveyard to your
//! hand.
// End of the generated card header.
// Provisional (unread e0fd8698d87d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SandstormEidolon
    .abilities(&[
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::creature())
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            )),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Multicolored))
            .in_graveyard()
            .effect(&may(you(), &return_to_hand(this()))),
    ])
    .card();
