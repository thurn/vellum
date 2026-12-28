// Generated from the card store by `just card header`: notes go below the end marker.
//! Aetherplasm {2}{U}{U}
//! Creature — Illusion, 1/1
//!
//! Whenever this creature blocks a creature, you may return this creature to its owner's hand. If
//! you do, you may put a creature card from your hand onto the battlefield blocking that creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Aetherplasm
    .abilities(&[
        Ability::triggered(&const { Trigger::blocks_a(&Filter::Types(Types::CREATURE)) }).effect(
            &sequence(&[
                may(you(), &return_to_hand(this())),
                if_then(
                    Condition::Did,
                    &sequence(&[
                        may_choose_hidden(
                            you(),
                            cards_in(Zone::Hand, &you(), Filter::Types(Types::CREATURE)),
                            Prompt::new(Purpose::Look)
                                .most(1)
                                .places(Place::Battlefield, Place::None),
                        ),
                        put_onto_blocking(&onto_battlefield(those()), Objects::TriggeredOn),
                    ]),
                ),
            ]),
        ),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::Name),
        (2, Reference::It),
        (3, Reference::That(ReferenceNoun::Creature)),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PLASM: &str = Card::Aetherplasm;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Aetherplasm swaps itself for a creature that blocks in its place")
            .battlefield(P0, &[Prop::Vanilla])
            .battlefield(P1, &[PLASM])
            .hand(P1, &[Prop::GreenCreature])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                THEM.chooses(DecisionKind::Blocker, PLASM),
                Resolve,
                THEM.answers(DecisionKind::YesNo, Pick::Yes),
                THEM.picks_up_to(Prop::GreenCreature),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.has(Zone::Hand, PLASM, 1),
                // Only a creature that blocks it deals the attacker damage.
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                THEM.life(20),
            ]),
        Scenario::new("Aetherplasm may block again as the card put onto the battlefield")
            .battlefield(P0, &[Prop::GreenCreature])
            .battlefield(P1, &[PLASM])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::GreenCreature),
                THEM.chooses(DecisionKind::Blocker, PLASM),
                Resolve,
                THEM.answers(DecisionKind::YesNo, Pick::Yes),
                THEM.picks_up_to(PLASM),
                // It was never declared as a blocker, so it doesn't trigger.
                stack(0),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.has(Zone::Graveyard, PLASM, 1),
                THEM.life(20),
            ]),
        Scenario::new("a creature is put in for Aetherplasm though the attacker has left")
            .battlefield(P0, &[Prop::GreenCreature])
            .battlefield(P1, &[PLASM, Card::Island, Card::Island, Card::Island])
            .hand(P1, &[Prop::Vanilla, Prop::Removal])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.passes(),
                ME.attacks_with(Prop::GreenCreature),
                THEM.passes(),
                THEM.chooses(DecisionKind::Blocker, PLASM),
                THEM.casts(Prop::Removal),
                THEM.answers(DecisionKind::YesNo, Pick::Yes),
                THEM.picks_up_to(Prop::Vanilla),
                THEM.controls(Prop::Vanilla, 1),
                THEM.life(20),
            ]),
    ];
}
