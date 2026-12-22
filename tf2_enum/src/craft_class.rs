
use repr_enum::repr_enum;
repr_enum! {
    /// Craft class.
    #[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
    #[non_exhaustive]
    #[allow(missing_docs)]
    pub enum CraftClass {
        Weapon => "weapon",
        Hat => "hat",
        CraftBar => "craft_bar",
        HauntedHat => "haunted_hat",
        Tool => "tool",
        CraftToken => "craft_token",
        SupplyCrate => "supply_crate",
    }
}
