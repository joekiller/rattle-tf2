use repr_enum::repr_enum;
use crate::StockWeapon;

repr_enum! {
    /// Class.
    #[derive(Debug, Hash, Eq, PartialEq, Ord, PartialOrd, Clone, Copy)]
    #[allow(missing_docs)]
    pub enum Class: u32 {
        Scout = 1 => "Scout",
        Sniper = 2 => "Sniper",
        Soldier = 3 => "Soldier",
        Demoman = 4 => "Demoman",
        Medic = 5 => "Medic",
        Heavy = 6 => "Heavy",
        Pyro = 7 => "Pyro",
        Spy = 8 => "Spy",
        Engineer = 9 => "Engineer",
    }
}

impl Class {
    /// Gets the set of stock weapons available to the class.
    pub fn stock_weapons(&self) -> &'static [StockWeapon] {
        StockWeapon::class_stock_weapons(*self)
    }
}
