// Generated from the card store by `just card header`: notes go below the end marker.
//! Pyrewild Shaman {2}{R}
//! Creature — Goblin Shaman, 3/1
//!
//! Bloodrush — {1}{R}, Discard this card: Target attacking creature gets +3/+1 until end of turn.
//! Whenever one or more creatures you control deal combat damage to a player, if this card is in
//! your graveyard, you may pay {3}. If you do, return this card to your hand.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PyrewildShaman
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{R}"), &[CostPart::DISCARD]))
            .in_hand()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
            ))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(3, 1)],
                Duration::EndOfTurn,
            )),
        Ability::triggered(&Trigger::combat_damage_batch(
            Filter::All(&[Filter::Types(Types::CREATURE), yours()]),
            Players::EachPlayer,
        ))
        .in_graveyard()
        .only_if(&exists(&this_card_in_graveyard()))
        .effect(&sequence(&[
            may_pay(you(), mana("{3}")),
            if_then(if_you_do(), &return_to_hand(this())),
        ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])])
    .flavor_words(&[FlavorWord::new(0, "Bloodrush")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SHAMAN: &str = Card::PyrewildShaman;
    const CRYPT: &str = Card::TormodsCrypt;
    const THREE_MOUNTAINS: &[&str] = &[
        Prop::Vanilla,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Paying {3} after combat damage returns it to its owner's hand")
            .battlefield(P0, THREE_MOUNTAINS)
            .graveyard(P0, &[SHAMAN])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                advance_to(1, TurnStep::CombatDamage),
                stack(1),
                Resolve,
                ME.yes(),
                ME.has(Zone::Hand, SHAMAN, 1),
            ]),
        Scenario::new("Exiled in response, it asks for no payment")
            .interaction(&[CRYPT])
            .battlefield(P0, THREE_MOUNTAINS)
            .battlefield(P1, &[CRYPT])
            .graveyard(P0, &[SHAMAN])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.passes(),
                ME.attacks_with(Prop::Vanilla),
                advance_to(1, TurnStep::CombatDamage),
                stack(1),
                ME.passes(),
                THEM.activates(CRYPT, 0),
                THEM.targets_player(ME),
                Resolve,
                stack(0),
                ME.has(Zone::Exile, SHAMAN, 1),
            ]),
        Scenario::new("Dying in the same combat damage, it does not trigger")
            .battlefield(
                P0,
                &[
                    Prop::Vanilla,
                    SHAMAN,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                ME.attacks_with(SHAMAN),
                THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
                THEM.chooses(DecisionKind::BlockTarget, SHAMAN),
                advance_to(1, TurnStep::CombatDamage),
                stack(0),
                ME.has(Zone::Graveyard, SHAMAN, 1),
            ]),
    ];
}
