// Generated from the card store by `just card header`: notes go below the end marker.
//! Chandra Ablaze {4}{R}{R}
//! Legendary Planeswalker — Chandra, loyalty 5
//!
//! +1: Discard a card. If a red card is discarded this way, Chandra deals 4 damage to any target.
//! −2: Each player discards their hand, then draws three cards.
//! −7: Cast any number of red instant and/or sorcery cards from your graveyard without paying their
//! mana costs.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const RED_INSTANT_OR_SORCERY: Filter = Filter::All(&[
    Filter::Colors(Colors::RED),
    Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
]);

pub static CARD: CardDef = Printed::ChandraAblaze
    .abilities(&[
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::any_target())
            .effect(&sequence(&[
                discard(you(), 1),
                if_then(
                    Condition::Is(Objects::Discarded, Filter::Colors(Colors::RED)),
                    &deal_damage_to_any_target(4),
                ),
            ])),
        Ability::activated(Cost::loyalty(-2)).effect(&sequence(&[
            discard_cards(hand_of(&each_player())),
            draw(each_player(), 3),
        ])),
        Ability::activated(Cost::loyalty(-7)).effect(&may_cast_up_to_on(
            you(),
            Objects::InZoneOf {
                zone: Zone::Graveyard,
                players: &Players::You,
                filter: RED_INSTANT_OR_SORCERY,
            },
            &CastTerms::FREE,
            u8::MAX,
        )),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Then])])
    .card();
