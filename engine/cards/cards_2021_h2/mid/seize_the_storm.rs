// Generated from the card store by `just card header`: notes go below the end marker.
//! Seize the Storm {4}{R}
//! Sorcery
//!
//! Create a red Elemental creature token with trample and "This token's power and toughness are
//! each equal to the number of instant and sorcery cards in your graveyard plus the number of cards
//! with flashback you own in exile."
//! Flashback {6}{R} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The number of instant and sorcery cards in your graveyard plus the number of cards with
/// flashback you own in exile".
static SPELLS_USED: Amount = Amount::Sum(
    &Amount::Count(&cards_in(
        Zone::Graveyard,
        &Players::You,
        Filter::Types(Types::INSTANT.union(Types::SORCERY)),
    )),
    &Amount::Count(&Objects::All {
        zone: Zone::Exile,
        filter: Filter::All(&[Filter::HasFlashback, Filter::Owned(&Players::You)]),
    }),
);

static ELEMENTAL: CardDef = Token::ElementalToken
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(&SPELLS_USED, &SPELLS_USED)],
    })])
    .card();

pub static CARD: CardDef = Printed::SeizeTheStorm
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &ELEMENTAL, 1))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{6}{R}"),
        parts: &[],
    }])
    .card()
    .creating(&[&ELEMENTAL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const STORM: &str = Card::SeizeTheStorm;

    const FLASH_BACK: Action = Action::Cast {
        player: P0,
        card: STORM,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    pub const SCENARIOS: &[Scenario] = &[
        // The spell counts itself once it has left the stack: in the graveyard as a sorcery card,
        // and in exile as a card with flashback. It is in neither place while it is on the stack.
        Scenario::new("The Elemental counts Seize the Storm in the graveyard, then in exile")
            .interaction(&[Card::LightningBolt])
            .battlefield(P0, &[Card::Mountain; 12])
            .hand(P0, &[STORM])
            .graveyard(P0, &[Card::LightningBolt])
            .actions(&[
                ME.casts(STORM),
                Resolve,
                ME.token_pt("Elemental Token", 2, 2),
                FLASH_BACK,
                ME.token_pt("Elemental Token", 1, 1),
                Resolve,
                ME.has(Zone::Exile, STORM, 1),
                ME.token_pt("Elemental Token", 2, 2),
            ]),
    ];
}
