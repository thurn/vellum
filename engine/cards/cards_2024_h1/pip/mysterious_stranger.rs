// Generated from the card store by `just card header`: notes go below the end marker.
//! Mysterious Stranger {2}{R}{R}
//! Creature — Human Rogue, 3/2
//!
//! Flash
//! When this creature enters, for each graveyard with an instant or sorcery card in it, exile
//! target instant or sorcery card from that graveyard. If two or more cards are exiled this way,
//! choose one of them at random and copy it. You may cast the copy without paying its mana cost.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TWO_EXILED: Condition = Condition::Compare(
    Amount::Count(&Objects::ExiledThisWay),
    Comparison::AtLeast,
    Amount::Fixed(2),
);

pub static CARD: CardDef = Printed::MysteriousStranger
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one_per_graveyard(instant_or_sorcery()))
        .effect(&sequence(&[
            exile(target()),
            if_then(
                TWO_EXILED,
                &sequence(&[
                    choose_at_random(Objects::ExiledThisWay),
                    may_cast_copy_free(you(), those()),
                ]),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const STRANGER: &str = Card::MysteriousStranger;

    /// Player 0 can cast the Stranger, and each player has a creature for a spell to destroy.
    const fn with_stranger(name: &'static str) -> Scenario {
        Scenario::new(name)
            .hand(P0, &[STRANGER])
            .battlefield(P0, &[Card::Mountain; 4])
            .battlefield(P1, &[Prop::Vanilla])
    }

    pub const SCENARIOS: &[Scenario] = &[
        // The two cards are alike, so the outcome is the same whichever is chosen.
        with_stranger("Mysterious Stranger exiles a card from each graveyard and casts a copy")
            .graveyard(P0, &[Prop::Sorcery])
            .graveyard(P1, &[Prop::Sorcery])
            .actions(&[
                ME.casts(STRANGER),
                Resolve,
                ME.targets(Prop::Sorcery),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, Prop::Sorcery),
                ME.targets(Prop::Vanilla),
                Resolve,
                THEM.controls(Prop::Vanilla, 0),
                ME.has(Zone::Exile, Prop::Sorcery, 1),
                THEM.has(Zone::Exile, Prop::Sorcery, 1),
            ]),
        with_stranger("Mysterious Stranger copies nothing when it exiles only one card")
            .graveyard(P1, &[Prop::Sorcery, Card::Island])
            .actions(&[
                ME.casts(STRANGER),
                Resolve,
                Resolve,
                stack(0),
                THEM.controls(Prop::Vanilla, 1),
                THEM.has(Zone::Exile, Prop::Sorcery, 1),
                THEM.has(Zone::Graveyard, Card::Island, 1),
            ]),
    ];
}
