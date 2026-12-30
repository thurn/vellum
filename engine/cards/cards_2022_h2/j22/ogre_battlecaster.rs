// Generated from the card store by `just card header`: notes go below the end marker.
//! Ogre Battlecaster {2}{R}
//! Creature — Ogre Shaman, 3/3
//!
//! First strike
//! Whenever this creature attacks, you may cast target instant or sorcery card from your graveyard
//! by paying {R}{R} in addition to its other costs. If that spell would be put into a graveyard,
//! exile it instead. When you cast that spell, this creature gets +X/+0 until end of turn, where X
//! is that spell's mana value.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "By paying {R}{R} in addition to its other costs."
static TWO_RED_MORE: RuleChange = RuleChange::spell_costs(
    Players::You,
    Filter::Any,
    SpellCost::MoreColoredMana(&mana("{R}{R}")),
);

pub static CARD: CardDef = Printed::OgreBattlecaster
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        whenever_attacks(&sequence(&[
            may_cast_on(
                you(),
                target(),
                &const {
                    CastTerms::PLAIN
                        .with_surcharge(&TWO_RED_MORE)
                        .exiled_instead()
                },
            ),
            reflexive_carrying(Condition::Did, 1, &Amount::ManaValue(those())),
        ]))
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            instant_or_sorcery(),
            yours(),
        ]))),
        Ability::triggered(&Trigger::REFLEXIVE)
            .where_x()
            .effect(&modify(
                this(),
                &[Modification::plus_pt_by(
                    &Amount::Carried,
                    &Amount::Fixed(0),
                )],
                Duration::EndOfTurn,
            )),
    ])
    .card();
