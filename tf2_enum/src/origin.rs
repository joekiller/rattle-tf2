
use repr_enum::repr_enum;
repr_enum! {
    /// Origin.
    #[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
    #[non_exhaustive]
    #[allow(missing_docs)]
    pub enum Origin: u32 {
        TimedDrop = 0 => "Timed Drop",
        Achievement = 1 => "Achievement",
        Purchased = 2 => "Purchased",
        Traded = 3 => "Traded",
        Crafted = 4 => "Crafted",
        StorePromotion = 5 => "Store Promotion",
        Gifted = 6 => "Gifted",
        SupportGranted = 7 => "Support Granted",
        FoundInCrate = 8 => "Found in Crate",
        Earned = 9 => "Earned",
        ThirdPartyPromotion = 10 => "Third-Party Promotion",
        WrappedGift = 11 => "Wrapped Gift",
        HalloweenDrop = 12 => "Halloween Drop",
        SteamPurchase = 13 => "Steam Purchase",
        ForeignItem = 14 => "Foreign Item",
        CDKey = 15 => "CD Key",
        CollectionReward = 16 => "Collection Reward",
        PreviewItem = 17 => "Preview Item",
        SteamWorkshopContribution = 18 => "Steam Workshop Contribution",
        PeriodicScoreReward = 19 => "Periodic score reward",
        MvMBadgeCompletionReward = 20 => "MvM Badge completion reward",
        MvMSquadSurplusReward = 21 => "MvM Squad surplus reward",
        RecipeOutput = 22 => "Recipe output",
        QuestDrop = 23 => "Quest Drop",
        QuestLoanerItem = 24 => "Quest Loaner Item",
        TradeUp = 25 => "Trade-Up",
        ViralCompetitiveBetaPassSpread = 26 => "Viral Competitive Beta Pass Spread",
        CYOABloodMoneyPurchase = 27 => "CYOA Blood Money Purchase",
        WarPaint = 28 => "War Paint",
        UntradableFreeContractReward = 29 => "Untradable Free Contract Reward",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn test_from_str() {
        assert_eq!(Origin::from_str("Purchased").unwrap(), Origin::Purchased);
    }

    #[test]
    fn test_try_from_primitive() {
        assert_eq!(Origin::try_from(2u32).unwrap(), Origin::Purchased);
    }
}
