// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcane Bombardment {4}{R}{R}
//! Enchantment
//!
//! Whenever you cast your first instant or sorcery spell each turn, exile an instant or sorcery
//! card at random from your graveyard. Then copy each card exiled with this enchantment. You may
//! cast any number of the copies without paying their mana costs.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcaneBombardment
    .abilities(&[Ability::triggered(
        &Trigger::casts(Players::You, instant_or_sorcery())
            .numbered(CastNumber::ByCasterMatching(1)),
    )
    .effect(&sequence(&[
        choose_at_random(cards_in(
            Zone::Graveyard,
            &Players::You,
            instant_or_sorcery(),
        )),
        exile_linked(those()),
        may_cast_any_number_of_copies(you(), exiled_with_this(), &CastTerms::FREE),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BOMBARDMENT: &str = Card::ArcaneBombardment;

    pub const SCENARIOS: &[Scenario] = &[
        // The only card in the graveyard is the one that "at random" can exile. Its copy is cast
        // while the ability resolves, above the spell that triggered it.
        Scenario::new("Arcane Bombardment exiles a card and casts a copy of it")
            .battlefield(P0, &[BOMBARDMENT, Card::Plains])
            .hand(P0, &[Prop::Sorcery])
            .graveyard(P0, &[Prop::Sorcery])
            .battlefield(P1, &[Prop::Vanilla, Prop::FlashCreature])
            .actions(&[
                ME.casts(Prop::Sorcery),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, Prop::Sorcery),
                ME.targets(Prop::FlashCreature),
                Resolve,
                THEM.controls(Prop::FlashCreature, 0),
                THEM.life(23),
                Resolve,
                THEM.controls(Prop::Vanilla, 0),
                THEM.life(26),
                ME.has(Zone::Exile, Prop::Sorcery, 1),
            ]),
    ];
}
