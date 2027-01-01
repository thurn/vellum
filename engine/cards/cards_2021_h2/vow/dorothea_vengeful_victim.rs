// Generated from the card store by `just card header`: notes go below the end marker.
//! Dorothea, Vengeful Victim {W}{U}
//! Legendary Creature — Spirit, 4/4
//!
//! Flying
//! When Dorothea attacks or blocks, sacrifice it at end of combat.
//! Disturb {1}{W}{U} (You may cast this card from your graveyard transformed for its disturb cost.)
//!
//! Dorothea's Retribution
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has "Whenever this creature attacks, create a 4/4 white Spirit creature token
//! with flying that's tapped and attacking. Sacrifice that token at end of combat."
//! If Dorothea's Retribution would be put into a graveyard from anywhere, exile it instead.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SACRIFICED_LATER: Effect = delay(2);
static SPIRIT: CardDef = Token::SpiritTokenW44.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = card_with_shape(
    Card::DorotheaVengefulVictim,
    PrintedShape::DorotheaVengefulVictim,
    &[
        Printed::DorotheaVengefulVictim
            .keywords(Keywords::FLYING)
            .abilities(&[
                whenever_attacks(&SACRIFICED_LATER),
                Ability::triggered(&Trigger::BLOCKS)
                    .effect(&SACRIFICED_LATER)
                    .in_paragraph_before(),
                Ability::triggered(
                    &const { Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next() },
                )
                .effect(&sacrifice(this())),
            ])
            .casting(&[CastingOption::Disturb(mana("{1}{W}{U}"))])
            .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])]),
        Printed::DorotheasRetribution
            .abilities(&[
                Ability::spell().target(&TargetSpec::creature()),
                Ability::static_ability(&LayerSpec {
                    affected: Objects::AttachedTo,
                    condition: None,
                    modifications: &[Modification::grant(0)],
                }),
                Ability::replacing(&Replacement::put_into(
                    &Filter::Named("Dorothea's Retribution"),
                    Zone::Graveyard,
                    Zone::Exile,
                )),
                // The delayed ability the granted ability creates (ability 3).
                Ability::triggered(
                    &const { Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next() },
                )
                .effect(&sacrifice(Objects::Carried)),
            ])
            .casting(&[CastingOption::Disturb(mana("{1}{W}{U}"))])
            .grants(&[Ability::triggered(&Trigger::ATTACKS).effect(&sequence(&[
                create_attacking_tokens(you(), &SPIRIT, 1, each_opponent()),
                delay_with(3, those()),
            ]))]),
    ],
)
.creating(&[&SPIRIT]);
