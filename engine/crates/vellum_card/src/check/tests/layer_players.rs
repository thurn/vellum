//! Where a size may count what the defending player controls ([`Modification::DefinePt`]), and
//! which copies may keep a color of their own ([`crate::CopyChange::KeepColors`]).

use super::*;
use crate::continuous::{LayerSpec, Modification};
use crate::{Condition, CopyChange, CopyException};

const THEIRS: Amount = Amount::Count(&Objects::All {
    zone: Zone::Battlefield,
    filter: Filter::Whose(&Players::DefendingPlayer),
});

/// The abilities of a permanent whose power is `$amount`.
macro_rules! sized {
    ($amount:expr) => {
        &[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::DefinePt {
                power: Some($amount),
                toughness: None,
            }],
        })]
    };
}

/// A creature that isn't attacking has no defending player (see CR 508.5).
#[test]
fn only_the_size_while_attacking_counts_for_the_defending_player() {
    const WHILE_ATTACKING: Amount = Amount::If {
        condition: &Condition::Is(Objects::This, Filter::Attacking),
        then: &THEIRS,
        otherwise: &Amount::Fixed(1),
    };
    const WHILE_NOT: Amount = Amount::If {
        condition: &Condition::Is(Objects::This, Filter::Attacking),
        then: &Amount::Fixed(1),
        otherwise: &THEIRS,
    };
    const ATTACKING: &[Ability] = sized!(&WHILE_ATTACKING);
    const NOT: &[Ability] = sized!(&WHILE_NOT);
    const ALWAYS: &[Ability] = sized!(&THEIRS);
    assert_eq!(checked(ATTACKING), Ok(()));
    assert_eq!(checked(NOT), Err(Malformed::DefendingPlayer));
    assert_eq!(checked(ALWAYS), Err(Malformed::DefendingPlayer));
}

/// "As long as this creature is attacking, it gets +X/+0": the bonus to this creature, and only
/// while it attacks, has a defending player to count for (see CR 508.5).
#[test]
fn only_a_bonus_to_the_attacker_counts_for_the_defending_player() {
    const ATTACKING: Condition = Condition::Is(Objects::This, Filter::Attacking);
    /// A static ability that gives `$affected` +X/+0.
    macro_rules! bonus {
        ($affected:expr, $condition:expr) => {
            &[Ability::static_ability(&LayerSpec {
                affected: $affected,
                condition: $condition,
                modifications: &[Modification::ModifyPtBy {
                    power: &THEIRS,
                    toughness: &Amount::Fixed(0),
                    signs: crate::continuous::PtSigns::Plus,
                }],
            })]
        };
    }
    const OWN: &[Ability] = bonus!(Objects::This, Some(ATTACKING));
    const ALWAYS: &[Ability] = bonus!(Objects::This, None);
    const HOSTS: &[Ability] = bonus!(Objects::AttachedTo, Some(ATTACKING));
    assert_eq!(checked(OWN), Ok(()));
    assert_eq!(checked(ALWAYS), Err(Malformed::DefendingPlayer));
    assert_eq!(checked(HOSTS), Err(Malformed::DefendingPlayer));
}

/// "If that creature is attacking, X is the number of snow lands defending player controls": only
/// that amount of an Aura's bonus has a defending player.
#[test]
fn only_the_amount_while_the_host_attacks_counts_for_the_defending_player() {
    const CONDITION: Condition = Condition::Is(Objects::AttachedTo, Filter::Attacking);
    /// A static ability that gives the attached creature +X/+0 of one of two amounts.
    macro_rules! bonus {
        ($then:expr, $otherwise:expr) => {
            &[Ability::static_ability(&LayerSpec {
                affected: Objects::AttachedTo,
                condition: None,
                modifications: &[Modification::ModifyPtBy {
                    power: &Amount::If {
                        condition: &CONDITION,
                        then: $then,
                        otherwise: $otherwise,
                    },
                    toughness: &Amount::Fixed(0),
                    signs: crate::continuous::PtSigns::Plus,
                }],
            })]
        };
    }
    const ATTACKING: &[Ability] = bonus!(&THEIRS, &Amount::Fixed(1));
    const NOT: &[Ability] = bonus!(&Amount::Fixed(1), &THEIRS);
    assert_eq!(checked(ATTACKING), Ok(()));
    assert_eq!(checked(NOT), Err(Malformed::DefendingPlayer));
}

/// A token is created as the copy, so it had no color to keep.
#[test]
fn a_created_copy_keeps_no_color() {
    const KEEPS: &[CopyException] = &[CopyException(&[CopyChange::KeepColors])];
    const CREATES: &[Ability] = &[Ability::spell().effect(&Effect::CreateCopies {
        player: you(),
        of: Objects::This,
        count: Amount::Fixed(1),
        except: Some(ExceptIx::new(0)),
        arrival: &crate::Arrival::NONE,
    })];
    static FACE: Face = Face::EMPTY.abilities(CREATES).excepts(KEEPS);
    let card = CardDef {
        name: "Test",
        shape: crate::definition::Shape::Single,
        faces: std::slice::from_ref(&FACE),
        tokens: &[],
    };
    assert_eq!(card.check(), Err(Malformed::Copy));
}
