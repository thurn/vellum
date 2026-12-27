// Generated from the card store by `just card header`: notes go below the end marker.
//! Thunderblade Charge {1}{R}{R}
//! Sorcery
//!
//! Thunderblade Charge deals 3 damage to any target.
//! Whenever one or more creatures you control deal combat damage to a player, if this card is in
//! your graveyard, you may pay {2}{R}{R}{R}. If you do, you may cast it without paying its mana
//! cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThunderbladeCharge
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(3)),
        Ability::triggered(&Trigger::combat_damage_batch(
            Filter::All(&[Filter::Types(Types::CREATURE), yours()]),
            Players::EachPlayer,
        ))
        .in_graveyard()
        .only_if(&exists(&this_card_in_graveyard()))
        .effect(&sequence(&[
            may_pay(you(), mana("{2}{R}{R}{R}")),
            if_then(if_you_do(), &may_cast_free(you(), this_card_in_graveyard())),
        ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CHARGE: &str = Card::ThunderbladeCharge;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Two creatures connecting let it be cast from the graveyard once")
                .battlefield(
                    P0,
                    &[
                        Prop::Vanilla,
                        Prop::Vanilla,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                    ],
                )
                .graveyard(P0, &[CHARGE])
                .actions(&[
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(Prop::Vanilla),
                    ME.attacks_with(Prop::Vanilla),
                    advance_to(1, TurnStep::CombatDamage),
                    stack(1),
                    Resolve,
                    ME.yes(),
                    ME.chooses(DecisionKind::CastOffer, CHARGE),
                    ME.targets_player(THEM),
                    stack(1),
                    Resolve,
                    ME.has(Zone::Graveyard, CHARGE, 1),
                ]),
        ];
}
