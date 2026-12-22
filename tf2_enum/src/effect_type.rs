
use repr_enum::repr_enum;
repr_enum! {
    /// Effect type.
    #[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
    #[non_exhaustive]
    #[allow(missing_docs)]
    pub enum EffectType {
        Neutral => "neutral",
        Positive => "positive",
        Negative => "negative",
        Unusual => "unusual",
        ValueIsFromLookupTable => "value_is_from_lookup_table",
        Strange => "strange",
    }
}
