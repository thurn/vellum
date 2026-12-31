// Generated from the card store by `just card header`: notes go below the end marker.
//! Creeping Dread {3}{B}
//! Enchantment
//!
//! At the beginning of your upkeep, each player discards a card. Each opponent who discarded a card
//! that shares a card type with the card you discarded loses 3 life. (Players reveal the discarded
//! cards simultaneously.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A card that shares a card type with the card you discarded", of the opponent being asked. A
/// player who had no card to discard leaves nothing to share a type with.
const LIKE_YOURS: Objects = Objects::Matching(
    &Objects::DiscardedBy(&Players::ThatPlayer),
    Filter::SharesCardTypeWith(&Objects::DiscardedBy(&Players::You)),
);

pub static CARD: CardDef = Printed::CreepingDread
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            discard(each_player(), 1),
            for_each_player(
                each_opponent(),
                &if_then(exists(&LIKE_YOURS), &lose_life(that_player(), 3)),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
Scenario::new("Creeping Dread takes life only from opponents whose discard shares a type with its controller's")
    .interaction(&[Card::BoneSaw])
    .at(1, P0, TurnStep::Untap)
    .seats(4)
    .life(P0, 40)
    .battlefield(P0, &[Card::CreepingDread])
    .hand(P0, &[Card::BronzeSable])
    .life(P1, 40)
    .hand(P1, &[Card::BoneSaw])
    .life(P2, 40)
    .hand(P2, &[Card::Swamp])
    .life(P3, 40)
    .hand(P3, &[Card::HillGiant])
    .actions(&[
        Action::AdvanceTo { turn: 1, step: TurnStep::Draw },
        Action::assert(Assertion::Count { player: P0, zone: Zone::Graveyard, card: Some(Card::BronzeSable), count: 1 }),
        Action::assert(Assertion::Count { player: P3, zone: Zone::Graveyard, card: Some(Card::HillGiant), count: 1 }),
        Action::assert(Assertion::Count { player: P2, zone: Zone::Graveyard, card: Some(Card::Swamp), count: 1 }),
        Action::assert(Assertion::Count { player: P1, zone: Zone::Graveyard, card: Some(Card::BoneSaw), count: 1 }),
        Action::assert(Assertion::Life { player: P0, life: 40 }),
        Action::assert(Assertion::Life { player: P3, life: 37 }),
        Action::assert(Assertion::Life { player: P2, life: 40 }),
        Action::assert(Assertion::Life { player: P1, life: 37 }),
    ]),
Scenario::new("Creeping Dread drains each opponent who discards a creature card like its controller's")
    .interaction(&[Card::MerfolkLooter])
    .at(1, P0, TurnStep::Untap)
    .seats(4)
    .life(P0, 40)
    .battlefield(P0, &[Card::CreepingDread])
    .hand(P0, &[Card::MerfolkLooter])
    .life(P1, 40)
    .hand(P1, &[Prop::Artifact])
    .life(P2, 40)
    .hand(P2, &[Card::EliteVanguard])
    .life(P3, 40)
    .hand(P3, &[Card::HillGiant])
    .actions(&[
        Action::AdvanceTo { turn: 1, step: TurnStep::Draw },
        Action::assert(Assertion::Count { player: P0, zone: Zone::Graveyard, card: Some(Card::MerfolkLooter), count: 1 }),
        Action::assert(Assertion::Count { player: P3, zone: Zone::Graveyard, card: Some(Card::HillGiant), count: 1 }),
        Action::assert(Assertion::Count { player: P2, zone: Zone::Graveyard, card: Some(Card::EliteVanguard), count: 1 }),
        Action::assert(Assertion::Count { player: P1, zone: Zone::Graveyard, card: Some(Prop::Artifact), count: 1 }),
        Action::assert(Assertion::Life { player: P0, life: 40 }),
        Action::assert(Assertion::Life { player: P3, life: 37 }),
        Action::assert(Assertion::Life { player: P2, life: 37 }),
        Action::assert(Assertion::Life { player: P1, life: 40 }),
    ]),
Scenario::new("Creeping Dread takes no life when no opponent's discard is an enchantment like its controller's")
    .interaction(&[Card::Moat])
    .at(1, P0, TurnStep::Untap)
    .seats(4)
    .life(P0, 40)
    .battlefield(P0, &[Card::CreepingDread])
    .hand(P0, &[Card::Moat])
    .life(P1, 40)
    .hand(P1, &[Prop::Artifact])
    .life(P2, 40)
    .hand(P2, &[Card::Swamp])
    .life(P3, 40)
    .hand(P3, &[Card::HillGiant])
    .actions(&[
        Action::AdvanceTo { turn: 1, step: TurnStep::Draw },
        Action::assert(Assertion::Count { player: P0, zone: Zone::Graveyard, card: Some(Card::Moat), count: 1 }),
        Action::assert(Assertion::Count { player: P3, zone: Zone::Graveyard, card: Some(Card::HillGiant), count: 1 }),
        Action::assert(Assertion::Count { player: P2, zone: Zone::Graveyard, card: Some(Card::Swamp), count: 1 }),
        Action::assert(Assertion::Count { player: P1, zone: Zone::Graveyard, card: Some(Prop::Artifact), count: 1 }),
        Action::assert(Assertion::Life { player: P0, life: 40 }),
        Action::assert(Assertion::Life { player: P3, life: 40 }),
        Action::assert(Assertion::Life { player: P2, life: 40 }),
        Action::assert(Assertion::Life { player: P1, life: 40 }),
    ]),
    ];
}
