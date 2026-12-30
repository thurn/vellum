// Generated from the card store by `just card header`: notes go below the end marker.
//! Chun-Li, Countless Kicks {1}{W}{U}
//! Legendary Creature — Human Soldier, 3/3
//!
//! Multikicker {W/U}
//! When Chun-Li enters, exile up to X target instant cards from your graveyard, where X is the
//! number of times Chun-Li was kicked. Put a kick counter on each of them.
//! Lightning Kick — Whenever Chun-Li attacks, copy each exiled card you own with a kick counter on
//! it. You may cast the copies.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each exiled card you own with a kick counter on it", whichever permanent put the counter there.
const KICKED_CARDS: Objects = Objects::All {
    zone: Zone::Exile,
    filter: Filter::All(&[
        Filter::Owned(&Players::You),
        with_counter(CounterKind::Kick),
    ]),
};

pub static CARD: CardDef = Printed::ChunLiCountlessKicks
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to_amount(
                &Amount::Paid(PaidAmount::TimesKicked),
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::INSTANT), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                exile(target()),
                add_counters(those(), CounterKind::Kick, 1),
            ])),
        Ability::triggered(&Trigger::ATTACKS).effect(&may_cast_any_number_of_copies(
            you(),
            KICKED_CARDS,
            &CastTerms::PLAIN,
        )),
    ])
    .casting(&[CastingOption::Multikicker(mana("{W/U}"))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .flavor_words(&[FlavorWord::new(1, "Lightning Kick")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CHUN_LI: &str = Card::ChunLiCountlessKicks;

    /// Casts Chun-Li with five lands, so she can be kicked twice at most.
    const CAST: Action = Action::Cast {
        player: P0,
        card: CHUN_LI,
        face: FaceIx::FRONT,
        costs: Castings::NONE,
    };

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Chun-Li kicked twice exiles two instants and copies one as she attacks")
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[CHUN_LI])
            .graveyard(P0, &[Prop::Removal, Prop::Regeneration, Prop::Sorcery])
            .library(P0, &[Card::Island; 5])
            .battlefield(P1, &[Prop::Equipment])
            .library(P1, &[Card::Island; 5])
            .actions(&[
                CAST,
                ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
                Resolve,
                ME.target_count(2),
                ME.targets(Prop::Removal),
                Resolve,
                ME.has_cards(Zone::Exile, 2),
                ME.has(Zone::Exile, Prop::Regeneration, 1),
                ME.has(Zone::Graveyard, Prop::Sorcery, 1),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(CHUN_LI),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, Prop::Removal),
                ME.answers(DecisionKind::CastOffer, Pick::Pass),
                Resolve,
                THEM.has(Zone::Hand, Prop::Equipment, 1),
                // The copy was cast, so the card is still there for the next attack.
                ME.has(Zone::Exile, Prop::Removal, 1),
            ]),
        Scenario::new("Chun-Li cast without a kick exiles nothing")
            .battlefield(P0, &[Card::Plains, Card::Island, Card::Island])
            .hand(P0, &[CHUN_LI])
            .graveyard(P0, &[Prop::Removal])
            .actions(&[
                CAST,
                Resolve,
                ME.controls(CHUN_LI, 1),
                ME.has(Zone::Graveyard, Prop::Removal, 1),
            ]),
    ];
}
