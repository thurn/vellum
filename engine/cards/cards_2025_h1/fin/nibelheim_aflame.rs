// Generated from the card store by `just card header`: notes go below the end marker.
//! Nibelheim Aflame {2}{R}{R}
//! Sorcery
//!
//! Choose target creature you control. It deals damage equal to its power to each other creature.
//! If this spell was cast from a graveyard, discard your hand and draw four cards.
//! Flashback {5}{R}{R} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "It deals damage equal to its power to each other creature."
static BLAZE: Effect = Effect::Damage(DamageInstruction::DealDamageFrom {
    from: target(),
    to: &Recipients::Permanents(permanents(Filter::All(&[
        creature(),
        Filter::Not(&Filter::OneOf(&target())),
    ]))),
    amount: Amount::Power(target()),
});

/// "Discard your hand and draw four cards."
static NEW_HAND: Effect = sequence(&[
    Effect::Discard {
        player: you(),
        count: Amount::Count(&hand_of(&Players::You)),
    },
    draw(you(), 4),
]);

pub static CARD: CardDef = Printed::NibelheimAflame
    .casting(&[CastingOption::Flashback {
        cost: mana("{5}{R}{R}"),
        parts: &[],
    }])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(creature_you_control()))
        .effect(&sequence(&[
            BLAZE,
            if_then(
                Condition::CastFrom(Objects::This, Zone::Graveyard),
                &NEW_HAND,
            ),
        ]))])
    .card();
