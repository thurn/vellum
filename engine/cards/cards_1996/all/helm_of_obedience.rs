// Generated from the card store by `just card header`: notes go below the end marker.
//! Helm of Obedience {4}
//! Artifact
//!
//! {X}, {T}: Target opponent mills a card, then repeats this process until a creature card or X
//! cards have been put into their graveyard this way, whichever comes first. If one or more
//! creature cards were put into that graveyard this way, sacrifice this artifact and put one of
//! them onto the battlefield under your control. X can't be 0.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The creature cards among those that reached the graveyard, each while it is still a card there
/// or in exile (see CR 701.17c).
const CREATURES: Objects = Objects::Matching(&Objects::Milled, Filter::Types(Types::CREATURE));

/// Those of them still in the graveyard, which alone are put onto the battlefield.
const STILL_THERE: Objects = Objects::Matching(&CREATURES, Filter::InZone(Zone::Graveyard));

static OBEY: Effect = sequence(&[
    Effect::Keyword(&KeywordEffect::MillUntil {
        player: target_player(),
        filter: &Filter::Types(Types::CREATURE),
        most: Amount::X,
    }),
    if_then(
        Condition::Compare(
            Amount::Count(&CREATURES),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ),
        &sequence(&[
            sacrifice(this()),
            choose(you(), STILL_THERE, Prompt::new(Purpose::Choose).most(1)),
            put_onto_battlefield(&onto_battlefield_under(those(), you())),
        ]),
    ),
]);

pub static CARD: CardDef = Printed::HelmOfObedience
    .abilities(
        &[Ability::activated(Cost::of(mana("{X}"), &[CostPart::TAP]))
            .x_not_zero()
            .target(&TargetSpec::opponent())
            .effect(&OBEY)],
    )
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HELM: &str = Card::HelmOfObedience;
    const BASE: Scenario = Scenario::setup()
        .battlefield(P0, &[HELM, Card::Swamp, Card::Swamp, Card::Swamp]);

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("Helm of Obedience: mills up to the first creature card and takes it")
            .library(
                P1,
                &[Card::Island, Card::GrizzlyBears, Card::Island, Card::Island],
            )
            .actions(&[
                ME.activates(HELM, 0),
                ME.x(3),
                Resolve,
                ME.controls(Card::GrizzlyBears, 1),
                ME.has(Zone::Graveyard, HELM, 1),
                THEM.has_cards(Zone::Graveyard, 1),
                THEM.has_cards(Zone::Library, 2),
            ]),
        BASE.titled("Helm of Obedience: a card shuffled back doesn't end the process")
            .interaction(&[Card::DarksteelColossus])
            .library(P1, &[Card::DarksteelColossus, Card::GrizzlyBears])
            .actions(&[
                ME.activates(HELM, 0),
                ME.x(1),
                Resolve,
                ME.controls(Card::GrizzlyBears, 1),
                THEM.has_cards(Zone::Library, 1),
            ]),
        BASE.titled("Helm of Obedience: stops at X cards and stays with no creature card")
            .library(P1, &[Card::Island; 4])
            .actions(&[
                ME.activates(HELM, 0),
                ME.x(2),
                Resolve,
                ME.has(Zone::Battlefield, HELM, 1),
                THEM.has_cards(Zone::Graveyard, 2),
            ]),
    ];
}
