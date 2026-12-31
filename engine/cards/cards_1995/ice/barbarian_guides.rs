// Generated from the card store by `just card header`: notes go below the end marker.
//! Barbarian Guides {2}{R}
//! Creature — Human Barbarian, 1/2
//!
//! {2}{R}, {T}: Choose a land type. Target creature you control gains snow landwalk of the chosen
//! type until end of turn. Return that creature to its owner's hand at the beginning of the next
//! end step. (It can't be blocked as long as defending player controls a snow land of that type.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BarbarianGuides
    .grants(&SNOW_LANDWALKS)
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&sequence(&[
                choose_value(you(), ChosenKind::LandType),
                modify(
                    target(),
                    &[Modification::SnowLandwalkOfChosenType],
                    Duration::EndOfTurn,
                ),
                delay_with(1, target()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_hand(carried_object())),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GUIDES: &str = Card::BarbarianGuides;
    const SNOW: &str = Card::SnowCoveredForest;
    const DESERT: &str = Card::Desert;
    const FLIER: &[Permanent] = &[Permanent::new(Prop::Flier)];
    const MINE: &[&str] = &[
        GUIDES,
        Prop::GreenCreature,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
    ];

    const fn against(name: &'static str, lands: &'static [&'static str]) -> Scenario {
        Scenario::new(name)
            .battlefield(P0, MINE)
            .battlefield(P1, lands)
            .permanents(P1, FLIER)
            .at(3, P0, TurnStep::PrecombatMain)
    }

    pub const SCENARIOS: &[Scenario] = &[
        against(
            "a snow land of the chosen type makes it unblockable and it returns at the end step",
            &[SNOW],
        )
        .actions(&[
            ME.activates(GUIDES, 0),
            ME.targets(Prop::GreenCreature),
            Resolve,
            ME.chooses_named("Forest"),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(Prop::GreenCreature),
            advance_to(3, TurnStep::EndOfCombat),
            THEM.life(18),
            advance_to(4, TurnStep::Upkeep),
            ME.has(Zone::Hand, Prop::GreenCreature, 1),
        ]),
        against(
            "snow landwalk needs one land that is snow and has the type",
            &[Card::Forest, SNOW, DESERT],
        )
        .interaction(&[DESERT])
        .actions(&[
            ME.activates(GUIDES, 0),
            ME.targets(Prop::GreenCreature),
            Resolve,
            ME.chooses_named("Desert"),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(Prop::GreenCreature),
            Action::choose(P1, DecisionKind::Blocker, Prop::Flier),
            advance_to(3, TurnStep::EndOfCombat),
            THEM.life(20),
        ]),
    ];
}
