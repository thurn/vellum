// Generated from the card store by `just card header`: notes go below the end marker.
//! Arachne, Psionic Weaver {2}{W}
//! Legendary Creature — Spider Human Hero, 3/3
//!
//! Web-slinging {W} (You may cast this spell for {W} if you also return a tapped creature you
//! control to its owner's hand.)
//! As Arachne enters, look at an opponent's hand, then choose a card type other than creature.
//! Spells of the chosen type cost {1} more to cast.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Choose a card type other than creature."
static CHOOSES_A_TYPE: Replacement =
    Replacement::choose_card_type_as_enters_among(&Filter::Not(&Filter::Types(Types::CREATURE)));

pub static CARD: CardDef = Printed::ArachnePsionicWeaver
    .casting(&[CastingOption::keyed(CostKeyword::WebSlinging, mana("{W}"))])
    .abilities(&[
        Ability::replacing(&Replacement::LOOK_AT_OPPONENTS_HAND),
        Ability::replacing(&CHOOSES_A_TYPE).in_paragraph_before(),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::EachPlayer,
            Filter::Chosen(ChosenKind::CardType),
            SpellCost::More(1),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ARACHNE: &str = Card::ArachnePsionicWeaver;

    pub const SCENARIOS: &[Scenario] = &[
        // Arachne chooses as it enters however it was cast.
        Scenario::new("cast by web-slinging, Arachne still taxes the chosen type")
            .battlefield(P0, &[Card::Plains])
            .permanents(P0, &[Permanent::new(Card::GrizzlyBears).tapped()])
            .hand(P0, &[ARACHNE])
            .battlefield(P1, &[Card::Mountain; 2])
            .hand(P1, &[Card::LightningBolt])
            .interaction(&[Card::LightningBolt])
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: ARACHNE,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                Resolve,
                ME.chooses_named("Instant"),
                ME.has(Zone::Hand, Card::GrizzlyBears, 1),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(Card::LightningBolt),
                THEM.targets_player(ME),
                THEM.tapped(Card::Mountain, 2),
                Resolve,
                ME.life(17),
            ]),
        // A small hand, which the choice of a type holds up over its tiles.
        Scenario::new("Arachne looks at a hand of three cards")
            .interaction(&[Card::LightningBolt])
            .battlefield(P0, &[Card::Plains; 3])
            .hand(P0, &[ARACHNE])
            .hand(
                P1,
                &[Card::LightningBolt, Card::Mountain, Card::GrizzlyBears],
            )
            .interaction(&[Card::LightningBolt])
            .actions(&[
                ME.casts(ARACHNE),
                Resolve,
                ME.chooses_named("Instant"),
                ME.has(Zone::Battlefield, ARACHNE, 1),
                THEM.has(Zone::Hand, Card::LightningBolt, 1),
            ]),
    ];
}
