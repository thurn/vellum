// Generated from the card store by `just card header`: notes go below the end marker.
//! Flaxen Intruder {G}
//! Creature — Human Berserker, 1/2
//!
//! Whenever this creature deals combat damage to a player, you may sacrifice it. When you do,
//! destroy target artifact or enchantment.
//!
//! Welcome Home {5}{G}{G}
//! Sorcery — Adventure
//!
//! Create three 2/2 green Bear creature tokens. (Then exile this card. You may cast the creature
//! later from exile.)
// End of the generated card header.
// Provisional (unread 90a31b17cf30, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Flaxen Intruder // Welcome Home
static BEAR: CardDef = Token::BearToken.card();

pub static CARD: CardDef = card_with_shape(
    Card::FlaxenIntruder,
    PrintedShape::FlaxenIntruder,
    &[
        Printed::FlaxenIntruder.abilities(&[
            Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
                may(you(), &sacrifice(this())),
                reflexive(Condition::Did, 1),
            ])),
            Ability::triggered(&Trigger::REFLEXIVE)
                .target(&TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::AnyOf(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Types(Types::ENCHANTMENT),
                    ]),
                ))
                .effect(&destroy(target())),
        ]),
        Printed::WelcomeHome.abilities(&[Ability::spell().effect(&create_tokens(you(), &BEAR, 3))]),
    ],
)
.creating(&[&BEAR]);
