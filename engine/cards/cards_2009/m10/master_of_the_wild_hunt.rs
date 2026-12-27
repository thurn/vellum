// Generated from the card store by `just card header`: notes go below the end marker.
//! Master of the Wild Hunt {2}{G}{G}
//! Creature — Human Shaman, 3/3
//!
//! At the beginning of your upkeep, create a 2/2 green Wolf creature token.
//! {T}: Tap all untapped Wolf creatures you control. Each Wolf tapped this way deals damage equal
//! to its power to target creature. That creature deals damage equal to its power divided as its
//! controller chooses among any number of those Wolves.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Master of the Wild Hunt
static WOLF: CardDef = Token::WolfToken.card();

static WOLVES: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Subtype(Subtype::Wolf),
    Filter::Whose(&Players::You),
]);

pub static CARD: CardDef =
    Printed::MasterOfTheWildHunt
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&create_tokens(you(), &WOLF, 1)),
            Ability::activated(Cost::TAP)
                .target(&TargetSpec::creature())
                .effect(&sequence(&[
                    Effect::Tap(permanents(WOLVES)),
                    damage_from(
                        Objects::Tapped,
                        &Recipients::Permanents(target()),
                        Amount::Power(Objects::Tapped),
                    ),
                    // Rulings: the Wolves that receive the damage are no targets, so the creature's
                    // controller divides it as the ability resolves.
                    Effect::Choice(ChoiceEffect::DealDividedDamage {
                        from: target(),
                        among: Objects::Tapped,
                        chooser: controller_of(target()),
                        amount: Amount::Power(target()),
                    }),
                ])),
        ])
        .card()
        .creating(&[&WOLF]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // Two 3/3 Wolves deal the 4/4 Air Elemental 6 damage. It deals its 4 back, divided by its
        // controller as the ability resolves: 3 kills one Wolf and 1 marks the other.
        Scenario::new("Master of the Wild Hunt's target divides its damage among the Wolves")
            .battlefield(
                P0,
                &[Card::MasterOfTheWildHunt, Card::Watchwolf, Card::Watchwolf],
            )
            .battlefield(P1, &[Card::AirElemental])
            .actions(&[
                ME.activates(Card::MasterOfTheWildHunt, 1),
                ME.targets(Card::AirElemental),
                Resolve,
                THEM.answers(DecisionKind::ChooseObject, Pick::Number { n: 3 }),
                ME.has(Zone::Battlefield, Card::Watchwolf, 1),
                ME.has(Zone::Graveyard, Card::Watchwolf, 1),
                ME.tapped(Card::Watchwolf, 1),
                THEM.has(Zone::Graveyard, Card::AirElemental, 1),
            ]),
        // Doubling Season makes two Wolf tokens at once. Each deals its own 2 damage, which
        // together kill the 4/4, and each is a recipient of the damage it deals back.
        Scenario::new("Master of the Wild Hunt counts each of its Wolf tokens")
            .battlefield(P0, &[Card::MasterOfTheWildHunt, Card::DoublingSeason])
            .battlefield(P1, &[Card::AirElemental])
            .interaction(&[Card::DoublingSeason])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                ME.passes(),
                THEM.done_attacking(),
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.activates(Card::MasterOfTheWildHunt, 1),
                ME.targets(Card::AirElemental),
                Resolve,
                THEM.answers(DecisionKind::ChooseObject, Pick::Number { n: 2 }),
                ME.has(Zone::Battlefield, "Wolf Token", 0),
                THEM.has(Zone::Graveyard, Card::AirElemental, 1),
            ]),
    ];
}
