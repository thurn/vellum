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

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "A grafted Takklemaggot returns under its new controller's control, not its owner's",
    )
    .interaction(&[Card::AuraGraft, Card::DoomBlade])
    .seed(0)
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(
        P0,
        &[
            "Grizzly Bears",
            "Silvercoat Lion",
            Card::Swamp,
            Card::Swamp,
            Card::Swamp,
            Card::Swamp,
            Card::Swamp,
            Card::Swamp,
            Card::Swamp,
            Card::Swamp,
        ],
    )
    .hand(P0, &[Card::Takklemaggot, Card::DoomBlade, Card::DoomBlade])
    .battlefield(P1, &[Card::Island, Card::Island])
    .hand(P1, &[Card::AuraGraft])
    .actions(&[
        Action::cast(P0, Card::Takklemaggot),
        Action::choose(P0, DecisionKind::Target, "Grizzly Bears"),
        Action::pass(P0),
        Action::pass(P0),
        Action::cast(P1, Card::AuraGraft),
        Action::pass(P0),
        Action::cast(P0, Card::DoomBlade),
        Action::choose(P0, DecisionKind::Target, "Silvercoat Lion"),
        Action::pass(P0),
        Action::pass(P0),
        Action::cast(P0, Card::DoomBlade),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::BeginningOfCombat,
        },
        Action::assert(Assertion::Controls {
            player: P1,
            card: Card::Takklemaggot,
            count: 1,
        }),
    ])];
}
