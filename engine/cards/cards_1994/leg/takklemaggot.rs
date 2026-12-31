// Generated from the card store by `just card header`: notes go below the end marker.
//! Takklemaggot {2}{B}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! At the beginning of the upkeep of enchanted creature's controller, put a -0/-1 counter on that
//! creature.
//! When enchanted creature dies, that creature's controller chooses a creature that this card could
//! enchant. If the player does, return this card to the battlefield under your control attached to
//! that creature. If they don't, return this card to the battlefield under your control as a
//! non-Aura enchantment. It loses "enchant creature" and gains "At the beginning of that player's
//! upkeep, this enchantment deals 1 damage to that player."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

/// "That creature's controller", of the creature that died.
const CHOOSER: Players = controller_of(Objects::TriggeredOn);
/// "A creature that this card could enchant".
const HOSTS: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::InZone(Zone::Battlefield),
    Filter::EnchantableByAll(&this_card_in_graveyard()),
]));

const RETURNED: PutOnto = onto_battlefield_under(this_card_in_graveyard(), you());

static CHOOSE_AND_RETURN: Effect = sequence(&[
    choose(CHOOSER, HOSTS, Prompt::new(Purpose::Choose).most(1)),
    if_else(
        if_you_do(),
        &put_onto_attached(&RETURNED, &Filter::OneOf(&Objects::Those)),
        &sequence(&[
            put_onto_battlefield(&PutOnto {
                changed: &[
                    Modification::RemoveSubtype(Subtype::Aura),
                    // Its enchant ability, the spell's target.
                    Modification::LoseAbility(AbilityIx::new(0)),
                    Modification::grant(0),
                ],
                ..RETURNED
            }),
            Effect::Keyword(&KeywordEffect::RememberPlayer {
                objects: those(),
                player: CHOOSER,
            }),
        ]),
    ),
]);

/// A card that has left the graveyard isn't returned, so nobody is asked to choose for it.
static RETURN: Effect = if_then(
    Condition::Is(this_card_in_graveyard(), Filter::Any),
    &CHOOSE_AND_RETURN,
);

pub static CARD: CardDef = Printed::Takklemaggot
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::step(
            TurnStep::Upkeep,
            controller_of(Objects::AttachedTo),
        ))
        .effect(&add_counters(
            Objects::AttachedTo,
            CounterKind::MinusZeroMinusOne,
            1,
        )),
        Ability::triggered(&const { Trigger::of(TriggerEvent::Dies, Subject::AttachedTo) })
            .effect(&RETURN),
    ])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::Chosen)).effect(
            &Effect::DealDamage {
                to: Recipients::Players(Players::Chosen),
                amount: Amount::Fixed(1),
            },
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MAGGOT: &str = Card::Takklemaggot;
    const BASE: Scenario = Scenario::setup()
        .battlefield(P0, &[Card::Swamp; 4])
        .hand(P0, &[MAGGOT])
        .library(P0, &[Card::Swamp; 4])
        .library(P1, &[Card::Swamp; 4]);

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("Takklemaggot: the dead creature's controller moves it")
            .interaction(&[Card::SavannahLions, Card::WallOfWood, Card::WallOfStone])
            .battlefield(
                P1,
                &[Card::SavannahLions, Card::WallOfWood, Card::WallOfStone],
            )
            .actions(&[
                ME.casts(MAGGOT),
                ME.targets(Card::SavannahLions),
                Resolve,
                advance_to(2, TurnStep::Upkeep),
                Resolve,
                Resolve,
                THEM.picks(Card::WallOfWood),
                ME.has(Zone::Battlefield, MAGGOT, 1),
                advance_to(4, TurnStep::Upkeep),
                Resolve,
                THEM.pt(Card::WallOfWood, 0, 2),
            ]),
        BASE.titled("Takklemaggot: with no creature left it hurts that player")
            .interaction(&[Card::SavannahLions])
            .battlefield(P1, &[Card::SavannahLions])
            .actions(&[
                ME.casts(MAGGOT),
                Resolve,
                advance_to(2, TurnStep::Upkeep),
                Resolve,
                Resolve,
                ME.has(Zone::Battlefield, MAGGOT, 1),
                advance_to(4, TurnStep::Upkeep),
                Resolve,
                THEM.life(19),
                ME.life(20),
            ]),
    ];
}
