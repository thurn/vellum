// Generated from the card store by `just card header`: notes go below the end marker.
//! Planeswalker's Mischief {2}{U}
//! Enchantment
//!
//! {3}{U}: Target opponent reveals a card at random from their hand. If it's an instant or sorcery
//! card, exile it. You may cast it without paying its mana cost for as long as it remains exiled.
//! At the beginning of the next end step, if you haven't cast it, return it to its owner's hand.
//! Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlaneswalkersMischief
    .abilities(&[
        Ability::activated(Cost::mana(mana("{3}{U}")))
            .as_a_sorcery()
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                choose_at_random(hand_of(&target_player())),
                reveal(those()),
                if_then(
                    Condition::Is(those(), Filter::Types(Types::INSTANT.union(Types::SORCERY))),
                    &sequence(&[
                        exile(those()),
                        permit_cast(you(), those(), Duration::Indefinite, CastTerms::FREE),
                        delay_with(1, those()),
                    ]),
                ),
            ])),
        // "If you haven't cast it": a card that was cast is no longer in exile.
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .only_if(&exists(&Objects::All {
                zone: Zone::Exile,
                filter: Filter::OneOf(&Objects::Carried),
            }))
            .effect(&return_to_hand(carried_object())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MISCHIEF: &str = Card::PlaneswalkersMischief;
    const ISLAND: &str = Card::Island;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("A card you do not cast goes back at the next end step")
            .battlefield(P0, &[MISCHIEF, ISLAND, ISLAND, ISLAND, ISLAND])
            .hand(P1, &[Prop::Sorcery])
            .actions(&[
                ME.activates(MISCHIEF, 0),
                Resolve,
                THEM.has(Zone::Exile, Prop::Sorcery, 1),
                advance_to(1, TurnStep::End),
                stack(1),
                Resolve,
                THEM.has(Zone::Hand, Prop::Sorcery, 1),
            ]),
        Scenario::new("Nothing triggers at the end step once you have cast the card")
            .battlefield(P0, &[MISCHIEF, ISLAND, ISLAND, ISLAND, ISLAND])
            .battlefield(P1, &[Prop::Vanilla])
            .hand(P1, &[Prop::Sorcery])
            .actions(&[
                ME.activates(MISCHIEF, 0),
                Resolve,
                ME.casts(Prop::Sorcery),
                Resolve,
                advance_to(1, TurnStep::End),
                stack(0),
                THEM.has(Zone::Graveyard, Prop::Sorcery, 1),
            ]),
    ];
}
