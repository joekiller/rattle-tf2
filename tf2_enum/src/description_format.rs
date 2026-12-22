use repr_enum::repr_enum;
 
repr_enum! {
    /// Description format.
    #[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
    #[non_exhaustive]
    #[allow(missing_docs)]
    pub enum DescriptionFormat {
        ValueIsAdditive => "value_is_additive",
        ValueIsPercentage => "value_is_percentage",
        ValueIsInvertedPercentage => "value_is_inverted_percentage",
        ValueIsAdditivePercentage => "value_is_additive_percentage",
        ValueIsOr => "value_is_or",
        ValueIsDate => "value_is_date",
        ValueIsParticleIndex => "value_is_particle_index",
        ValueIsAccountId => "value_is_account_id",
        ValueIsItemDef => "value_is_item_def",
        ValueIsFromLookupTable => "value_is_from_lookup_table",
        VisualsMvmBoss => "visuals_mvm_boss",
        ValueIsKillstreakEffectIndex => "value_is_killstreakeffect_index",
        ValueIsKillstreakIdleEffectIndex => "value_is_killstreak_idleeffect_index",
    }
}
