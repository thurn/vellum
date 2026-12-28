// Generated from the card store by `just card header`: notes go below the end marker.
//! Extraplanar Lens {3}
//! Artifact
//!
//! Imprint — When this artifact enters, you may exile target land you control.
//! Whenever a land with the same name as the exiled card is tapped for mana, its controller adds
//! one mana of any type that land produced.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A land with the same name as the exiled card."
const NAMED: Filter = Filter::All(&[land(), Filter::SameNameAs(&Objects::ExiledWithThis)]);

pub static CARD: CardDef = Printed::ExtraplanarLens
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .imprint()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
            ))
            .effect(&may(you(), &exile_linked(target()))),
        Ability::mana_change(&ManaChange::Adds {
            tapped: Tapped::A(NAMED),
            added: Added::TypeProduced,
            produced: None,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LENS: &str = Card::ExtraplanarLens;

    pub const SCENARIOS: &[Scenario] = &[
        // The Island left makes {U}{U} and the Forest {G}, which pays {2}{U}.
        Scenario::new("a land named as the exiled one adds one more mana of the type it made")
            .interaction(&[Card::Divination])
            .battlefield(P0, &[Card::Island, Card::Island, Card::Forest])
            .hand(P0, &[LENS, Card::Divination])
            .library(P0, &[Card::Swamp; 4])
            .actions(&[
                ME.casts(LENS),
                Resolve,
                ME.targets(Card::Island),
                Resolve,
                ME.yes(),
                ME.has(Zone::Exile, Card::Island, 1),
                advance_to(3, TurnStep::PrecombatMain),
                ME.casts(Card::Divination),
                Resolve,
                ME.has(Zone::Graveyard, Card::Divination, 1),
            ]),
    ];
}
