// Generated from the card store by `just card header`: notes go below the end marker.
//! Fishing Gear {3}
//! Artifact — Equipment
//!
//! Whenever equipped creature deals combat damage to a player, exile the top card of that player's
//! library. If it's a permanent card, you may put it onto the battlefield under your control. If
//! you don't, create a 1/1 blue Fish creature token.
//! Equip {2}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static FISH: CardDef = Token::FishToken.card();

pub static CARD: CardDef = Printed::FishingGear
    .abilities(&[
        Ability::triggered(&Trigger::deals_damage(
            vellum_card::Subject::AttachedTo,
            vellum_card::Dealing::Combat,
            vellum_card::DealtTo::Player,
        ))
        .effect(&sequence(&[
            exile(top_of_library(&that_player(), 1)),
            if_else(
                Condition::Is(those(), Filter::Types(Types::PERMANENT)),
                &sequence(&[
                    may(
                        you(),
                        &put_onto_battlefield(&onto_battlefield_under(those(), you())),
                    ),
                    if_then(
                        Condition::Not(&Condition::Did),
                        &create_tokens(you(), &FISH, 1),
                    ),
                ]),
                &create_tokens(you(), &FISH, 1),
            ),
        ])),
        Ability::equip(mana("{2}")),
    ])
    .card()
    .creating(&[&FISH]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
