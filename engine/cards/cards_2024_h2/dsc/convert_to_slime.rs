// Generated from the card store by `just card header`: notes go below the end marker.
//! Convert to Slime {3}{B}{G}
//! Sorcery
//!
//! Destroy up to one target artifact, up to one target creature, and up to one target enchantment.
//! Delirium — Then if there are four or more card types among cards in your graveyard, create an
//! X/X green Ooze creature token, where X is the total mana value of permanents destroyed this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Convert to Slime
use vellum_card::SizedTokens;
static OOZE: CardDef = Token::OozeToken.abilities(&[Ability::sized_by_x()]).card();
static SIZED_OOZE: SizedTokens = SizedTokens {
    player: you(),
    token: &OOZE,
    count: Amount::Fixed(1),
    size: Amount::ManaValueDestroyed,
};

pub static CARD: CardDef = Printed::ConvertToSlime
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::ARTIFACT)),
            TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE)),
            TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::ENCHANTMENT)),
        ])
        .effect(&sequence(&[
            destroy(Objects::And(
                &target(),
                &Objects::And(&nth_target(1), &nth_target(2)),
            )),
            if_then(
                Condition::Compare(
                    Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
                    Comparison::AtLeast,
                    Amount::Fixed(4),
                ),
                &Effect::CreateSizedTokens(&SIZED_OOZE),
            ),
        ]))])
    .flavor_words(&[FlavorWord::last(0, "Delirium")])
    .card()
    .creating(&[&OOZE]);
