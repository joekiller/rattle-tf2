
use repr_enum::repr_enum;
repr_enum! {
    /// Drop type.
    #[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
    #[non_exhaustive]
    #[allow(missing_docs)]
    pub enum DropType {
        Drop => "drop",
        None => "none",
    }
}
