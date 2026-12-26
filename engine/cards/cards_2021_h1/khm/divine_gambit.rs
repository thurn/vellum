// Generated from the card store by `just card header`: notes go below the end marker.
//! Divine Gambit {W}{W}
//! Sorcery
//!
//! Exile target artifact, creature, or enchantment an opponent controls. That player may put a
//! permanent card from their hand onto the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "That player": the controller of the exiled permanent, as it last was.
const THAT_PLAYER: Players = controller_of(target());

const FROM_HAND: PutOnto = PutOnto {
    objects: those(),
    under: None,
    tapped: false,
    linked: false,
    attacking: None,
    counters: &[],
    changed: &[],
    attacking_if: None,
    counters_if: None,
};

pub static CARD: CardDef = Printed::DivineGambit
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(
                    Types::ARTIFACT
                        .union(Types::CREATURE)
                        .union(Types::ENCHANTMENT),
                ),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&sequence(&[
            exile(target()),
            may_choose(
                THAT_PLAYER,
                cards_in(Zone::Hand, &THAT_PLAYER, Filter::Types(Types::PERMANENT)),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&FROM_HAND),
        ]))])
    .card();
