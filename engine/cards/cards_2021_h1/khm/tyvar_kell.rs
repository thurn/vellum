// Generated from the card store by `just card header`: notes go below the end marker.
//! Tyvar Kell {2}{G}{G}
//! Legendary Planeswalker — Tyvar, loyalty 3
//!
//! Elves you control have "{T}: Add {B}."
//! +1: Put a +1/+1 counter on up to one target Elf. Untap it. It gains deathtouch until end of
//! turn.
//! 0: Create a 1/1 green Elf Warrior creature token.
//! −6: You get an emblem with "Whenever you cast an Elf spell, it gains haste until end of turn and
//! you draw two cards."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ELF_WARRIOR: CardDef = Token::ElfWarriorToken.card();

pub static EMBLEM: CardDef = card(
    "Tyvar Kell Emblem",
    &[Face::EMPTY
        .abilities(&[Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Subtype(Subtype::Elf),
        ))
        .effect(&sequence(&[
            modify(
                that_card(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
            draw(you(), 2),
        ]))])
        .wordings(&[Wording::of(0)
            .says_you()
            .joined(&[Join::And])
            .refers(&[(0, Reference::It)])])],
);

pub static CARD: CardDef = Printed::TyvarKell
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Elf),
            ])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Elf),
            ))
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                Effect::Untap(target()),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
                    Duration::EndOfTurn,
                ),
            ])),
        Ability::activated(Cost::loyalty(0)).effect(&create_tokens(you(), &ELF_WARRIOR, 1)),
        Ability::activated(Cost::loyalty(-6)).effect(&get_emblem(you(), &EMBLEM)),
    ])
    .wordings(&[Wording::of(1)
        .joined(&[Join::Stop, Join::Stop])
        .refers(&[(0, Reference::It)])])
    .grants(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Black))])
    .card()
    .creating(&[&ELF_WARRIOR, &EMBLEM]);
