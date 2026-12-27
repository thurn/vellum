// Generated from the card store by `just card header`: notes go below the end marker.
//! Tibalt, the Fiend-Blooded {R}{R}
//! Legendary Planeswalker — Tibalt, loyalty 2
//!
//! +1: Draw a card, then discard a card at random.
//! −4: Tibalt deals damage equal to the number of cards in target player's hand to that player.
//! −6: Gain control of all creatures until end of turn. Untap them. They gain haste until end of
//! turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THEY_GAIN_HASTE: Effect = modify(
    those(),
    &[Modification::AddKeywords(Keywords::HASTE)],
    Duration::EndOfTurn,
);

pub static CARD: CardDef = Printed::TibaltTheFiendBlooded
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&sequence(&[
            draw(you(), 1),
            discard_at_random(you(), Amount::Fixed(1)),
        ])),
        Ability::activated(Cost::loyalty(-4))
            .target(&TargetSpec::player())
            .effect(&Effect::DealDamage {
                to: Recipients::Players(target_player()),
                amount: Amount::Count(&hand_of(&target_player())),
            }),
        Ability::activated(Cost::loyalty(-6)).effect(&sequence(&[
            modify(
                permanents(creature()),
                &[Modification::Control],
                Duration::EndOfTurn,
            ),
            Effect::Untap(those()),
            THEY_GAIN_HASTE,
        ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
