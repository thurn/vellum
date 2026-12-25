// Generated from the card store by `just card header`: notes go below the end marker.
//! Rootwire Amalgam {5}
//! Artifact Creature — Golem, 5/5
//!
//! Prototype {1}{G} — 2/3 (You may cast this spell with different mana cost, color, and size. It
//! keeps its abilities and types.)
//! {3}{G}{G}, Sacrifice this creature: Create an X/X colorless Golem artifact creature token, where
//! X is three times this creature's power. It gains haste until end of turn. Activate only as a
//! sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Rootwire Amalgam
use vellum_card::SizedTokens;
static GOLEM: CardDef = Token::GolemToken.abilities(&[Ability::sized_by_x()]).card();
static SIZED_GOLEM: SizedTokens = SizedTokens {
    player: you(),
    token: &GOLEM,
    count: Amount::Fixed(1),
    size: Amount::Times(3, &Amount::Power(Objects::This)),
};
static ABILITIES: &[Ability] =
    &[
        Ability::activated(Cost::of(mana("{3}{G}{G}"), &[CostPart::SACRIFICE]))
            .as_a_sorcery()
            .where_x()
            .effect(&sequence(&[
                Effect::CreateSizedTokens(&SIZED_GOLEM),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
            ])),
    ];
const FACE: Face = Printed::RootwireAmalgam
    .abilities(ABILITIES)
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name), (2, Reference::It)])]);

pub static CARD: CardDef =
    card(Card::RootwireAmalgam, &[FACE, FACE.prototyped()]).creating(&[&GOLEM]);
