// Generated from the card store by `just card header`: notes go below the end marker.
//! Ezri Dax, Newly Joined {1}{W}
//! Legendary Creature — Trill Advisor, 2/2
//!
//! Flash
//! You may have Ezri Dax enter as a copy of any creature card in your graveyard that was put there
//! from the battlefield this turn, except her name is Ezri Dax, Newly Joined and she's a legendary
//! Trill in addition to her other types.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A creature card in your graveyard that was put there from the battlefield this turn"
const DIED: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    Filter::PutIntoGraveyardThisTurn {
        from: Some(Zone::Battlefield),
    },
]);
pub static CARD: CardDef = Printed::EzriDaxNewlyJoined
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::replacing(&Replacement::enter_as_copy_of_card(
        &DIED,
        Some(ExceptIx::new(0)),
        None,
    ))])
    .excepts(&[CopyException(&[
        CopyChange::Name(Card::EzriDaxNewlyJoined),
        CopyChange::WithSupertypes(Supertypes::LEGENDARY),
        CopyChange::AddSubtype(Subtype::Trill),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Ezri Dax copies a creature that died this turn, under her own name")
                .hand(P0, &[Card::EzriDaxNewlyJoined, Card::LightningBolt])
                .battlefield(
                    P0,
                    &[Card::Mountain, Card::Plains, Card::Plains, Prop::Vanilla],
                )
                .interaction(&[Card::LightningBolt])
                .actions(&[
                    ME.casts(Card::LightningBolt),
                    ME.targets(Prop::Vanilla),
                    Resolve,
                    ME.casts(Card::EzriDaxNewlyJoined),
                    Resolve,
                    ME.chooses(DecisionKind::ChooseUpTo, Prop::Vanilla),
                    ME.pt(Card::EzriDaxNewlyJoined, 2, 1),
                    ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                ]),
        ];
}
