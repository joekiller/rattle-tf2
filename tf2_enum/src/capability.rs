
use repr_enum::repr_enum;
repr_enum! {
    /// Capability.
    #[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
    #[non_exhaustive]
    pub enum Capability {
        /// Whether the item can be painted.
        Paintable => "paintable",
        /// Whether the item can be renamed.
        Nameable => "nameable",
        /// Whether the item can be crafted if purchased.
        CanCraftIfPurchased => "can_craft_if_purchased",
        /// Whether the item can be gift wrapped.
        CanGiftWrap => "can_gift_wrap",
        /// Whether the item can have a craft count.
        CanCraftCount => "can_craft_count",
        /// Whether the item can have a craft number.
        CanCraftMark => "can_craft_mark",
        /// Whether the item can be restored.
        CanBeRestored => "can_be_restored",
        /// Whether the item can have strange parts.
        StrangeParts => "strange_parts",
        /// Whether the item can be card upgraded.
        CanCardUpgrade => "can_card_upgrade",
        /// Whether the item can be strangified
        CanStrangify => "can_strangify",
        /// Whether the item can be killstreakified.
        CanKillstreakify => "can_killstreakify",
        /// Whether the item can be consumed.
        CanConsume => "can_consume",
        /// Whether the item can be unusualified.
        CanUnusualify => "can_unusualify",
        /// Whether the item can be collected.
        CanCollect => "can_collect",
        /// Whether the item can have a custom texture.
        CanCustomizeTexture => "can_customize_texture",
        /// Whether the item can have a spell page.
        CanSpellPage => "can_spell_page",
        /// Whether the item is decodable.
        Decodable => "decodable",
        /// Whether the item is duck upgradable.
        DuckUpgradable => "duck_upgradable",
        /// Whether the item is usable.
        Usable => "usable",
        /// Whether the item is usable in GC.
        UsableGc => "usable_gc",
        /// Whether the item is usable out of game.
        UsableOutOfGame => "usable_out_of_game",
    }
}
