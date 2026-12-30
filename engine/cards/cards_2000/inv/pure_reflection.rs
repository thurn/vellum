// Generated from the card store by `just card header`: notes go below the end marker.
//! Pure Reflection {2}{W}
//! Enchantment
//!
//! Whenever a player casts a creature spell, destroy all Reflections. Then that player creates an
//! X/X white Reflection creature token, where X is the mana value of that spell.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static REFLECTION: CardDef = Token::ReflectionToken
    .abilities(&[Ability::sized_by_x()])
    .card();

/// "That player creates an X/X white Reflection creature token, where X is the mana value of
/// that spell."
static SIZED_REFLECTION: SizedTokens = SizedTokens {
    player: that_player(),
    token: &REFLECTION,
    count: Amount::Fixed(1),
    size: Amount::ManaValue(Objects::TriggeredOn),
};

pub static CARD: CardDef = Printed::PureReflection
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::EachPlayer, creature())).effect(&sequence(&[
            destroy(permanents(Filter::Subtype(Subtype::Reflection))),
            Effect::CreateSizedTokens(&SIZED_REFLECTION),
        ])),
    ])
    .card()
    .creating(&[&REFLECTION]);
