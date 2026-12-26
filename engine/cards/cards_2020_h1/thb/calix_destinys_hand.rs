// Generated from the card store by `just card header`: notes go below the end marker.
//! Calix, Destiny's Hand {2}{G}{W}
//! Legendary Planeswalker — Calix, loyalty 4
//!
//! +1: Look at the top four cards of your library. You may reveal an enchantment card from among
//! them and put that card into your hand. Put the rest on the bottom of your library in a random
//! order.
//! −3: Exile target creature or enchantment you don't control until target enchantment you control
//! leaves the battlefield.
//! −7: Return all enchantment cards from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Target creature or enchantment you don't control", then "target enchantment you control".
const EXILED_AND_ANCHOR: &[TargetSpec] = &[
    TargetSpec::permanent(Filter::All(&[
        Filter::Types(Types::CREATURE.union(Types::ENCHANTMENT)),
        Filter::Not(&Filter::Whose(&Players::You)),
    ])),
    TargetSpec::permanent(Filter::All(&[Filter::Types(Types::ENCHANTMENT), yours()])),
];

pub static CARD: CardDef = Printed::CalixDestinysHand
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&dig(
            you(),
            4,
            Taken::Choose(&may_reveal_into_hand(Filter::Types(Types::ENCHANTMENT))),
            LibraryOrder::Random,
        )),
        Ability::activated(Cost::loyalty(-3))
            .targeting(EXILED_AND_ANCHOR)
            .effect(&exile_until_leaves(target(), nth_target(1))),
        Ability::activated(Cost::loyalty(-7)).effect(&return_to_battlefield(cards_in(
            Zone::Graveyard,
            &you(),
            Filter::Types(Types::ENCHANTMENT),
        ))),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Card))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CALIX: &str = Card::CalixDestinysHand;

    /// Calix can exile the opponent's creature until Glorious Anthem leaves, and the opponent can
    /// destroy the Anthem.
    const fn anchored(name: &'static str) -> Scenario {
        Scenario::new(name)
            .interaction(&[Card::GloriousAnthem, Card::Disenchant])
            .battlefield(P0, &[CALIX, Card::GloriousAnthem])
            .battlefield(P1, &[Prop::GreenCreature, Card::Plains, Card::Plains])
            .hand(P1, &[Card::Disenchant])
    }

    pub const SCENARIOS: &[Scenario] = &[
        // It returns as the enchantment leaves, though Calix is still there.
        anchored("The creature Calix exiled returns when the enchantment leaves").actions(&[
            ME.activates(CALIX, 1),
            Resolve,
            THEM.has(Zone::Exile, Prop::GreenCreature, 1),
            ME.has_loyalty(CALIX, 1),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(Card::Disenchant),
            Resolve,
            ME.has(Zone::Graveyard, Card::GloriousAnthem, 1),
            THEM.controls(Prop::GreenCreature, 1),
            ME.controls(CALIX, 1),
        ]),
        // Its ruling: the creature isn't exiled if the enchantment has left by then.
        anchored("Calix exiles nothing if the enchantment left before the ability resolved")
            .actions(&[
                ME.activates(CALIX, 1),
                THEM.casts(Card::Disenchant),
                Resolve,
                THEM.controls(Prop::GreenCreature, 1),
                THEM.has(Zone::Exile, Prop::GreenCreature, 0),
            ]),
    ];
}
