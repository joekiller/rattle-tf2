use repr_enum::repr_enum;
use crate::{
    Attribute,
    AttributeDef,
    EffectType,
    ItemAttribute,
    TryFromIntAttributeValue,
};
use crate::error::TryFromPrimitiveError;

repr_enum! {
    /// Wear.
    ///
    /// The repr values are commonly associated with each wear on various platforms
    /// (<https://backpack.tf> or <https://marketplace.tf>). [`Wear::as_float`] refers to the values
    /// used in the schema. [`std::convert::TryFrom`] for [`f32`] and [`f64`] will try to convert to
    /// the appropriate wear variant.
    ///
    /// # Examples
    /// ```
    /// use std::convert::TryFrom;
    /// use tf2_enum::Wear;
    ///
    /// assert_eq!(Wear::try_from(0.6f32), Ok(Wear::FieldTested));
    /// ```
    #[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
    #[allow(missing_docs)]
    pub enum Wear: u32 {
        FactoryNew = 1 => "Factory New",
        MinimalWear = 2 => "Minimal Wear",
        FieldTested = 3 => "Field-Tested",
        WellWorn = 4 => "Well-Worn",
        BattleScarred = 5 => "Battle Scarred",
    }
}

impl Wear {
    /// Converts the wear to a float value.
    #[inline]
    pub fn as_float(&self) -> f32 {
        match self {
            Self::FactoryNew => 0.2,
            Self::MinimalWear => 0.4,
            Self::FieldTested => 0.6,
            Self::WellWorn => 0.8,
            Self::BattleScarred => 1.0,
        }
    }
}

impl Attribute for Wear {
    const DEFINDEX: u32 = 725;
    const USES_FLOAT_VALUE: bool = true;
    /// Represents the "set_item_texture_wear" attribute.
    const ATTRIBUTE: AttributeDef = AttributeDef {
        defindex: Self::DEFINDEX,
        name: "set_item_texture_wear",
        attribute_class: Some("set_item_texture_wear"),
        description_string: None,
        description_format: None,
        effect_type: EffectType::Positive,
        hidden: true,
        stored_as_integer: false,
    };
    
    /// Gets the attribute float value.
    fn attribute_float_value(&self) -> Option<f32> {
        // This could be done using arithmetic but this is a little more explicit.
        Some(self.as_float())
    }
}

impl TryFromIntAttributeValue for Wear {
    fn try_from_integer(value: u32) -> Option<Self> {
        Self::try_from(value).ok()
    }
    
    fn try_from_attribute_float_value(v: f32) -> Option<Self> {
        Self::try_from(v).ok()
    }
}

impl TryFrom<f64> for Wear {
    type Error = TryFromPrimitiveError<Self>;
    
    fn try_from(float_value: f64) -> Result<Wear, Self::Error> {
        Wear::try_from((float_value * 5.0).round() as u32)
    }
}

impl TryFrom<&f64> for Wear {
    type Error = TryFromPrimitiveError<Self>;
    
    fn try_from(float_value: &f64) -> Result<Wear, Self::Error> {
        Wear::try_from(*float_value)
    }
}

impl TryFrom<f32> for Wear {
    type Error = TryFromPrimitiveError<Self>;
    
    fn try_from(float_value: f32) -> Result<Wear, Self::Error> {
        Wear::try_from((float_value * 5.0).round() as u32)
    }
}

impl TryFrom<&f32> for Wear {
    type Error = TryFromPrimitiveError<Self>;
    
    fn try_from(float_value: &f32) -> Result<Wear, Self::Error> {
        Wear::try_from(*float_value)
    }
}

impl From<Wear> for ItemAttribute {
    fn from(val: Wear) -> Self {
        ItemAttribute {
            defindex: Wear::DEFINDEX,
            value: val.attribute_value(),
            float_value: val.attribute_float_value(),
        }
    }
}
