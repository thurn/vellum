// Generated from the card store by `just card header`: notes go below the end marker.
//! We Ride at Dawn {2}{W}
//! Enchantment
//!
//! Legendary creature spells you cast have convoke. (Your creatures can help cast those spells.
//! Each creature you tap while casting a legendary creature spell pays for {1} or one mana of that
//! creature's color.)
//! Whenever your commander attacks, create a 1/1 red Mercenary creature token with "{T}: Target
//! creature you control gets +1/+0 until end of turn. Activate only as a sorcery."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Legendary creature spells you cast have convoke."
static CONVOKE: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::GrantPayment {
        spells: Filter::All(&[
            Filter::Supertypes(Supertypes::LEGENDARY),
            Filter::Types(Types::CREATURE),
        ]),
        keyword: Keywords::CONVOKE,
    },
    when: When::AsUsual,
};

// Token printings as made by: We Ride at Dawn
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Commander,
        Filter::Owned(&Players::You),
    ])),
);
static MERCENARY: CardDef = Token::MercenaryToken
    .abilities(&[Ability::activated(Cost::TAP)
        .as_a_sorcery()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))])
    .card();

pub static CARD: CardDef = Printed::WeRideAtDawn
    .abilities(&[
        Ability::rule_change(&CONVOKE),
        Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &MERCENARY, 1)),
    ])
    .card()
    .creating(&[&MERCENARY]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DAWN: &str = Card::WeRideAtDawn;
    const ISAMARU: &str = Card::IsamaruHoundOfKonda;
    const LIONS: &str = Card::SavannahLions;
    const MERCENARY_TOKEN: &str = "Mercenary Token";

    pub const SCENARIOS: &[Scenario] = &[
        // A legendary creature spell can tap a white creature to convoke its {W} cost.
        Scenario::new("We Ride at Dawn grants convoke to legendary creature spells")
            .interaction(&[ISAMARU, LIONS])
            .battlefield(P0, &[DAWN, LIONS])
            .hand(P0, &[ISAMARU])
            .actions(&[
                ME.casts(ISAMARU),
                ME.tapped(LIONS, 1),
                Resolve,
                ME.controls(ISAMARU, 1),
            ]),
        // When your commander attacks, you create a 1/1 red Mercenary token.
        Scenario::new("your commander attacking creates a Mercenary token")
            .format(GameFormat::Commander)
            .interaction(&[ISAMARU])
            .commander(P0, ISAMARU)
            .command_zone(P1, &[ISAMARU])
            .battlefield(P0, &[DAWN, ISAMARU])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(ISAMARU),
                Resolve,
                ME.controls(MERCENARY_TOKEN, 1),
            ]),
        // When an opponent gains control of your commander and attacks with it, you still own
        // that commander, so We Ride at Dawn creates the Mercenary token for you.
        Scenario::new(
            "your commander attacking under an opponent's control creates a Mercenary for you",
        )
        .format(GameFormat::Commander)
        .interaction(&[ISAMARU, Card::ActOfTreason])
        .at(2, P1, TurnStep::PrecombatMain)
        .commander(P0, ISAMARU)
        .command_zone(P1, &[ISAMARU])
        .battlefield(P0, &[DAWN, ISAMARU])
        .battlefield(P1, &[Card::Mountain; 3])
        .hand(P1, &[Card::ActOfTreason])
        .actions(&[
            THEM.casts(Card::ActOfTreason),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(ISAMARU),
            Resolve,
            ME.controls(MERCENARY_TOKEN, 1),
            THEM.controls(MERCENARY_TOKEN, 0),
        ]),
    ];
}
