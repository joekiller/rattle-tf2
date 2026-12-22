
use repr_enum::repr_enum;
repr_enum! {
    /// Holiday restriction.
    #[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
    #[non_exhaustive]
    #[allow(missing_docs)]
    pub enum HolidayRestriction {
        Birthday => "birthday",
        Christmas => "christmas",
        Halloween => "halloween",
        HalloweenOrFullmoon => "halloween_or_fullmoon",
    }
}
