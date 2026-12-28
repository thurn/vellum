// Generated from the card store by `just card header`: notes go below the end marker.
//! Spellweaver Helix {3}
//! Artifact
//!
//! Imprint — When this artifact enters, you may exile two target sorcery cards from a single
//! graveyard.
//! Whenever a player casts a card, if it has the same name as one of the cards exiled with this
//! artifact, you may copy the other. If you do, you may cast the copy without paying its mana cost.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpellweaverHelix
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .imprint()
            .target(
                &TargetSpec::exactly(2, TargetKind::GraveyardCard, Filter::Types(Types::SORCERY))
                    .same_owner(),
            )
            .effect(&may(you(), &exile_linked(target()))),
        // A copy of a card is no card, so casting the copy doesn't trigger this again.
        Ability::triggered(&Trigger::casts(
            each_player(),
            Filter::All(&[
                Filter::SameNameAs(&Objects::ExiledWithThis),
                represented_by_card(),
            ]),
        ))
        .effect(&may_cast_copy_free(you(), Objects::OtherExiledWithThis)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // The copy is no card, so casting it doesn't trigger the artifact again.
        Scenario::new("Spellweaver Helix copies the other card, once")
            .interaction(&[Card::Divination, Card::LavaSpike])
            .permanents(
                P0,
                &[Permanent::new(Card::SpellweaverHelix)
                    .exiled_with(&[Card::Divination, Card::LavaSpike])],
            )
            .battlefield(P0, &[Card::Mountain])
            .hand(P0, &[Card::LavaSpike])
            .library(P0, &[Card::Island, Card::Island, Card::Island])
            .actions(&[
                ME.casts(Card::LavaSpike),
                ME.targets_player(THEM),
                stack(2),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, Card::Divination),
                stack(2),
                Resolve,
                ME.has_cards(Zone::Hand, 2),
                Resolve,
                THEM.life(17),
                stack(0),
            ]),
    ];
}
