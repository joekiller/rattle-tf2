
use repr_enum::repr_enum;
repr_enum! {
    /// Flags.
    #[derive(Debug, Hash, Eq, PartialEq, Ord, PartialOrd, Clone, Copy)]
    #[allow(missing_docs)]
    pub enum Flags: u32 {
        CannotTrade = 1 << 0 => "CannotTrade",
        CannotBeUsedInCrafting = 1 << 1 => "CannotBeUsedInCrafting",
        CanBeTradedByFreeAccounts = 1 << 2 => "CanBeTradedByFreeAccounts",
        NonEconomy = 1 << 3 => "NonEconomy",
        PurchasedAfterStoreCraftabilityChanges2012 = 1 << 4 => "PurchasedAfterStoreCraftabilityChanges2012",
        // The following are client-only flags:
        ClientForceBlueTeam = 1 << 5 => "ClientForceBlueTeam",
        ClientStoreItem = 1 << 6 => "ClientStoreItem",
        ClientPreview = 1 << 7 => "ClientPreview",
        // All flags (except client).
        CheckFlagsAllGCFlags = 1 << 0 | 1 << 1 | 1 << 2 | 1 << 3 | 1 << 4 => "CheckFlagsAllGCFlags",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn all_gc_flags_correct() {
        let all_gc_flags = Flags::CheckFlagsAllGCFlags;
        let result = Flags::CannotTrade as u32 |
            Flags::CannotBeUsedInCrafting as u32 |
            Flags::CanBeTradedByFreeAccounts as u32 |
            Flags::NonEconomy as u32 |
            Flags::PurchasedAfterStoreCraftabilityChanges2012 as u32;

        assert_eq!(all_gc_flags as u32, result);
    }
}
