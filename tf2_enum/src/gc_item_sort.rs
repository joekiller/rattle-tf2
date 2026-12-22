
use repr_enum::repr_enum;
repr_enum! {
    /// GC item sort. Used when sending a `CMsgSortItems` request.
    #[derive(Debug, Hash, Eq, PartialEq, Ord, PartialOrd, Clone, Copy)]
    #[allow(missing_docs)]
    pub enum GCItemSort: u32 {
        /// This won't do anything, but can be used as a safe "header" value
        NoSort = 0 => "NoSort",
        /// Sorts items by name.
        SortByName = 1 => "SortByName",
        /// Sorts items by defindex.
        SortByDefIndex = 2 => "SortByDefIndex",
        /// Sorts items by quality.
        SortByRarity = 3 => "SortByRarity",
        /// Sorts items by type.
        SortByType = 4 => "SortByType",
        /// Sorts items by date acquired.
        SortByDate = 5 => "SortByDate",
        /// Not sure.
        GameSpecificBase = 100 => "GameSpecificBase",
    }
}
