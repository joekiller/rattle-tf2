use crate::constants::ONE_REF;
use crate::error::{ParseError, TryFromFloatCurrenciesError};
use crate::helpers;
use crate::types::Currency;
use crate::{FloatCurrencies, Rounding};
use std::fmt;
use std::cmp::{Ord, Ordering};
use op_ex::impl_op_ex;

/// For storing item currencies values.
#[derive(Debug, Default, Eq, PartialEq, Clone, Copy, Hash)]
pub struct Currencies {
    /// Amount of keys.
    pub keys: Currency,
    /// Amount of metal expressed as weapons. It's recommended to use the
    /// [`ONE_REF`](crate::ONE_REF), [`ONE_REC`](crate::ONE_REC), [`ONE_SCRAP`](crate::ONE_SCRAP),
    /// and [`ONE_WEAPON`](crate::ONE_WEAPON) constants to perform arithmetic.
    pub weapons: Currency,
}

impl Currencies {
    /// Creates a new [`Currencies`].
    #[inline] // no change
    pub fn new() -> Self {
        Self::default()
    }
    
    /// Converts a weapon value into the appropriate number of keys and weapons using the given
    /// key price (represented as weapons).
    /// 
    /// This method is [saturating](https://en.wikipedia.org/wiki/Saturation_arithmetic). No number
    /// of keys is worth anything at a key price of `0`, so then the whole value stays in weapons.
    /// 
    /// # Examples
    /// ```
    /// use tf2_price::{Currencies, ref_to_weps};
    /// 
    /// let key_price_weapons = ref_to_weps!(60);
    /// let currencies = Currencies::from_weapons(ref_to_weps!(80), key_price_weapons);
    /// 
    /// assert_eq!(currencies, Currencies { keys: 1, weapons: ref_to_weps!(20) });
    /// ```
    #[inline] // -77.764% improvement
    pub fn from_weapons(
        weapons: Currency,
        key_price_weapons: Currency,
    ) -> Self {
        // Dividing by zero would panic.
        if key_price_weapons == 0 {
            return Self {
                keys: 0,
                weapons,
            };
        }
        
        Self {
            // Division drops the remainder, so this rounds toward zero.
            keys: weapons.saturating_div(key_price_weapons),
            // The remainder is the weapons value. `MIN % -1` is 0, but `%` overflows on the way.
            weapons: weapons.wrapping_rem(key_price_weapons),
        }
    }
    
    /// Converts a weapon value into the appropriate number of keys and weapons using the given
    /// key price (represented as weapons).
    /// 
    /// Checks for safe conversion.
    /// 
    /// # Examples
    /// ```
    /// use tf2_price::{Currencies, ref_to_weps};
    /// 
    /// let key_price_weapons = ref_to_weps!(60);
    /// let currencies = Currencies::from_weapons(ref_to_weps!(80), key_price_weapons);
    /// 
    /// assert_eq!(currencies, Currencies { keys: 1, weapons: ref_to_weps!(20) });
    /// ```
    #[inline] // -58.006% improvement
    pub fn checked_from_weapons(
        weapons: Currency,
        key_price_weapons: Currency,
    ) -> Option<Self> {
        Some(Self {
            keys: weapons.checked_div(key_price_weapons)?,
            weapons: weapons.checked_rem(key_price_weapons)?,
        })
    }
    
    /// Converts from [`FloatCurrencies`] using the given key price (represented as weapons).
    /// 
    /// This method is [saturating](https://en.wikipedia.org/wiki/Saturation_arithmetic).
    /// 
    /// # Examples
    /// ```
    /// use tf2_price::{Currencies, FloatCurrencies, ref_to_weps};
    /// 
    /// let key_price_weapons = ref_to_weps!(60);
    /// let float_currencies = FloatCurrencies { keys: 1.5, metal: 0.0 };
    /// let currencies = Currencies::from_float_currencies_with(
    ///     float_currencies,
    ///     key_price_weapons,
    /// );
    /// 
    /// assert_eq!(currencies.keys, 1);
    /// assert_eq!(currencies.weapons, ref_to_weps!(30));
    /// ```
    #[inline] // -62.106% improvement
    pub fn from_float_currencies_with(
        currencies: FloatCurrencies,
        key_price_weapons: Currency,
    ) -> Self {
        let keys_weapons = (currencies.keys.fract() * key_price_weapons as f32).round();
        let weapons = helpers::get_weapons_from_metal_float(currencies.metal);
        
        Self {
            keys: currencies.keys as Currency,
            weapons: weapons.saturating_add(keys_weapons as Currency),
        }
    }
    
    /// Converts from [`FloatCurrencies`] using the given key price (represented as weapons).
    /// 
    /// Checks for safe conversion.
    /// 
    /// # Examples
    /// ```
    /// use tf2_price::{Currencies, FloatCurrencies, Currency, ref_to_weps};
    /// 
    /// let key_price_weapons = ref_to_weps!(60);
    /// let float_currencies = FloatCurrencies {
    ///     keys: 1.5,
    ///     metal: 0.0,
    /// };
    /// let currencies = Currencies::try_from_float_currencies_with(
    ///     float_currencies,
    ///     key_price_weapons,
    /// ).unwrap();
    /// 
    /// assert_eq!(currencies.keys, 1);
    /// assert_eq!(currencies.weapons, ref_to_weps!(30));
    /// ```
    /// 
    /// Attempt to convert where the keys value is out of bounds.
    /// ```
    /// use tf2_price::{Currencies, FloatCurrencies, Currency, ref_to_weps};
    /// 
    /// let key_price_weapons = ref_to_weps!(60);
    /// let float_currencies = FloatCurrencies {
    ///     keys: Currency::MAX as f32 * 2.0,
    ///     metal: 0.0,
    /// };
    /// let currencies = Currencies::try_from_float_currencies_with(
    ///     float_currencies,
    ///     key_price_weapons,
    /// );
    /// 
    /// // None, as the keys value is out of bounds.
    /// assert!(currencies.is_none());
    /// ```
    #[inline] // -94.380% improvement
    pub fn try_from_float_currencies_with(
        currencies: FloatCurrencies,
        key_price_weapons: Currency,
    ) -> Option<Self> {
        // Convert the integer part of the keys value.
        // Using trunc() is OK here in the event that keys is Infinity or NaN, the output is the
        // same value.
        let keys = helpers::strict_f32_to_currency(currencies.keys.trunc())?;
        // Take the remainder of the keys value.
        let keys_weapons = (currencies.keys.fract() * key_price_weapons as f32).round();
        // Convert the metal value to weapon, add the weapons from the remainder.
        let weapons = helpers::checked_get_weapons_from_metal_float(currencies.metal)?
            .checked_add(helpers::strict_f32_to_currency(keys_weapons)?)?;
        
        Some(Self {
            keys,
            weapons,
        })
    }
    
    /// Converts an f32 key value into `Currencies` using the given key price (represented as
    /// weapons).
    /// 
    /// # Examples
    /// ```
    /// use tf2_price::{Currencies, FloatCurrencies, ref_to_weps};
    /// 
    /// let key_price = ref_to_weps!(60);
    /// let currencies = Currencies::from_keys_f32(1.5, key_price);
    /// 
    /// assert_eq!(currencies.keys, 1);
    /// assert_eq!(currencies.weapons, ref_to_weps!(30));
    /// ```
    #[inline] // -86.743% improvement
    pub fn from_keys_f32(
        keys: f32,
        key_price_weapons: Currency,
    ) -> Self {
        Self {
            keys: keys as Currency,
            // A fraction such as 0.3 is stored as slightly less, so a cast alone would lose a
            // weapon. Rounding also agrees with `from_float_currencies_with`.
            weapons: (keys.fract() * key_price_weapons as f32).round() as Currency,
        }
    }
    
    /// Converts currencies to a weapon value using the given key price (represented as weapons).
    /// 
    /// This method is [saturating](https://en.wikipedia.org/wiki/Saturation_arithmetic).
    /// 
    /// # Examples
    /// ```
    /// use tf2_price::{Currencies, ref_to_weps};
    /// 
    /// let key_price = ref_to_weps!(50);
    /// let currencies = Currencies {
    ///     keys: 1,
    ///     weapons: ref_to_weps!(10),
    /// };
    /// 
    /// assert_eq!(currencies.to_weapons(key_price), ref_to_weps!(60));
    /// ```
    #[inline] // -83.139% improvement
    pub fn to_weapons(&self, key_price_weapons: Currency) -> Currency {
        helpers::to_metal(self.weapons, self.keys, key_price_weapons)
    }
    
    /// Converts currencies to a weapon value using the given key price (represented as weapons).
    /// In cases where the result overflows or underflows beyond the limit for [`Currency`], 
    /// `None` will be returned.
    /// 
    /// # Examples
    /// ```
    /// use tf2_price::{Currencies, Currency, ref_to_weps};
    /// 
    /// let key_price_weapons = ref_to_weps!(50);
    /// let currencies = Currencies {
    ///     keys: Currency::MAX,
    ///     weapons: ref_to_weps!(10),
    /// };
    /// 
    /// assert!(currencies.checked_to_weapons(key_price_weapons).is_none());
    /// ```
    #[inline] // -72.083% improvement
    pub fn checked_to_weapons(&self, key_price_weapons: Currency) -> Option<Currency> {
        helpers::checked_to_metal(self.weapons, self.keys, key_price_weapons)
    }
    
    /// Checks if the currencies do not contain any value.
    /// 
    /// # Examples
    /// ```
    /// use tf2_price::Currencies;
    /// 
    /// assert!(Currencies { keys: 0, weapons: 0 }.is_empty());
    /// ```
    #[inline] // no change
    pub fn is_empty(&self) -> bool {
        self.keys == 0 && self.weapons == 0
    }
    
    /// Rounds the weapon value using the given rounding method. Returns a new `Currencies`
    /// rather than mutating the original in-place.
    /// 
    /// "Up" is toward positive infinity and "down" toward negative infinity.
    /// [`Rounding::Refined`] takes the nearest refined, and a half goes away from zero, so a debt
    /// rounds as the same credit does. Results past the integer's bounds are saturated.
    /// 
    /// # Examples
    /// ```
    /// use tf2_price::{Currencies, Rounding, ref_to_weps};
    /// 
    /// let currencies = Currencies {
    ///     keys: 0,
    ///     weapons: ref_to_weps!(1.33),
    /// };
    /// 
    /// assert_eq!(currencies.round(&Rounding::Refined).weapons, ref_to_weps!(1));
    /// assert_eq!(currencies.round(&Rounding::UpRefined).weapons, ref_to_weps!(2));
    /// ```
    pub fn round(&self, rounding: &Rounding) -> Self {
        let mut new_currencies = *self;
        let weapons = self.weapons;
        // Remainder for refined &Rounding.
        let remainder = weapons % ONE_REF;
        
        new_currencies.weapons = match rounding {
            // Two weapons make a scrap, so only an odd number needs rounding.
            Rounding::UpScrap if weapons % 2 != 0 => weapons.saturating_add(1),
            Rounding::DownScrap if weapons % 2 != 0 => weapons.saturating_sub(1),
            // Move half a refined away from zero, and then drop the remainder, which moves back
            // toward zero.
            Rounding::Refined => {
                let half = ONE_REF / 2;
                let value = if weapons < 0 {
                    weapons.saturating_sub(half)
                } else {
                    weapons.saturating_add(half)
                };
                
                value - (value % ONE_REF)
            },
            // `remainder` has the sign of `weapons`, so subtracting it always moves toward zero.
            // For one of the two signs that is already the right way. The other needs one more
            // refined. No rounding is needed if there is no remainder.
            Rounding::UpRefined if remainder != 0 => if weapons > 0 {
                (weapons - remainder).saturating_add(ONE_REF)
            } else {
                weapons - remainder
            },
            Rounding::DownRefined if remainder != 0 => if weapons > 0 {
                weapons - remainder
            } else {
                (weapons - remainder).saturating_sub(ONE_REF)
            },
            // No rounding or already rounded.
            _ => weapons,
        };
        new_currencies
    }
    
    /// Neatens currencies. This converts the `weapons` over the `key_price_weapons` into `keys`.
    /// 
    /// This method is [saturating](https://en.wikipedia.org/wiki/Saturation_arithmetic).
    /// 
    /// # Examples
    /// ```
    /// use tf2_price::{Currencies, ref_to_weps};
    /// 
    /// let key_price_weapons = ref_to_weps!(50);
    /// let currencies = Currencies {
    ///     keys: 1,
    ///     weapons: ref_to_weps!(60),
    /// }.neaten(key_price_weapons);
    /// 
    /// assert_eq!(currencies, Currencies { keys: 2, weapons: ref_to_weps!(10) });
    /// ```
    #[inline] // -74.605% improvement
    pub fn neaten(&self, key_price_weapons: Currency) -> Self {
        Self::from_weapons(self.to_weapons(key_price_weapons), key_price_weapons)
    }
    
    /// Checks whether the currencies have enough `keys` and `weapons` to afford the `other`
    /// currencies. This is simply `self.keys >= other.keys && self.weapons >= other.weapons`.
    /// 
    /// # Examples
    /// ```
    /// use tf2_price::{Currencies, ref_to_weps};
    /// 
    /// let currencies = Currencies {
    ///     keys: 100,
    ///     weapons: ref_to_weps!(30),
    /// };
    /// 
    /// // We have at least 50 keys and 30 refined.
    /// assert!(currencies.can_afford(&Currencies { keys: 50, weapons: ref_to_weps!(30) }));
    /// // Not enough metal - we can't afford this.
    /// assert!(!currencies.can_afford(&Currencies { keys: 50, weapons: ref_to_weps!(100) }));
    /// ```
    #[inline] // no change
    pub fn can_afford(&self, other: &Self) -> bool {
        self.keys >= other.keys && self.weapons >= other.weapons
    }
    
    /// Checked integer multiplication. Computes `self * rhs` for each field, returning `None` if
    /// overflow occurred.
    /// 
    /// # Examples
    /// ```
    /// use tf2_price::{Currencies, Currency};
    /// 
    /// let currencies = Currencies {
    ///     keys: Currency::MAX,
    ///     weapons: 0,
    /// };
    /// 
    /// // Overflows, returns None.
    /// assert!(currencies.checked_mul(5).is_none());
    /// ```
    #[inline] // -50.427% improvement
    pub fn checked_mul(&self, rhs: Currency) -> Option<Self> {
        Some(Self {
            keys: self.keys.checked_mul(rhs)?,
            weapons: self.weapons.checked_mul(rhs)?,
        })
    }
    
    /// Checked integer division. Computes `self / rhs`, returning `None` if `rhs == 0` or the
    /// division results in overflow.
    #[inline] // -74.997% improvement
    pub fn checked_div(&self, rhs: Currency) -> Option<Self> {
        Some(Self {
            keys: self.keys.checked_div(rhs)?,
            weapons: self.weapons.checked_div(rhs)?,
        })
    }
    
    /// Adds currencies. `None` if the result overflows integer bounds.
    #[inline] // -55.690% improvement
    pub fn checked_add(&self, other: Self) -> Option<Self> {
        Some(Self {
            keys: self.keys.checked_add(other.keys)?,
            weapons: self.weapons.checked_add(other.weapons)?,
        })
    }
    
    /// Subtracts currencies. `None` if the result overflows integer bounds.
    #[inline] // -48.582% improvement
    pub fn checked_sub(&self, other: Self) -> Option<Self> {
        Some(Self {
            keys: self.keys.checked_sub(other.keys)?,
            weapons: self.weapons.checked_sub(other.weapons)?,
        })
    }
}

impl PartialEq<FloatCurrencies> for Currencies {
    /// Comparison with [`FloatCurrencies`] will fail if [`FloatCurrencies`] has a fractional key
    /// value, or a value that isn't a number or is out of bounds.
    /// 
    /// The floats are converted, and not the integers, since a large integer would be rounded.
    #[inline]
    fn eq(&self, other: &FloatCurrencies) -> bool {
        Currencies::try_from(other).is_ok_and(|other| *self == other)
    }
}

impl PartialOrd for Currencies {
    fn partial_cmp(&self, other: &Currencies) -> Option<Ordering> {
       Some(self.cmp(other))
    }
}

impl Ord for Currencies {
    fn cmp(&self, other:&Self) -> Ordering {
        if self.keys > other.keys {
            Ordering::Greater
        } else if self.keys < other.keys {
            Ordering::Less
        } else if self.weapons > other.weapons {
            Ordering::Greater
        } else if self.weapons < other.weapons {
            Ordering::Less
        } else {
            Ordering::Equal
        }
    }
}

impl_op_ex!(+ |a: &Currencies, b: &Currencies| -> Currencies { 
    Currencies {
        keys: a.keys.saturating_add(b.keys),
        weapons: a.weapons.saturating_add(b.weapons),
    } 
});

impl_op_ex!(- |a: &Currencies, b: &Currencies| -> Currencies { 
    Currencies {
        keys: a.keys.saturating_sub(b.keys),
        weapons: a.weapons.saturating_sub(b.weapons),
    }
});

impl_op_ex!(* |currencies: &Currencies, num: Currency| -> Currencies {
    Currencies {
        keys: currencies.keys.saturating_mul(num),
        weapons: currencies.weapons.saturating_mul(num),
    }
});

impl_op_ex!(/ |currencies: &Currencies, num: Currency| -> Currencies {
    Currencies {
        keys: currencies.keys.saturating_div(num),
        weapons: currencies.weapons.saturating_div(num),
    }
});

impl_op_ex!(* |currencies: &Currencies, num: f32| -> Currencies {
    Currencies { 
        keys: (currencies.keys as f32 * num).round() as Currency,
        weapons: (currencies.weapons as f32 * num).round() as Currency,
    }
});

impl_op_ex!(/ |currencies: &Currencies, num: f32| -> Currencies {
    Currencies {
        keys: (currencies.keys as f32 / num).round() as Currency,
        weapons: (currencies.weapons as f32 / num).round() as Currency,
    }
});

impl_op_ex!(+= |a: &mut Currencies, b: &Currencies| { 
    a.keys = a.keys.saturating_add(b.keys);
    a.weapons = a.weapons.saturating_add(b.weapons);
});

impl_op_ex!(-= |a: &mut Currencies, b: &Currencies| { 
    a.keys = a.keys.saturating_sub(b.keys);
    a.weapons = a.weapons.saturating_sub(b.weapons);
});

impl_op_ex!(*= |currencies: &mut Currencies, num: Currency| {
    currencies.keys = currencies.keys.saturating_mul(num);
    currencies.weapons = currencies.weapons.saturating_mul(num);
});

impl_op_ex!(/= |currencies: &mut Currencies, num: Currency| {
    currencies.keys = currencies.keys.saturating_div(num);
    currencies.weapons = currencies.weapons.saturating_div(num);
});

impl_op_ex!(*= |currencies: &mut Currencies, num: f32| {
    currencies.keys = (currencies.keys as f32 * num).round() as Currency;
    currencies.weapons = (currencies.weapons as f32 * num).round() as Currency;
});

impl_op_ex!(/= |currencies: &mut Currencies, num: f32| {
    currencies.keys = (currencies.keys as f32 / num).round() as Currency;
    currencies.weapons = (currencies.weapons as f32 / num).round() as Currency;
});

impl TryFrom<&str> for Currencies {
    type Error = ParseError;
    
    #[inline]
    fn try_from(string: &str) -> Result<Self, Self::Error>  {
        string.parse::<Self>()
    }
}

impl TryFrom<&String> for Currencies {
    type Error = ParseError;
    
    #[inline]
    fn try_from(string: &String) -> Result<Self, Self::Error> {
        Self::try_from(string.as_str())
    }
}

impl TryFrom<String> for Currencies {
    type Error = ParseError;
    
    #[inline]
    fn try_from(string: String) -> Result<Self, Self::Error> {
        Self::try_from(string.as_str())
    }
}

impl std::str::FromStr for Currencies {
    type Err = ParseError;
    
    #[inline]
    fn from_str(string: &str) -> Result<Self, Self::Err> {
        let (
            keys,
            weapons,
        ) = helpers::parse_currency_from_string(string)?;
        
        Ok(Self {
            keys,
            weapons,
        })
    }
}

/// Converts [`FloatCurrencies`] to [`Currencies`].
/// 
/// # Errors
/// - [`FloatCurrencies`] contains a fractional key value.
/// - [`FloatCurrencies`] contains a value that is out of bounds.
impl TryFrom<FloatCurrencies> for Currencies {
    type Error = TryFromFloatCurrenciesError;
    
    #[inline]
    fn try_from(currencies: FloatCurrencies) -> Result<Self, Self::Error> {
        if currencies.keys.fract() != 0.0 {
            return Err(TryFromFloatCurrenciesError::Fractional {
                fract: currencies.keys.fract(),
            });
        }
        
        let keys = helpers::strict_f32_to_currency(currencies.keys)
            .ok_or(TryFromFloatCurrenciesError::OutOfBounds {
                value: currencies.keys,
            })?;
        let weapons = helpers::checked_get_weapons_from_metal_float(currencies.metal)
            .ok_or(TryFromFloatCurrenciesError::OutOfBounds {
                value: currencies.metal,
            })?;
        
        Ok(Self {
            keys,
            weapons,
        })
    }
}

impl TryFrom<&FloatCurrencies> for Currencies {
    type Error = TryFromFloatCurrenciesError;
    
    /// Converts [`FloatCurrencies`] to [`Currencies`].
    /// 
    /// # Errors
    /// - [`FloatCurrencies`] contains a fractional key value.
    /// - [`FloatCurrencies`] contains a value that is out of bounds.
    #[inline]
    fn try_from(currencies: &FloatCurrencies) -> Result<Self, Self::Error> {
        Self::try_from(*currencies)
    }
}

impl fmt::Display for Currencies {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        fn format_keys(f: &mut fmt::Formatter, keys: Currency) -> fmt::Result {
            if keys == 1 {
                write!(f, "1 key")
            } else {
                write!(f, "{keys} keys")
            }
        }
        
        fn format_metal(f: &mut fmt::Formatter, weapons: Currency) -> fmt::Result {
            // The sign is written on its own, since the whole part of -0.33 is 0, which has none.
            let sign = if weapons < 0 { "-" } else { "" };
            let int = (weapons / ONE_REF).abs();
            let frac = (weapons % ONE_REF).abs() * 100 / ONE_REF;
            
            if frac == 0 {
                write!(f, "{sign}{int} ref")
            } else {
                write!(f, "{sign}{int}.{frac:02} ref")
            }
        }
        
        if self.is_empty() {
            write!(f, "0 keys, 0 ref")
        } else if self.keys != 0 && self.weapons != 0 {
            format_keys(f, self.keys)?;
            write!(f, ", ")?;
            format_metal(f, self.weapons)
        } else if self.keys != 0 {
            format_keys(f, self.keys)
        } else {
            // It can be assumed that metal is not zero.
            format_metal(f, self.weapons)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ref_to_weps;

    #[test]
    fn currencies_equal() {
        assert_eq!(
            Currencies {
                keys: 2,
                weapons: ref_to_weps!(23.44),
            },
            Currencies {
                keys: 2,
                weapons: ref_to_weps!(23.44),
            },
        );
    }
    
    #[test]
    fn currencies_not_equal() {
        assert_ne!(
            Currencies {
                keys: 2,
                weapons: ref_to_weps!(23.44),
            },
            Currencies {
                keys: 2,
                weapons: ref_to_weps!(23),
            },
        );
    }
    
    #[test]
    fn currencies_added() {
        assert_eq!(
            Currencies {
                keys: 10,
                weapons: ref_to_weps!(23),
            } + Currencies {
                keys: 5,
                weapons: ref_to_weps!(5),
            },
            Currencies {
                keys: 15,
                weapons: ref_to_weps!(28),
            },
        );
    }
    
    #[test]
    fn currencies_subtracted() {
        assert_eq!(
            Currencies {
                keys: 10,
                weapons: ref_to_weps!(10),
            } - Currencies {
                keys: 5,
                weapons: ref_to_weps!(5),
            },
            Currencies {
                keys: 5,
                weapons: ref_to_weps!(5),
            },
        );
    }
    
    #[test]
    fn currencies_multiplied_by_currency() {
        assert_eq!(
            Currencies {
                keys: 10,
                weapons: ref_to_weps!(10),
            } * 5,
            Currencies {
                keys: 50,
                weapons: ref_to_weps!(50),
            },
        );
    }
    
    #[test]
    fn currencies_divided_by_f32() {
        assert_eq!(
            Currencies {
                keys: 10,
                weapons: ref_to_weps!(10),
            } / 2.5,
            Currencies {
                keys: 4,
                weapons: ref_to_weps!(4),
            },
        );
    }
    
    #[test]
    fn currencies_divided_by_currency() {
        assert_eq!(
            Currencies {
                keys: 10,
                weapons: ref_to_weps!(10),
            } / 5,
            Currencies {
                keys: 2,
                weapons: ref_to_weps!(2),
            },
        );
    }
    
    #[test]
    fn currencies_multiplied_by_f32() {
        assert_eq!(
            Currencies {
                keys: 10,
                weapons: ref_to_weps!(10),
            } * 2.5,
            Currencies {
                keys: 25,
                weapons: ref_to_weps!(25),
            },
        );
    }
    
    #[test]
    fn currencies_mul_assign_currency() {
        let mut currencies = Currencies {
            keys: 10,
            weapons: ref_to_weps!(10),
        };
        
        currencies *= 2;
        
        assert_eq!(
            currencies,
            Currencies {
                keys: 20,
                weapons: ref_to_weps!(20),
            },
        );
    }
    
    #[test]
    fn currencies_mul_assign_f32() {
        let mut currencies = Currencies {
            keys: 10,
            weapons: ref_to_weps!(10),
        };
        
        currencies *= 2.5;
        
        assert_eq!(
            currencies,
            Currencies {
                keys: 25,
                weapons: ref_to_weps!(25),
            },
        );
    }
    
    #[test]
    fn currencies_div_assign_currency() {
        let mut currencies = Currencies {
            keys: 10,
            weapons: ref_to_weps!(10),
        };
        
        currencies /= 2;
        
        assert_eq!(
            currencies,
            Currencies {
                keys: 5,
                weapons: ref_to_weps!(5),
            },
        );
    }
    
    #[test]
    fn currencies_div_assign_f32() {
        let mut currencies = Currencies {
            keys: 10,
            weapons: ref_to_weps!(10),
        };
        
        currencies /= 2.5;
        
        assert_eq!(
            currencies,
            Currencies {
                keys: 4,
                weapons: ref_to_weps!(4),
            },
        );
    }
    
    #[test]
    fn parses_currencies_from_string() {
        let currencies = Currencies::try_from("2 keys, 23.44 ref").unwrap();
        
        assert_eq!(currencies.keys, 2);
        assert_eq!(currencies.weapons, 422);
    }
    
    #[test]
    fn parses_currencies_from_string_case_insensitive() {
        let currencies = Currencies::try_from("2 KeYs, 23.44 ReF").unwrap();
        
        assert_eq!(currencies.keys, 2);
        assert_eq!(currencies.weapons, 422);
    }
    
    #[test]
    fn parses_currencies_from_string_only_keys() {
        let currencies = Currencies::try_from("1 key").unwrap();
        
        assert_eq!(currencies.keys, 1);
        assert_eq!(currencies.weapons, 0);
    }
    
    #[test]
    fn parses_currencies_from_string_only_metal() {
        let currencies = Currencies::try_from("2 ref").unwrap();
        
        assert_eq!(currencies.keys, 0);
        assert_eq!(currencies.weapons, ref_to_weps!(2));
    }
    
    #[test]
    fn parses_empty_currencies() {
        let currencies = Currencies::try_from("0 keys, 0 ref").unwrap();
        
        assert_eq!(currencies.keys, 0);
        assert_eq!(currencies.weapons, 0);
    }
    
    #[test]
    fn parses_currencies_from_string_invalid_currencies() {
        assert!(Currencies::try_from("what").is_err());
    }
    
    #[test]
    fn parses_currencies_from_string_invalid_currencies_extra() {
        assert!(Currencies::try_from("2 keys, 3 what").is_err());
    }
    
    #[test]
    fn parses_currencies_checks_span() {
        let s = "2 keys, 3 what";
        
        if let Err(ParseError::InvalidCurrencyName { span, .. }) = s.parse::<Currencies>() {
            assert_eq!(span.start, 10);
            assert_eq!(span.end, 14);
            assert_eq!(&s[span.start..span.end], "what");
        } else {
            panic!("Expected ParseError");
        }
    }
    
    #[test]
    fn prints_empty_currencies() {
        assert_eq!(Currencies::default().to_string(), "0 keys, 0 ref");
    }
    
    #[test]
    fn prints_huge_currencies() {
        assert_eq!(Currencies {
            keys: 1000000,
            weapons: 1000000,
        }.to_string(), "1000000 keys, 55555.55 ref");
    }
    
    #[test]
    fn gets_correct_value_from_weapons() {
        assert_eq!(
            Currencies::from_weapons(9, 10),
            Currencies {
                keys: 0,
                weapons: 9,
            },
        );
    }
    
    #[test]
    fn gets_correct_value_from_weapons_with_keys() {
        assert_eq!(
            Currencies::from_weapons(10, 10),
            Currencies {
                keys: 1,
                weapons: 0,
            },
        );
    }
    
    #[test]
    fn gets_correct_value_from_weapons_with_keys_and_weapons() {
        assert_eq!(
            Currencies::from_weapons(11, 10),
            Currencies {
                keys: 1,
                weapons: 1,
            },
        );
    }
    
    #[test]
    fn gets_correct_value_from_keys_f32() {
        assert_eq!(
            Currencies::from_keys_f32(1.5, 10),
            Currencies {
                keys: 1,
                weapons: 5,
            },
        );
    }
    
    #[test]
    fn formats_currencies() {
        let currencies = Currencies {
            keys: 2,
            weapons: ref_to_weps!(23.44),
        };
        
        assert_eq!(format!("{currencies}"), "2 keys, 23.44 ref");
    }
    
    #[test]
    fn formats_empty_currencies() {
        let currencies = Currencies::new();
        
        assert_eq!(format!("{currencies}"), "0 keys, 0 ref");
    }
    
    #[test]
    fn formats_currencies_singular() {
        let currencies = Currencies {
            keys: 1,
            weapons: ref_to_weps!(23.44),
        };
        
        assert_eq!(format!("{currencies}"), "1 key, 23.44 ref");
    }
    
    #[test]
    fn formats_currencies_with_no_trailing_decimal_places() {
        let currencies = Currencies {
            keys: 2,
            weapons: ref_to_weps!(23),
        };
        
        assert_eq!(format!("{currencies}"), "2 keys, 23 ref");
    }
    
    #[test]
    fn formats_currencies_with_no_weapons() {
        let currencies = Currencies {
            keys: 2,
            weapons: 0,
        };
        
        assert_eq!(format!("{currencies}"), "2 keys");
    }
    
    #[test]
    fn converts_to_weapons() {
        let currencies = Currencies {
            keys: 1,
            weapons: ref_to_weps!(23.44),
        };
        let value = currencies.to_weapons(422);
        
        assert_eq!(value, 844);
    }
    
    #[test]
    fn rounds_weapons_down() {
        let currencies = Currencies {
            keys: 1,
            weapons: ref_to_weps!(23.44) + 1,
        };
        
        assert_eq!(currencies.round(&Rounding::DownScrap).weapons, 422);
    }
    
    #[test]
    fn rounds_weapons_down_refined() {
        let currencies = Currencies {
            keys: 1,
            weapons: ref_to_weps!(23.44),
        };
        
        assert_eq!(currencies.round(&Rounding::DownRefined).weapons, ref_to_weps!(23));
    }
    
    #[test]
    fn rounds_weapons_up_refined_negative() {
        let currencies = Currencies {
            keys: 1,
            weapons: -ref_to_weps!(22.88),
        };
        
        assert_eq!(currencies.round(&Rounding::UpRefined).weapons, -ref_to_weps!(22));
    }
    
    #[test]
    fn rounds_weapons_up_refined_negative_whole_value() {
        let currencies = Currencies {
            keys: 1,
            weapons: -ref_to_weps!(23),
        };
        
        assert_eq!(currencies.round(&Rounding::UpRefined).weapons, -ref_to_weps!(23));
    }
    
    #[test]
    fn rounds_weapons_down_refined_negative() {
        let currencies = Currencies {
            keys: 1,
            weapons: -ref_to_weps!(22.88),
        };
        
        assert_eq!(currencies.round(&Rounding::DownRefined).weapons, -ref_to_weps!(23));
    }
    
    #[test]
    fn rounds_weapons_down_refined_negative_whole_value() {
        let currencies = Currencies {
            keys: 1,
            weapons: -ref_to_weps!(23),
        };
        
        assert_eq!(currencies.round(&Rounding::DownRefined).weapons, -ref_to_weps!(23));
    }
    
    #[test]
    fn rounds_weapons_down_refined_whole_value() {
        let currencies = Currencies {
            keys: 1,
            weapons: ref_to_weps!(23),
        };
        
        assert_eq!(currencies.round(&Rounding::DownRefined).weapons, ref_to_weps!(23));
    }
    
    #[test]
    fn rounds_weapons_up_refined() {
        let currencies = Currencies {
            keys: 1,
            weapons: ref_to_weps!(23.44),
        };
        
        assert_eq!(currencies.round(&Rounding::UpRefined).weapons, ref_to_weps!(24));
    }
    
    #[test]
    fn rounds_weapons_up_refined_whole_value() {
        let currencies = Currencies {
            keys: 1,
            weapons: ref_to_weps!(23),
        };
        
        assert_eq!(currencies.round(&Rounding::UpRefined).weapons, ref_to_weps!(23));
    }
    
    #[test]
    fn rounds_weapons_refined_down_correctly() {
        let currencies = Currencies {
            keys: 1,
            weapons: ref_to_weps!(23.44),
        };
        
        assert_eq!(currencies.round(&Rounding::Refined).weapons, ref_to_weps!(23));
    }
    
    #[test]
    fn rounds_weapons_refined_down_correctly_whole_value() {
        let currencies = Currencies {
            keys: 1,
            weapons: ref_to_weps!(23),
        };
        
        assert_eq!(currencies.round(&Rounding::Refined).weapons, ref_to_weps!(23));
    }
    
    #[test]
    fn rounds_weapons_refined_up_correctly() {
        let currencies = Currencies {
            keys: 1,
            weapons: ref_to_weps!(23.55),
        };
        
        assert_eq!(currencies.round(&Rounding::Refined).weapons, ref_to_weps!(24));
    }
    
    #[test]
    fn rounds_weapons_up() {
        let currencies = Currencies {
            keys: 1,
            weapons: ref_to_weps!(23.44) + 1,
        };
        
        assert_eq!(currencies.round(&Rounding::UpScrap).weapons, 424);
    }
    
    #[test]
    fn neatens() {
        let currenices = Currencies {
            keys: 1,
            weapons: ref_to_weps!(110),
        };
        
        assert_eq!(
            currenices.neaten(ref_to_weps!(50)),
            Currencies {
                keys: 3,
                weapons: ref_to_weps!(10),
            },
        );
    }
    
    #[test]
    fn neatens_negative() {
        let currencies = Currencies {
            keys: 1,
            weapons: -ref_to_weps!(110),
        };
        
        assert_eq!(
            currencies.neaten(ref_to_weps!(50)),
            Currencies {
                keys: -1,
                weapons: -ref_to_weps!(10),
            },
        );
    }
    
    #[test]
    fn neatens_negative_result_should_be_positive() {
        let currencies = Currencies {
            keys: 2,
            weapons: -ref_to_weps!(60),
        };
        
        assert_eq!(
            currencies.neaten(ref_to_weps!(50)),
            Currencies {
                keys: 0,
                weapons: ref_to_weps!(40),
            },
        );
    }
    
    #[test]
    fn to_weapons_with_negative_keys() {
        let key_price_weapons = ref_to_weps!(10);
        let currencies = Currencies {
            keys: -10,
            // 2 keys of metal, so the total should be -8 keys
            weapons: key_price_weapons * 2,
        };
        
        assert_eq!(currencies.to_weapons(key_price_weapons), -(key_price_weapons * 8));
    }
    
    #[test]
    fn greater_than() {
        let a = Currencies { keys: 1, weapons: 5 };
        let b = Currencies { keys: 0, weapons: 10 };
        
        assert!(a > b);
    }
    
    #[test]
    fn less_than() {
        let a = Currencies { keys: 0, weapons: 1 };
        let b = Currencies { keys: 0, weapons: 4 };
        
        assert!(a < b);
    }
    
    #[test]
    fn sorts() {
        let mut currencies = [Currencies { keys: 2, weapons: 4 },
            Currencies { keys: 0, weapons: 2 },
            Currencies { keys: 10, weapons: 4 }];
        
        // lowest to highest
        currencies.sort();
        
        assert_eq!(
            *currencies.iter().next_back().unwrap(),
            Currencies { keys: 10, weapons: 4 },
        );
    }
    
    #[test]
    fn to_weapons_saturating_integer_bounds() {
        let key_price_weapons = ref_to_weps!(50);
        
        assert_eq!(
            Currencies {
                keys: Currency::MAX - 100,
                weapons: 0,
            }.to_weapons(key_price_weapons),
            Currency::MAX,
        );
        assert_eq!(
            Currencies {
                keys: Currency::MAX - 100,
                weapons: 0,
            }.to_weapons(-key_price_weapons),
            Currency::MIN,
        );
        assert_eq!(
            Currencies {
                keys: 1,
                weapons: Currency::MAX,
            }.to_weapons(key_price_weapons),
            Currency::MAX,
        );
        assert_eq!(
            Currencies {
                keys: -1,
                weapons: Currency::MIN,
            }.to_weapons(key_price_weapons),
            Currency::MIN,
        );
        assert_eq!(
            Currencies {
                keys: 1,
                weapons: Currency::MIN,
            }.to_weapons(key_price_weapons),
            Currency::MIN + key_price_weapons,
        );
    }
    
    #[test]
    fn checked_mul() {
        assert_eq!(
            Currencies {
                keys: 2,
                weapons: 0,
            }.checked_mul(Currency::MAX),
            None,
        );
    }
    
    #[test]
    fn checked_add() {
        assert_eq!(
            Currencies {
                keys: 2,
                weapons: 0,
            }.checked_add(Currencies {
                keys: Currency::MAX,
                weapons: 0,
            }),
            None,
        );
    }
    
    #[test]
    fn checked_to_weapons() {
        assert_eq!(
            Currencies {
                keys: Currency::MAX,
                weapons: 0,
            }.checked_to_weapons(Currency::MAX),
            None,
        );
    }
    
    #[test]
    fn checked_to_weapons_correct_value() {
        assert_eq!(
            Currencies {
                keys: 10,
                weapons: 5,
            }.checked_to_weapons(10),
            Some(105),
        );
    }
    
    #[test]
    fn from_float_currencies() {
        let float_currencies = FloatCurrencies {
            keys: 1.0,
            metal: 1.33,
        };
        let currencies = Currencies::try_from(float_currencies).unwrap();
        
        assert_eq!(currencies.weapons, ref_to_weps!(1.33));
    }
    
    #[test]
    fn from_float_currencies_infinity() {
        assert!(Currencies::try_from(FloatCurrencies {
            keys: f32::INFINITY,
            metal: 1.33,
        }).is_err());
        assert!(Currencies::try_from(FloatCurrencies {
            keys: f32::NEG_INFINITY,
            metal: 1.33,
        }).is_err());
    }
    
    #[test]
    fn from_float_currencies_nan() {
        assert!(Currencies::try_from(FloatCurrencies {
            keys: f32::NAN,
            metal: 1.33,
        }).is_err());
        assert!(Currencies::try_from(FloatCurrencies {
            keys: f32::NAN,
            metal: 1.33,
        }).is_err());
    }
    
    #[test]
    fn from_float_currencies_does_not_overflow_bounds() {
        assert!(Currencies::try_from(FloatCurrencies {
            keys: Currency::MAX as f32 * 2.0,
            metal: 1.33,
        }).is_err());
    }
    
    #[test]
    fn can_hash() {
        let mut hash = std::collections::HashMap::<Currencies, i32>::new();
        
        hash.insert(Currencies {
            keys: 1,
            weapons: 1,
        }, 1);
        hash.insert(Currencies {
            keys: 1,
            weapons: 2,
        }, 1);
        
        if let Some(value) = hash.get_mut(&Currencies {
            keys: 1,
            weapons: 1,
        }) {
            *value += 1;
        }
        
        assert_eq!(
            hash.get(&Currencies {
                keys: 1,
                weapons: 1,
            }),
            Some(&2),
        );
        assert_eq!(
            hash.get(&Currencies {
                keys: 1,
                weapons: 2,
            }),
            Some(&1),
        );
    }
    
    // The tests below are new in the port. Each fails on tf2-price 0.14.0.
    
    #[test]
    fn regression_formats_negative_metal_below_one_refined() {
        assert_eq!(Currencies { keys: 0, weapons: -6 }.to_string(), "-0.33 ref");
        assert_eq!(Currencies { keys: 1, weapons: -24 }.to_string(), "1 key, -1.33 ref");
        // The original panics on this one, since `MIN.abs()` overflows.
        assert!(Currencies { keys: 0, weapons: Currency::MIN }.to_string().starts_with('-'));
    }
    
    #[test]
    fn regression_rounds_a_debt_to_the_nearest_refined() {
        let round = |weapons| Currencies { keys: 0, weapons }.round(&Rounding::Refined).weapons;
        
        assert_eq!(round(-ref_to_weps!(23.55)), -ref_to_weps!(24));
        assert_eq!(round(-ref_to_weps!(23.44)), -ref_to_weps!(23));
        
        for weapons in 0..200 {
            assert_eq!(round(-weapons), -round(weapons));
        }
    }
    
    #[test]
    fn regression_rounding_saturates() {
        let max = Currencies { keys: 0, weapons: Currency::MAX };
        let min = Currencies { keys: 0, weapons: Currency::MIN };
        
        assert_eq!(max.round(&Rounding::UpScrap).weapons, Currency::MAX);
        assert_eq!(max.round(&Rounding::UpRefined).weapons, Currency::MAX);
        assert_eq!(min.round(&Rounding::DownRefined).weapons, Currency::MIN);
        assert_eq!(max.round(&Rounding::Refined).weapons % ONE_REF, 0);
    }
    
    #[test]
    fn regression_from_weapons_with_no_key_price() {
        assert_eq!(Currencies::from_weapons(5, 0), Currencies { keys: 0, weapons: 5 });
        assert_eq!(Currencies { keys: 3, weapons: 5 }.neaten(0), Currencies { keys: 0, weapons: 5 });
        assert_eq!(Currencies::from_weapons(Currency::MIN, -1), Currencies { keys: Currency::MAX, weapons: 0 });
    }
    
    #[test]
    fn regression_from_keys_f32_rounds() {
        assert_eq!(Currencies::from_keys_f32(2.3, 900), Currencies { keys: 2, weapons: 270 });
        
        for hundredths in 0..2000 {
            let keys = hundredths as f32 / 100.0;
            
            assert_eq!(
                Currencies::from_keys_f32(keys, 900),
                Currencies::from_float_currencies_with(FloatCurrencies { keys, metal: 0.0 }, 900),
            );
        }
    }
    
    #[test]
    fn regression_error_spans_point_at_the_word() {
        assert_eq!(
            "2 keys, 3 ref 3".parse::<Currencies>(),
            Err(ParseError::UnexpectedToken { span: 14..15 }),
        );
        assert_eq!(
            "2 keys, 3 ke".parse::<Currencies>(),
            Err(ParseError::InvalidCurrencyName { span: 10..12 }),
        );
    }
    
    #[test]
    fn regression_refuses_metal_that_is_not_a_number_of_weapons() {
        for text in ["nan ref", "inf ref", "-inf ref", "1e30 ref"] {
            assert_eq!(text.parse::<Currencies>(), Err(ParseError::MetalOutOfBounds), "{text}");
        }
    }
    
    #[test]
    fn regression_large_metal_survives_text() {
        let currencies = Currencies { keys: 0, weapons: 18_000_019 };
        
        assert_eq!(currencies.to_string().parse::<Currencies>(), Ok(currencies));
    }
    
    #[test]
    fn regression_comparison_with_floats_is_symmetric() {
        let float = FloatCurrencies { keys: 16_777_216.0, metal: 0.0 };
        let exact = Currencies { keys: 16_777_217, weapons: 0 };
        let not_a_number = FloatCurrencies { keys: 0.0, metal: f32::NAN };
        
        assert!(exact != float && float != exact);
        assert!(Currencies::default() != not_a_number && not_a_number != Currencies::default());
    }
}
