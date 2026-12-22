use crate::helpers;
use crate::types::Currency;
use crate::error::ParseError;
use crate::Currencies;
use std::fmt;
use std::cmp::{Ord, Ordering};
use op_ex::impl_op_ex;

/// For storing floating point values of currencies. This is useful for retaining the original
/// values from responses. Convert to [`Currencies`] to perform precise arithmetical operations or
/// comparisons.
/// 
/// # Examples
/// ```
/// use tf2_price::{FloatCurrencies, Currencies, ref_to_weps};
/// 
/// let float_currencies = FloatCurrencies {
///     keys: 1.0,
///     metal: 1.33,
/// };
/// let mut currencies = Currencies::try_from(float_currencies).unwrap();
/// 
/// assert_eq!(currencies.keys, 1);
/// assert_eq!(currencies.weapons, ref_to_weps!(1.33));
/// ```
#[derive(Debug, Default, Clone, Copy)]
pub struct FloatCurrencies {
    /// Amount of keys.
    pub keys: f32,
    /// Amount of metal expressed as a float e.g. "1.33 ref". Unlike [`Currencies`], this
    /// **is not** represented as weapons. This is meant to retain the original values from
    /// responses.
    pub metal: f32,
}

impl PartialOrd for FloatCurrencies {
    fn partial_cmp(&self, other: &FloatCurrencies) -> Option<Ordering> {
       Some(self.cmp(other))
    }
}

impl Ord for FloatCurrencies {
    /// Compares keys and then metal. A NaN is above every number and equal to itself, so this is a
    /// total order and sorting works.
    fn cmp(&self, other: &Self) -> Ordering {
        helpers::order_floats(self.keys, other.keys)
            .then(helpers::order_floats(self.metal, other.metal))
    }
}

impl PartialEq for FloatCurrencies {
    /// Agrees with `cmp`, as [`Eq`] and [`Ord`] require. A derived `==` would make a NaN differ
    /// from itself.
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for FloatCurrencies {}

impl FloatCurrencies {
    /// Creates a new [`FloatCurrencies`].
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }
    
    /// Converts currencies to a value in weapons using the given key price (represented as
    /// weapons). Rounds float conversions.
    /// 
    /// This method is [saturating](https://en.wikipedia.org/wiki/Saturation_arithmetic).
    /// 
    /// # Examples
    /// ```
    /// use tf2_price::{FloatCurrencies, ref_to_weps};
    /// 
    /// let key_price_weapons = ref_to_weps!(50);
    /// let currencies = FloatCurrencies {
    ///     keys: 1.0,
    ///     metal: 5.0,
    /// };
    /// 
    /// // 1.0 * 50 refined + 5 refined = 55 refined
    /// assert_eq!(currencies.to_weapons(key_price_weapons), ref_to_weps!(55));
    /// ```
    #[inline]
    pub fn to_weapons(
        &self,
        key_price_weapons: Currency,
    ) -> Currency {
        let keys_weapons = (self.keys * key_price_weapons as f32).round() as Currency;
        
        helpers::get_weapons_from_metal_float(self.metal).saturating_add(keys_weapons)
    }
    
    /// Converts currencies to a value in weapons using the given key price (represented as
    /// weapons).
    /// 
    /// Checks for safe conversion.
    /// 
    /// In cases where the result overflows or underflows beyond the limit for
    /// [`Currency`], `None` is returned. Currencies containing NaN or Infinity values will also
    /// return `None`.
    /// 
    /// # Examples
    /// ```
    /// use tf2_price::{Currency, FloatCurrencies, ref_to_weps};
    /// 
    /// let key_price_weapons = ref_to_weps!(50);
    /// let currencies = FloatCurrencies {
    ///     keys: Currency::MAX as f32 + 1.0,
    ///     metal: 0.0,
    /// };
    /// 
    /// assert!(currencies.checked_to_weapons(key_price_weapons).is_none());
    /// ```
    #[inline]
    pub fn checked_to_weapons(
        &self,
        key_price_weapons: Currency,
    ) -> Option<Currency> {
        let keys_weapons_float = (self.keys * key_price_weapons as f32).round();
        let keys_weapons = helpers::strict_f32_to_currency(keys_weapons_float)?;
        
        helpers::checked_get_weapons_from_metal_float(self.metal)?.checked_add(keys_weapons)
    }
    
    /// Checks if the currencies do not contain any value.
    /// 
    /// # Examples
    /// ```
    /// use tf2_price::FloatCurrencies;
    /// 
    /// let mut currencies = FloatCurrencies::default();
    /// assert!(currencies.is_empty());
    /// 
    /// // Keys now has a value other than 0.0.
    /// currencies.keys = 1.0;
    /// assert!(!currencies.is_empty());
    /// ```
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.keys == 0.0 && self.metal == 0.0
    }
    
    /// Checks whether the currencies have enough keys and metal to afford the `other` currencies.
    /// This is simply `self.keys >= other.keys && self.metal >= other.metal`.
    /// 
    /// # Examples
    /// ```
    /// use tf2_price::FloatCurrencies;
    /// 
    /// let currencies = FloatCurrencies {
    ///     keys: 100.0,
    ///     metal: 30.0,
    /// };
    /// 
    /// // We have at least 50 keys and 30 metal.
    /// assert!(currencies.can_afford(&FloatCurrencies {
    ///     keys: 50.0,
    ///     metal: 30.0,
    /// }));
    /// // Not enough metal - we can't afford this.
    /// assert!(!currencies.can_afford(&FloatCurrencies {
    ///     keys: 50.0,
    ///     metal: 100.0,
    /// }));
    /// ```
    #[inline]
    pub fn can_afford(&self, other: &Self) -> bool {
        self.keys >= other.keys && self.metal >= other.metal
    }
}

impl PartialEq<Currencies> for FloatCurrencies {
    /// The same comparison as the other way around.
    fn eq(&self, other: &Currencies) -> bool {
        other == self
    }
}

impl_op_ex!(+ |a: &FloatCurrencies, b: &FloatCurrencies| -> FloatCurrencies { 
    FloatCurrencies {
        keys: a.keys + b.keys,
        metal: a.metal + b.metal,
    } 
});

impl_op_ex!(+ |a: &FloatCurrencies, b: &Currencies| -> FloatCurrencies { 
    FloatCurrencies {
        keys: a.keys + b.keys as f32,
        // Convert the value in weapons to a value in refined before applying the operation.
        metal: a.metal + helpers::get_metal_float_from_weapons(b.weapons),
    } 
});

impl_op_ex!(+ |a: &Currencies, b: &FloatCurrencies| -> FloatCurrencies { 
    FloatCurrencies {
        keys: a.keys as f32 + b.keys,
        // Convert the value in weapons to a value in refined before applying the operation.
        metal: helpers::get_metal_float_from_weapons(a.weapons) + b.metal,
    } 
});

impl_op_ex!(- |a: &FloatCurrencies, b: &FloatCurrencies| -> FloatCurrencies { 
    FloatCurrencies {
        keys: a.keys - b.keys,
        metal: a.metal - b.metal,
    }
});

impl_op_ex!(- |a: &FloatCurrencies, b: &Currencies| -> FloatCurrencies { 
    FloatCurrencies {
        keys: a.keys - b.keys as f32,
        // Convert the value in weapons to a value in refined before applying the operation.
        metal: a.metal - helpers::get_metal_float_from_weapons(b.weapons),
    } 
});

impl_op_ex!(- |a: &Currencies, b: &FloatCurrencies| -> FloatCurrencies { 
    FloatCurrencies {
        keys: a.keys as f32 - b.keys,
        // Convert the value in weapons to a value in refined before applying the operation.
        metal: helpers::get_metal_float_from_weapons(a.weapons) - b.metal,
    } 
});

impl_op_ex!(* |currencies: &FloatCurrencies, num: Currency| -> FloatCurrencies {
    FloatCurrencies {
        keys: currencies.keys * num as f32,
        metal: currencies.metal * num as f32,
    }
});

impl_op_ex!(/ |currencies: &FloatCurrencies, num: Currency| -> FloatCurrencies {
    FloatCurrencies {
        keys: currencies.keys / num as f32,
        metal: currencies.metal / num as f32,
    }
});

impl_op_ex!(* |currencies: &FloatCurrencies, num: f32| -> FloatCurrencies {
    FloatCurrencies { 
        keys: currencies.keys * num,
        metal: currencies.metal * num,
    }
});

impl_op_ex!(/ |currencies: &FloatCurrencies, num: f32| -> FloatCurrencies {
    FloatCurrencies {
        keys: currencies.keys / num,
        metal: currencies.metal / num,
    }
});

impl_op_ex!(+= |a: &mut FloatCurrencies, b: &FloatCurrencies| { 
    a.keys += b.keys;
    a.metal += b.metal;
});

impl_op_ex!(-= |a: &mut FloatCurrencies, b: &FloatCurrencies| { 
    a.keys -= b.keys;
    a.metal -= b.metal;
});

impl_op_ex!(+= |a: &mut FloatCurrencies, b: &Currencies| { 
    a.keys += b.keys as f32;
    // Convert the value in weapons to a value in refined before applying the operation.
    a.metal += helpers::get_metal_float_from_weapons(b.weapons);
});

impl_op_ex!(-= |a: &mut FloatCurrencies, b: &Currencies| { 
    a.keys -= b.keys as f32;
    // Convert the value in weapons to a value in refined before applying the operation.
    a.metal -= helpers::get_metal_float_from_weapons(b.weapons);
});

impl_op_ex!(*= |a: &mut FloatCurrencies, b: Currency| { 
    a.keys *= b as f32;
    a.metal *= b as f32;
});

impl_op_ex!(/= |a: &mut FloatCurrencies, b: Currency| { 
    a.keys /= b as f32;
    a.metal /= b as f32;
});

impl_op_ex!(*= |a: &mut FloatCurrencies, b: f32| { 
    a.keys *= b;
    a.metal *= b;
});

impl_op_ex!(/= |a: &mut FloatCurrencies, b: f32| { 
    a.keys /= b;
    a.metal /= b;
});

impl TryFrom<&str> for FloatCurrencies {
    type Error = ParseError;
    
    #[inline]
    fn try_from(string: &str) -> Result<Self, Self::Error>  {
        string.parse::<Self>()
    }
}

impl TryFrom<&String> for FloatCurrencies {
    type Error = ParseError;
    
    #[inline]
    fn try_from(string: &String) -> Result<Self, Self::Error> {
        Self::try_from(string.as_str())
    }
}

impl TryFrom<String> for FloatCurrencies {
    type Error = ParseError;
    
    #[inline]
    fn try_from(string: String) -> Result<Self, Self::Error> {
        Self::try_from(string.as_str())
    }
}

impl std::str::FromStr for FloatCurrencies {
    type Err = ParseError;
    
    #[inline]
    fn from_str(string: &str) -> Result<Self, Self::Err> {
        let (keys, metal) = helpers::parse_float_from_string(string)?;
        
        Ok(Self {
            keys,
            metal,
        })
    }
}

impl From<Currencies> for FloatCurrencies {
    #[inline]
    fn from(currencies: Currencies) -> Self {
        Self {
            keys: currencies.keys as f32,
            metal: helpers::get_metal_float_from_weapons(currencies.weapons),
        }
    }
}

impl From<&Currencies> for FloatCurrencies {
    #[inline]
    fn from(currencies: &Currencies) -> Self {
        Self::from(*currencies)
    }
}

impl fmt::Display for FloatCurrencies {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        fn print_keys(f: &mut fmt::Formatter, keys: f32) -> fmt::Result {
            if keys == 1.0 {
                write!(f, "1 key")
            } else {
                if keys.fract() == 0.0 {
                    write!(f, "{}", keys as Currency)?;
                } else {
                    write!(f, "{keys:.2}")?;
                }
                
                write!(f, " keys")
            }
        }
        
        fn print_metal(f: &mut fmt::Formatter, metal: f32) -> fmt::Result {
            // Round to hundredths first, so that 1.999 carries into the whole part and gives 2.
            // An `f64` holds every `f32` exactly, so nothing else is lost.
            let hundredths = (metal as f64 * 100.0).round();
            // The sign is written on its own, since the whole part of -0.33 is 0, which has none.
            let sign = if hundredths < 0.0 { "-" } else { "" };
            let int = (hundredths / 100.0).trunc().abs() as Currency;
            let frac = (hundredths % 100.0).abs() as u8;
            
            if frac == 0 {
                write!(f, "{sign}{int} ref")
            } else {
                write!(f, "{sign}{int}.{frac:02} ref")
            }
        }
        
        if self.is_empty() {
            write!(f, "0 keys, 0 ref")
        } else if self.keys != 0.0 && self.metal != 0.0  {
            print_keys(f, self.keys)?;
            write!(f, ", ")?;
            print_metal(f, self.metal)
        } else if self.keys != 0.0 {
            print_keys(f, self.keys)
        } else {
            // It can be assumed that metal is not zero.
            print_metal(f, self.metal)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ref_to_weps;
    
    #[test]
    fn to_weapons_correct() {
        let key_price = 10;
        
        assert_eq!(
            FloatCurrencies {
                keys: 0.19,
                metal: 0.0,
            }.to_weapons(key_price),
            2,
        );
    }

    #[test]
    fn currencies_equal() {
        assert_eq!(
            FloatCurrencies {
                keys: 2.0,
                metal: 23.44,
            },
            FloatCurrencies {
                keys: 2.0,
                metal: 23.44,
            },
        );
    }
    
    #[test]
    fn currencies_not_equal() {
        assert_ne!(
            FloatCurrencies {
                keys: 2.0,
                metal: 23.44,
            },
            FloatCurrencies {
                keys: 2.0,
                metal: 23.0,
            },
        );
    }
    
    #[test]
    fn currencies_added() {
        assert_eq!(
            FloatCurrencies {
                keys: 10.0,
                metal: 10.0,
            } + FloatCurrencies {
                keys: 5.0,
                metal: 5.0,
            },
            FloatCurrencies {
                keys: 15.0,
                metal: 15.0,
            },
        );
    }
    
    #[test]
    fn currencies_subtracted() {
        assert_eq!(
            FloatCurrencies {
                keys: 10.0,
                metal: 10.0,
            } - FloatCurrencies {
                keys: 5.0,
                metal: 5.0,
            },
            FloatCurrencies {
                keys: 5.0,
                metal: 5.0,
            },
        );
    }
    
    #[test]
    fn currencies_multiplied_by_currency() {
        assert_eq!(
            FloatCurrencies {
                keys: 10.0,
                metal: 10.0,
            } * 5,
            FloatCurrencies {
                keys: 50.0,
                metal: 50.0,
            },
        );
    }
    
    #[test]
    fn currencies_divided_by_currency() {
        assert_eq!(
            FloatCurrencies {
                keys: 10.0,
                metal: 10.0,
            } / 5,
            FloatCurrencies {
                keys: 2.0,
                metal: 2.0,
            },
        );
    }
    
    #[test]
    fn currencies_multiplied_by_f32() {
        assert_eq!(
            FloatCurrencies {
                keys: 10.0,
                metal: 10.0,
            } * 2.5,
            FloatCurrencies {
                keys: 25.0,
                metal: 25.0,
            },
        );
    }
    
    #[test]
    fn currencies_divided_by_f32() {
        assert_eq!(
            FloatCurrencies {
                keys: 10.0,
                metal: 10.0,
            } / 2.5,
            FloatCurrencies {
                keys: 4.0,
                metal: 4.0,
            },
        );
    }
    
    #[test]
    fn currencies_partial_eq() {
        assert_eq!(
            FloatCurrencies {
                keys: 1.0,
                metal: 1.33,
            },
            Currencies {
                keys: 1,
                weapons: ref_to_weps!(1.33),
            },
        );
    }
    
    #[test]
    fn converts_into_currencies() {
        let currencies: Currencies = FloatCurrencies {
            keys: 10.0,
            metal: 10.0,
        }.try_into().unwrap();
        
        assert_eq!(
            currencies,
            Currencies {
                keys: 10,
                weapons: ref_to_weps!(10),
            },
        );
    }
    
    #[test]
    fn subtracts_non_float_currencies() {
        assert_eq!(
            FloatCurrencies {
                keys: 1.5,
                metal: 0.0,
            } - Currencies {
                keys: 1,
                weapons: 0,
            },
            FloatCurrencies {
                keys: 0.5,
                metal: 0.0,
            },
        );
    }
    
    #[test]
    fn adds_non_float_currencies() {
        assert_eq!(
            FloatCurrencies {
                keys: 1.5,
                metal: 0.0,
            } + Currencies {
                keys: 1,
                weapons: 0,
            },
            FloatCurrencies {
                keys: 2.5,
                metal: 0.0,
            },
        );
    }
    
    #[test]
    fn converts_into_currencies_with_key_price() {
        let currencies = Currencies::from_float_currencies_with(FloatCurrencies {
            keys: 2.5,
            metal: 10.0,
        }, ref_to_weps!(10));
        
        assert_eq!(
            currencies,
            Currencies {
                keys: 2,
                weapons: ref_to_weps!(15),
            },
        );
    }
    
    #[test]
    fn converts_into_currencies_with_key_price_negative_values() {
        let currencies = Currencies::from_float_currencies_with(FloatCurrencies {
            keys: 2.5,
            metal: -10.0,
        }, ref_to_weps!(10));
        
        assert_eq!(
            currencies,
            Currencies {
                keys: 2,
                weapons: ref_to_weps!(-5),
            },
        );
    }
    
    #[test]
    fn fails_to_convert_into_currencies_when_fractional() {
        assert!(Currencies::try_from(FloatCurrencies {
            keys: 10.5,
            metal: 10.0,
        }).is_err());
    }
    
    #[test]
    fn formats_currencies() {
        let currencies = FloatCurrencies {
            keys: 2.0,
            metal: 23.0,
        };
        
        assert_eq!(format!("{currencies}"), "2 keys, 23 ref");
    }
    
    #[test]
    fn formats_currencies_with_decimal_places() {
        let currencies = FloatCurrencies {
            keys: 2.2555,
            metal: 23.0,
        };
        
        assert_eq!(format!("{currencies}"), "2.26 keys, 23 ref");
    }
    
    #[test]
    fn prints_empty_currencies() {
        assert_eq!(FloatCurrencies::default().to_string(), "0 keys, 0 ref");
    }
    
    #[test]
    fn greater_than() {
        let a = FloatCurrencies { keys: 1.0, metal: 5.0 };
        let b = FloatCurrencies { keys: 0.0, metal: 10.0 };
        
        assert!(a > b);
    }
    
    #[test]
    fn less_than() {
        let a = FloatCurrencies { keys: 0.0, metal: 1.0 };
        let b = FloatCurrencies { keys: 0.0, metal: 4.0 };
        
        assert!(a < b);
    }
    
    #[test]
    fn sorts() {
        let mut currencies = [
            FloatCurrencies { keys: 2.0, metal: 4.0 },
            FloatCurrencies { keys: 0.0, metal: 2.0 },
            FloatCurrencies { keys: 10.0, metal: 4.0 },
        ];
        
        // lowest to highest
        currencies.sort();
        
        assert_eq!(
            *currencies.iter().next_back().unwrap(),
            FloatCurrencies {
                keys: 10.0,
                metal: 4.0,
            },
        );
    }
    
    #[test]
    fn checked_to_weapons() {
        assert_eq!(
            FloatCurrencies {
                keys: Currency::MAX as f32,
                metal: 4.0,
            }.checked_to_weapons(Currency::MAX),
            None,
        );
    }
    
    #[test]
    fn checked_to_weapons_correct_value() {
        assert_eq!(
            FloatCurrencies {
                keys: 10.0,
                metal: 5.0,
            }.checked_to_weapons(10),
            Some(100 + ref_to_weps!(5)),
        );
    }
    
    // The tests below are new in the port. Each fails on tf2-price 0.14.0.
    
    #[test]
    fn regression_formats_negative_and_carried_metal() {
        let metal = |metal| FloatCurrencies { keys: 0.0, metal }.to_string();
        
        assert_eq!(metal(-1.33), "-1.33 ref");
        assert_eq!(metal(-0.33), "-0.33 ref");
        assert_eq!(metal(1.999), "2 ref");
    }
    
    #[test]
    fn regression_nan_is_ordered() {
        let nan = FloatCurrencies { keys: f32::NAN, metal: 0.0 };
        let one = FloatCurrencies { keys: 1.0, metal: 0.0 };
        
        assert_eq!(nan, nan);
        assert!(nan > one && one < nan && nan != one);
    }
}
