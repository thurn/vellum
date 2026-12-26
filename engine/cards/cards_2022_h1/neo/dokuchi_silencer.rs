// Generated from the card store by `just card header`: notes go below the end marker.
//! Dokuchi Silencer {1}{B}
//! Creature — Human Ninja, 2/1
//!
//! Ninjutsu {1}{B} ({1}{B}, Return an unblocked attacker you control to hand: Put this card onto
//! the battlefield from your hand tapped and attacking.)
//! Whenever this creature deals combat damage to a player, you may discard a creature card. When
//! you do, destroy target creature or planeswalker that player controls.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DokuchiSilencer
    .abilities(&[
        Ability::ninjutsu(mana("{1}{B}")),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            may_choose(
                you(),
                cards_in(Zone::Hand, &you(), Filter::Types(Types::CREATURE)),
                Prompt::new(Purpose::Discard).most(1),
            ),
            discard_cards(those()),
            reflexive(Condition::Did, 2),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::AnyOf(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Types(Types::PLANESWALKER),
                    ]),
                )
                .that_player_controls(),
            )
            .effect(&destroy(target())),
    ])
    .card();
