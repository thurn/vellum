// Generated from the card store by `just card header`: notes go below the end marker.
//! Minamo's Meddling {2}{U}{U}
//! Instant
//!
//! Counter target spell. That spell's controller reveals their hand, then discards each card with
//! the same name as a card spliced onto that spell.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THAT_SPELL: Objects = target();

pub static CARD: CardDef = Printed::MinamosMeddling
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            counter(THAT_SPELL),
            reveal(hand_of(&Players::ControllerOf(THAT_SPELL))),
            discard_cards(cards_in(
                Zone::Hand,
                &Players::ControllerOf(THAT_SPELL),
                Filter::SameNameAsSplicedOnto(&THAT_SPELL),
            )),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop, Join::Then]).refers(&[
        (0, Reference::That(ReferenceNoun::Spell)),
        (1, Reference::That(ReferenceNoun::Spell)),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MEDDLING: &str = Card::MinamosMeddling;
    const RAY: &str = Card::GlacialRay;
    const RITUAL: &str = Card::DesperateRitual;

    pub const SCENARIOS: &[Scenario] = &[
        // The caster discards both copies of the card spliced onto the countered spell, and
        // neither the other card in hand nor another copy of the spell itself.
        Scenario::new("each card named as the spliced card is discarded")
            .interaction(&[RAY, RITUAL])
            .battlefield(P0, &[Card::Mountain; 4])
            .hand(P0, &[RITUAL, RITUAL, RAY, RAY, Prop::Vanilla])
            .battlefield(P1, &[Card::Island; 4])
            .hand(P1, &[MEDDLING])
            .actions(&[
                ME.casts(RITUAL),
                ME.picks_up_to(RAY),
                ME.targets_player(THEM),
                THEM.casts(MEDDLING),
                ME.has(Zone::Graveyard, RAY, 2),
                ME.has(Zone::Graveyard, RITUAL, 1),
                ME.has(Zone::Hand, RITUAL, 1),
                ME.has(Zone::Hand, Prop::Vanilla, 1),
                THEM.life(20),
            ]),
        Scenario::new("a spell with nothing spliced onto it costs no card")
            .interaction(&[RAY])
            .battlefield(P0, &[Card::Mountain; 2])
            .hand(P0, &[RAY, RAY])
            .battlefield(P1, &[Card::Island; 4])
            .hand(P1, &[MEDDLING])
            .actions(&[
                ME.casts(RAY),
                ME.targets_player(THEM),
                THEM.casts(MEDDLING),
                ME.has(Zone::Graveyard, RAY, 1),
                ME.has(Zone::Hand, RAY, 1),
                THEM.life(20),
            ]),
    ];
}
