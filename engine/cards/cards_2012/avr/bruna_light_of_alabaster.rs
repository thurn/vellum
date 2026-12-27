// Generated from the card store by `just card header`: notes go below the end marker.
//! Bruna, Light of Alabaster {3}{W}{W}{U}
//! Legendary Creature — Angel, 5/5
//!
//! Flying, vigilance
//! Whenever Bruna attacks or blocks, you may attach to it any number of Auras on the battlefield
//! and you may put onto the battlefield attached to it any number of Aura cards that could enchant
//! it from your graveyard and/or hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const AURA: Filter = Filter::Subtype(Subtype::Aura);
const COULD_ENCHANT_IT: Filter = Filter::All(&[AURA, could_enchant(&Objects::This)]);

static GATHER_AURAS: Effect = sequence(&[
    choose_any_number(you(), permanents(AURA), Prompt::new(Purpose::AttachEach)),
    attach(those(), this()),
    choose_any_number(
        you(),
        Objects::And(
            &cards_in(Zone::Graveyard, &Players::You, COULD_ENCHANT_IT),
            &cards_in(Zone::Hand, &Players::You, COULD_ENCHANT_IT),
        ),
        Prompt::new(Purpose::Choose).places(Place::Battlefield, Place::None),
    ),
    put_onto_attached(&onto_battlefield(those()), &Filter::OneOf(&Objects::This)),
]);

pub static CARD: CardDef = Printed::BrunaLightOfAlabaster
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS).effect(&GATHER_AURAS),
        Ability::triggered(&Trigger::BLOCKS)
            .effect(&GATHER_AURAS)
            .in_paragraph_before(),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It), (3, Reference::It)]),
        Wording::of(1).refers(&[(1, Reference::It), (2, Reference::It), (3, Reference::It)]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BRUNA: &str = Card::BrunaLightOfAlabaster;
    const HOLY: &str = Card::HolyStrength;
    const UNHOLY: &str = Card::UnholyStrength;
    const GROWTH: &str = Card::WildGrowth;

    pub const SCENARIOS: &[Scenario] = &[
        // Wild Growth enchants a land, so it is not among the cards offered.
        Scenario::new("Bruna takes Auras from the battlefield, the graveyard and the hand")
            .interaction(&[HOLY, UNHOLY, GROWTH])
            .battlefield(P0, &[BRUNA, Prop::Vanilla, Card::Plains])
            .hand(P0, &[HOLY, UNHOLY])
            .graveyard(P0, &[GROWTH, UNHOLY])
            .actions(&[
                ME.casts(HOLY),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.pt(Prop::Vanilla, 3, 3),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BRUNA),
                ME.done_attacking(),
                Resolve,
                ME.picks_up_to(HOLY),
                // The two copies of Unholy Strength, and stopping.
                ME.deciding(DecisionKind::ChooseUpTo, 3),
                ME.picks_up_to(UNHOLY),
                ME.picks_up_to(UNHOLY),
                ME.pt(Prop::Vanilla, 2, 1),
                ME.pt(BRUNA, 10, 9),
                ME.has(Zone::Graveyard, GROWTH, 1),
            ]),
    ];
}
