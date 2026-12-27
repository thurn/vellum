// Generated from the card store by `just card header`: notes go below the end marker.
//! Pick the Brain {2}{B}
//! Sorcery
//!
//! Target opponent reveals their hand. You choose a nonland card from it and exile that card.
//! Delirium — If there are four or more card types among cards in your graveyard, search that
//! player's graveyard, hand, and library for any number of cards with the same name as the exiled
//! card, exile those cards, then that player shuffles.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DELIRIUM: Condition = Condition::Compare(
    Amount::CardTypesAmong(&graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(4),
);

pub static CARD: CardDef = Printed::PickTheBrain
    .flavor_words(&[FlavorWord::last(0, "Delirium")])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            reveal(hand_of(&target_player())),
            choose(
                you(),
                cards_in(Zone::Hand, &target_player(), nonland()),
                Prompt::new(Purpose::Choose).most(1),
            ),
            exile(those()),
            if_then(
                DELIRIUM,
                &search_zones(
                    you(),
                    &target_player(),
                    &[Zone::Graveyard, Zone::Hand, Zone::Library],
                    Filter::SameNameAs(&Objects::ExiledThisWay),
                    Found::Exile,
                ),
            ),
        ]))])
    .wordings(&[Wording::of(0)
        .says_you_at(&[1])
        .joined(&[Join::Stop, Join::And, Join::Stop, Join::Then])
        .refers(&[
            (0, Reference::It),
            (1, Reference::That(ReferenceNoun::Card)),
        ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PICK: &str = Card::PickTheBrain;
    const SWAMPS: &[&str] = &[Card::Swamp; 3];
    const FOUR_TYPES: &[&str] = &[Prop::Artifact, Prop::Vanilla, Prop::Instant, Card::Island];

    pub const SCENARIOS: &[Scenario] = &[
        // Only the targeted one of two opponents is searched.
        Scenario::new("Pick the Brain exiles the chosen card's name from one opponent")
            .seats(3)
            .battlefield(P0, SWAMPS)
            .hand(P0, &[PICK])
            .graveyard(P0, FOUR_TYPES)
            .hand(P1, &[Prop::Instant])
            .hand(P2, &[Prop::Instant, Card::Swamp])
            .graveyard(P2, &[Prop::Instant])
            .library(P2, &[Prop::Instant, Card::Swamp])
            .actions(&[
                ME.casts(PICK),
                ME.targets_player(Player(P2)),
                Resolve,
                ME.picks_up_to(Prop::Instant),
                ME.picks_up_to(Prop::Instant),
                Player(P2).has(Zone::Exile, Prop::Instant, 3),
                Player(P2).has(Zone::Hand, Card::Swamp, 1),
                Player(P2).has_cards(Zone::Library, 1),
                THEM.has(Zone::Hand, Prop::Instant, 1),
            ]),
        // With only lands in hand nothing is chosen, and the library is still searched and
        // shuffled.
        Scenario::new("Pick the Brain finds nothing for a hand of lands")
            .battlefield(P0, SWAMPS)
            .hand(P0, &[PICK])
            .graveyard(P0, FOUR_TYPES)
            .hand(P1, &[Card::Swamp])
            .graveyard(P1, &[Prop::Instant])
            .library(P1, &[Prop::Instant])
            .actions(&[
                ME.casts(PICK),
                Resolve,
                THEM.has_cards(Zone::Exile, 0),
                THEM.has_cards(Zone::Hand, 1),
                THEM.has_cards(Zone::Library, 1),
            ]),
    ];
}
