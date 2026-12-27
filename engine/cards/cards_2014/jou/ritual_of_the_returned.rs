// Generated from the card store by `just card header`: notes go below the end marker.
//! Ritual of the Returned {3}{B}
//! Instant
//!
//! Exile target creature card from your graveyard. Create a black Zombie creature token. Its power
//! is equal to that card's power and its toughness is equal to that card's toughness.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ZOMBIE: CardDef = Token::ZombieTokenBXXCreatureZombie.card();

pub static CARD: CardDef = Printed::RitualOfTheReturned
    .abilities(&[Ability::spell()
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            creature(),
            yours(),
        ])))
        .effect(&sequence(&[
            exile(target()),
            Effect::Bring(Bring::TokenWithStats {
                token: &ZOMBIE,
                from: target(),
            }),
        ]))])
    .card()
    .creating(&[&ZOMBIE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("The Zombie has the exiled card's unequal power and toughness")
                .hand(P0, &[Card::RitualOfTheReturned])
                .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp, Card::Swamp])
                .graveyard(P0, &[Prop::Flier])
                .actions(&[
                    ME.casts(Card::RitualOfTheReturned),
                    Resolve,
                    ME.has(Zone::Exile, Prop::Flier, 1),
                    ME.token_pt("Zombie Token", 3, 1),
                ]),
        ];
}
