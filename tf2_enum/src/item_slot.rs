use repr_enum::repr_enum;
use crate::StockWeapon;

repr_enum! {
    /// Item slot.
    #[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
    #[non_exhaustive]
    #[allow(missing_docs)]
    pub enum ItemSlot {
        Melee => "melee",
        Primary => "primary",
        Secondary => "secondary",
        PDA => "pda",
        PDA2 => "pda2",
        Building => "building",
        Misc => "misc",
        Taunt => "taunt",
        Action => "action",
        Utility => "utility",
        Quest => "quest",
    }
}

impl ItemSlot {
    /// Gets the stock weapons available for this item slot.
    pub fn stock_weapons(&self) -> &'static [StockWeapon] {
        match self {
            ItemSlot::Primary => &[
                StockWeapon::Scattergun,
                StockWeapon::FlameThrower,
                StockWeapon::SyringeGun,
                StockWeapon::RocketLauncher,
                StockWeapon::GrenadeLauncher,
                StockWeapon::SniperRifle,
                StockWeapon::Minigun,
                StockWeapon::Revolver,
                // The Shotgun is both a primary and secondary weapon.
                StockWeapon::Shotgun,
            ],
            ItemSlot::Secondary => &[
                StockWeapon::SMG,
                StockWeapon::StickybombLauncher,
                StockWeapon::Pistol,
                StockWeapon::MediGun,
                StockWeapon::Shotgun,
            ],
            ItemSlot::Melee => &[
                StockWeapon::Bat,
                StockWeapon::Bottle,
                StockWeapon::FireAxe,
                StockWeapon::Kukri,
                StockWeapon::Knife,
                StockWeapon::Fists,
                StockWeapon::Shovel,
                StockWeapon::Wrench,
                StockWeapon::Bonesaw,
            ],
            ItemSlot::PDA => &[
                StockWeapon::DisguiseKit,
                StockWeapon::ConstructionPDA,
            ],
            ItemSlot::PDA2 => &[
                StockWeapon::InvisWatch,
                StockWeapon::DestructionPDA,
            ],
            ItemSlot::Building => &[
                StockWeapon::PDA,
            ],
            // No stock weapons for these slots
            _ => &[],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_item_slot_stock_weapons() {
        let primary_weapons = ItemSlot::Primary.stock_weapons();
        assert!(primary_weapons.contains(&StockWeapon::Scattergun));
        assert!(primary_weapons.contains(&StockWeapon::RocketLauncher));
    }
    
    // New in the port. Fails on tf2-enum 0.14.0, which lists the Bottle twice.
    #[test]
    fn regression_lists_each_stock_weapon_once() {
        for slot in <ItemSlot as repr_enum::Enumerated>::iter() {
            let weapons = slot.stock_weapons();
            
            for (i, weapon) in weapons.iter().enumerate() {
                assert!(!weapons[..i].contains(weapon), "{slot} has {weapon:?} twice");
            }
        }
    }
}
