use repr_enum::repr_enum;
use crate::{
    Attributes,
    AttributeDef,
    EffectType,
    ItemLevel,
    StrangePart,
    TryFromIntAttributeValue,
};
use crate::error::TryFromPrimitiveError;

repr_enum! {
    /// Kill eater score type. Conversion from strings is not supported due to multiple variants
    /// having the same string representation. They can still be formatted into strings.
    #[derive(Debug, Hash, Eq, PartialEq, Ord, PartialOrd, Clone, Copy)]
    #[non_exhaustive]
    #[allow(missing_docs)]
    pub enum KillEaterScoreType: u32 {
        /// "Kills" used for most Strange weapons.
        Kills = 0 => "Kills",
        // Allow conversion from both versions, but serialize as "Übers".
        Ubers = 1 => "Übers" | "Ubers",
        KillAssists = 2 => "Kill Assists",
        SentryKills = 3 => "Sentry Kills",
        SoddenVictims = 4 => "Sodden Victims",
        SpiesShocked = 5 => "Spies Shocked",
        HeadsTaken = 6 => "Heads Taken",
        Humiliations = 7 => "Humiliations",
        GiftsGiven = 8 => "Gifts Given",
        DeathsFeigned = 9 => "Deaths Feigned",
        ScoutsKilled = 10 => "Scouts Killed",
        SnipersKilled = 11 => "Snipers Killed",
        SoldiersKilled = 12 => "Soldiers Killed",
        DemomenKilled = 13 => "Demomen Killed",
        HeaviesKilled = 14 => "Heavies Killed",
        PyrosKilled = 15 => "Pyros Killed",
        SpiesKilled = 16 => "Spies Killed",
        EngineersKilled = 17 => "Engineers Killed",
        MedicsKilled = 18 => "Medics Killed",
        BuildingsDestroyed = 19 => "Buildings Destroyed",
        ProjectilesReflected = 20 => "Projectiles Reflected",
        HeadshotKills = 21 => "Headshot Kills",
        AirborneEnemyKills = 22 => "Airborne Enemy Kills",
        GibKills = 23 => "Gib Kills",
        BuildingsSapped = 24 => "Buildings Sapped",
        TickleFightsWon = 25 => "Tickle Fights Won",
        OpponentsFlattened = 26 => "Opponents Flattened",
        KillsUnderAFullMoon = 27 => "Kills Under A Full Moon",
        Dominations = 28 => "Dominations",
        Revenges = 30 => "Revenges",
        PosthumousKills = 31 => "Posthumous Kills",
        TeammatesExtinguished = 32 => "Teammates Extinguished",
        CriticalKills = 33 => "Critical Kills",
        KillsWhileExplosiveJumping = 34 => "Kills While Explosive-Jumping",
        SappersRemoved = 36 => "Sappers Removed",
        CloakedSpiesKilled = 37 => "Cloaked Spies Killed",
        MedicsKilledThatHaveFullUberCharge = 38 => "Medics Killed That Have Full ÜberCharge",
        RobotsDestroyed = 39 => "Robots Destroyed",
        GiantRobotsDestroyed = 40 => "Giant Robots Destroyed",
        KillsWhileLowHealth = 44 => "Kills While Low Health",
        KillsDuringHalloween = 45 => "Kills During Halloween",
        RobotsKilledDuringHalloween = 46 => "Robots Killed During Halloween",
        DefenderKills = 47 => "Defender Kills",
        SubmergedEnemyKills = 48 => "Submerged Enemy Kills",
        KillsWhileInvulnUberCharged = 49 => "Kills While Invuln ÜberCharged",
        FoodItemsEaten = 50 => "Food Items Eaten",
        BannersDeployed = 51 => "Banners Deployed",
        SecondsCloaked = 58 => "Seconds Cloaked",
        HealthDispensedToTeammates = 59 => "Health Dispensed to Teammates",
        TeammatesTeleported = 60 => "Teammates Teleported",
        TanksDestroyed = 61 => "Tanks Destroyed",
        LongDistanceKills = 62 => "Long-Distance Kills",
        KillEaterEventUniquePlayerKills = 63 => "KillEaterEvent_UniquePlayerKills",
        PointsScored = 64 => "Points Scored",
        DoubleDonks = 65 => "Double Donks",
        TeammatesWhipped = 66 => "Teammates Whipped",
        KillsDuringVictoryTime = 67 => "Kills during Victory Time",
        RobotScoutsDestroyed = 68 => "Robot Scouts Destroyed",
        RobotSpiesDestroyed = 74 => "Robot Spies Destroyed",
        TauntKills = 77 => "Taunt Kills",
        UnusualWearingPlayerKills = 78 => "Unusual-Wearing Player Kills",
        BurningPlayerKills = 79 => "Burning Player Kills",
        KillstreaksEnded = 80 => "Killstreaks Ended",
        FreezecamTauntAppearances = 81 => "Freezecam Taunt Appearances",
        DamageDealt = 82 => "Damage Dealt",
        FiresSurvived = 83 => "Fires Survived",
        AlliedHealingDone = 84 => "Allied Healing Done",
        PointBlankKills = 85 => "Point Blank Kills",
        WrangledSentryKills = 86 => "Wrangled Sentry Kills",
        /// "Kills" used for cosmetic items.
        CosmeticKills = 87 => "Kills",
        FullHealthKills = 88 => "Full Health Kills",
        TauntingPlayerKills = 89 => "Taunting Player Kills",
        CarnivalKills = 90 => "Carnival Kills",
        CarnivalUnderworldKills = 91 => "Carnival Underworld Kills",
        CarnivalGamesWon = 92 => "Carnival Games Won",
        NotCritNorMiniCritKills = 93 => "Not Crit nor MiniCrit Kills",
        PlayerHits = 94 => "Player Hits",
        Assists = 95 => "Assists",
        ContractsCompleted = 96 => "Contracts Completed",
        /// "Kills" used for contracts.
        ContractKills = 97 => "Kills",
        ContractPoints = 98 => "Contract Points",
        ContractBonusPoints = 99 => "Contract Bonus Points",
        TimesPerformed = 100 => "Times Performed",
        KillsAndAssistsDuringInvasionEvent = 101 => "Kills and Assists during Invasion Event",
        KillsAndAssistsOn2FortInvasion = 102 => "Kills and Assists on 2Fort Invasion",
        KillsAndAssistsOnProbed = 103 => "Kills and Assists on Probed",
        KillsAndAssistsOnByre = 104 => "Kills and Assists on Byre",
        KillsAndAssistsOnWatergate = 105 => "Kills and Assists on Watergate",
        SoulsCollected = 106 => "Souls Collected",
        MerasmissionsCompleted = 107 => "Merasmissions Completed",
        HalloweenTransmutesPerformed = 108 => "Halloween Transmutes Performed",
        PowerUpCanteensUsed = 109 => "Power Up Canteens Used",
        ContractPointsEarned = 110 => "Contract Points Earned",
        ContractPointsContributedToFriends = 111 => "Contract Points Contributed To Friends",
    }
}

impl KillEaterScoreType {
    /// The defindex for the kill eater score type.
    pub const DEFINDEX_KILL_EATER_SCORE_TYPE: u32 = 292;
    /// The defindex for the kill eater score type 2.
    pub const DEFINDEX_KILL_EATER_SCORE_TYPE_2: u32 = 293;
    /// The defindex for the kill eater score type 3.
    pub const DEFINDEX_KILL_EATER_SCORE_TYPE_3: u32 = 495;
    /// The defindex for the kill eater user score type 1.
    pub const DEFINDEX_KILL_EATER_USER_SCORE_TYPE_1: u32 = 380;
    /// The defindex for the kill eater user score type 2.
    pub const DEFINDEX_KILL_EATER_USER_SCORE_TYPE_2: u32 = 382;
    /// The defindex for the kill eater user score type 3.
    pub const DEFINDEX_KILL_EATER_USER_SCORE_TYPE_3: u32 = 384;
    /// The defindex values for the kill eater score types.
    pub const DEFINDEX_SCORE_TYPES: &'static [u32] = &[
        292,
        293,
        495,
    ];
    /// The defindex values for the kill eater user score types.
    pub const DEFINDEX_USER_SCORE_TYPES: &'static [u32] = &[
        380,
        382,
        384,
    ];
    
    /// Converts this [`KillEaterScoreType`] into its related [`StrangePart`], if it exists.
    pub fn strange_part(&self) -> Option<StrangePart> {
        StrangePart::try_from(self).ok()
    }
    
    /// Converts this [`KillEaterScoreType`] into its related [`ItemLevel`].
    pub fn item_level(&self) -> ItemLevel {
        self.into()
    }
}

impl Attributes for KillEaterScoreType {
    const DEFINDEX: &'static [u32] = &[
        292,
        293,
        495,
        380,
        382,
        384,
    ];
    const USES_FLOAT_VALUE: bool = true;
    /// Represents the "kill_eater_score_type", "kill_eater_score_type_2",
    /// "kill_eater_score_type_3", "kill_eater_user_score_type_1", "kill_eater_user_score_type_2",
    /// and "kill_eater_user_score_type_3", attributes.
    const ATTRIBUTES: &'static [AttributeDef] = &[
        AttributeDef {
            defindex: 292,
            name: "kill eater score type",
            attribute_class: Some("kill_eater_score_type"),
            description_string: None,
            description_format: None,
            effect_type: EffectType::Positive,
            hidden: true,
            stored_as_integer: false,
        },
        AttributeDef {
            defindex: 293,
            name: "kill eater score type 2",
            attribute_class: Some("kill_eater_score_type_2"),
            description_string: None,
            description_format: None,
            effect_type: EffectType::Positive,
            hidden: true,
            stored_as_integer: false,
        },
        AttributeDef {
            defindex: 495,
            name: "kill eater score type 3",
            attribute_class: Some("kill_eater_score_type_3"),
            description_string: None,
            description_format: None,
            effect_type: EffectType::Positive,
            hidden: true,
            stored_as_integer: false,
        },
        AttributeDef {
            defindex: 380,
            name: "kill eater user score type 1",
            attribute_class: Some("kill_eater_user_score_type_1"),
            description_string: None,
            description_format: None,
            effect_type: EffectType::Positive,
            hidden: true,
            stored_as_integer: false,
        },
        AttributeDef {
            defindex: 382,
            name: "kill eater user score type 2",
            attribute_class: Some("kill_eater_user_score_type_2"),
            description_string: None,
            description_format: None,
            effect_type: EffectType::Positive,
            hidden: true,
            stored_as_integer: false,
        },
        AttributeDef {
            defindex: 384,
            name: "kill eater user score type 3",
            attribute_class: Some("kill_eater_user_score_type_3"),
            description_string: None,
            description_format: None,
            effect_type: EffectType::Positive,
            hidden: true,
            stored_as_integer: false,
        },
    ];
    
    /// Gets the attribute float value.
    fn attribute_float_value(&self) -> Option<f32> {
        Some((*self as u32) as f32)
    }
}

impl TryFromIntAttributeValue for KillEaterScoreType {
    fn try_from_integer(value: u32) -> Option<Self> {
        Self::try_from(value).ok()
    }
}

impl TryFrom<StrangePart> for KillEaterScoreType {
    type Error = TryFromPrimitiveError<Self>;
    
    fn try_from(part: StrangePart) -> Result<Self, Self::Error> {
        KillEaterScoreType::try_from(part as u32)
    }
}

impl TryFrom<&StrangePart> for KillEaterScoreType {
    type Error = TryFromPrimitiveError<Self>;
    
    fn try_from(part: &StrangePart) -> Result<Self, Self::Error> {
        KillEaterScoreType::try_from(*part as u32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn converts_to_string() {
        let score_type = KillEaterScoreType::Kills;
        assert_eq!(score_type.to_string(), "Kills");
    }
    
    #[test]
    fn gets_the_item_level() {
        let score_type = KillEaterScoreType::Kills;
        assert_eq!(ItemLevel::from(score_type), ItemLevel::KillEaterRank);
    }
    
    #[test]
    fn attribute_slices_are_equal_length() {
        assert_eq!(KillEaterScoreType::DEFINDEX.len(), KillEaterScoreType::ATTRIBUTES.len());
    }
}
