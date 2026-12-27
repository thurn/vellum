// Generated from the card store by `just card header`: notes go below the end marker.
//! Catch {1}{U}{R}
//! Sorcery
//!
//! Gain control of target permanent until end of turn. Untap it. It gains haste until end of turn.
//! Fuse (You may cast one or both halves of this card from your hand.)
//!
//! Release {4}{R}{W}
//! Sorcery
//!
//! Each player sacrifices an artifact, a creature, an enchantment, a land, and a planeswalker of
//! their choice.
//! Fuse (You may cast one or both halves of this card from your hand.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ANY_PERMANENT: TargetSpec = TargetSpec::one(TargetKind::Permanent, Filter::Any);
const STEAL: Effect = sequence(&[
    modify(target(), &[Modification::Control], Duration::EndOfTurn),
    Effect::Untap(target()),
    modify(
        target(),
        &[Modification::AddKeywords(Keywords::HASTE)],
        Duration::EndOfTurn,
    ),
]);
const EACH_SACRIFICES: Effect = sacrifice_one_of_each_type(
    each_player(),
    Types::ARTIFACT
        .union(Types::CREATURE)
        .union(Types::ENCHANTMENT)
        .union(Types::LAND)
        .union(Types::PLANESWALKER),
);
const CATCH: Face = Printed::Catch
    .abilities(&[Ability::spell().target(&ANY_PERMANENT).effect(&STEAL)])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])]);
const RELEASE: Face = Printed::Release.abilities(&[Ability::spell().effect(&EACH_SACRIFICES)]);

pub static CARD: CardDef = card_with_shape(
    Card::CatchRelease,
    PrintedShape::Catch,
    &[
        CATCH,
        RELEASE,
        Face::fused(
            Card::CatchRelease,
            &CATCH,
            &RELEASE,
            &[Ability::spell()
                .target(&ANY_PERMANENT)
                .effect(&sequence(&[STEAL, EACH_SACRIFICES]))],
        ),
    ],
);
