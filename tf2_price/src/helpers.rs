use crate::error::ParseError;
use crate::types::Currency;
use std::cmp::Ordering;
use crate::constants::{KEYS_SYMBOL, KEY_SYMBOL, METAL_SYMBOL, ONE_REF_FLOAT, ONE_REF_FLOAT_64};

/// Converts currencies to a metal value using the given key price (represented as weapons). This
/// method is saturating.
#[inline]
pub fn to_metal(
    metal: Currency,
    keys: Currency,
    key_price_weapons: Currency,
) -> Currency {
    keys.saturating_mul(key_price_weapons).saturating_add(metal)
}

/// Converts currencies to a metal value using the given key price (represented as weapons).
/// In cases where the result overflows or underflows beyond the limit for [`Currency`], `None`
/// is returned.
#[inline]
pub fn checked_to_metal(
    metal: Currency,
    keys: Currency,
    key_price_weapons: Currency,
) -> Option<Currency> {
    metal.checked_add(keys.checked_mul(key_price_weapons)?)
}

/// Converts a value in weapons into its float value.
///
/// # Examples
/// ```
/// assert_eq!(tf2_price::get_metal_float_from_weapons(6), 0.33);
/// ```
#[inline]
pub fn get_metal_float_from_weapons(weapons: Currency) -> f32 {
    f32::trunc((weapons as f32 / ONE_REF_FLOAT) * 100.0) / 100.0
}

/// Converts a float value into a metal value (represented as weapons).
///
/// # Examples
/// ```
/// assert_eq!(tf2_price::get_weapons_from_metal_float(0.33), 6);
/// ```
#[inline]
pub fn get_weapons_from_metal_float(value: f32) -> Currency {
    (value * ONE_REF_FLOAT).round() as Currency
}

/// Converts a float value into a metal value.
/// 
/// Checks for safe conversion.
///
/// # Examples
/// ```
/// assert_eq!(tf2_price::checked_get_weapons_from_metal_float(0.33), Some(6));
/// ```
#[inline]
pub fn checked_get_weapons_from_metal_float(value: f32) -> Option<Currency> {
    strict_f32_to_currency((value * ONE_REF_FLOAT).round())
}

/// Converts an `f32` into a `Currency` safely.
#[inline]
pub fn strict_f32_to_currency(value: f32) -> Option<Currency> {
    let as_currency = value as Currency;
    
    if 
        // We don't want to allow NaN or infinite values.
        value.is_finite() &&
        value == as_currency as f32 &&
        // Check if the value is out of bounds of a Currency.
        value >= Currency::MIN as f32 &&
        value <= Currency::MAX as f32
    {
        return Some(as_currency);
    }
    
    None
}

/// Splits off the next word of `string` at or after byte `from`.
/// 
/// Returns the word and the byte that it starts at, so an error can point at this very word. A
/// search for the word's text would find its first occurrence, which may be an earlier one.
fn next_word(string: &str, from: usize) -> Option<(usize, &str)> {
    let rest = &string[from..];
    // Skip the whitespace in front. What is left starts with the word, or is empty.
    let word = rest.trim_start();
    let start = from + (rest.len() - word.len());
    // The word ends at the next whitespace, or with the string.
    let word = word.split_whitespace().next()?;
    
    Some((start, word))
}

/// Finds the count of each currency in a string such as "2 keys, 23.44 ref".
/// 
/// Flow: each part between commas has to be a count and then a name, and nothing else. The name
/// decides which count it is. The counts are returned as text, since keys are whole numbers for
/// one caller and floats for the other.
fn parse_currencies(
    string: &str,
) -> Result<(Option<&str>, Option<&str>), ParseError> {
    let mut keys = None;
    let mut metal = None;
    // The byte that the current part starts at.
    let mut part_start = 0;
    
    for part in string.split(',') {
        // Words are looked for in the string up to the part's end, so their positions are the
        // string's own.
        let part_end = part_start + part.len();
        let until_end = &string[..part_end];
        let (count_start, count_str) = next_word(until_end, part_start)
            .ok_or(ParseError::MissingCount)?;
        let (name_start, currency_name) = next_word(until_end, count_start + count_str.len())
            .ok_or(ParseError::MissingCurrencyName)?;
        let name_end = name_start + currency_name.len();
        
        // We don't expect another element after the currency name.
        if let Some((start, token)) = next_word(until_end, name_end) {
            return Err(ParseError::UnexpectedToken {
                span: start..(start + token.len()),
            });
        }
        
        if currency_name.eq_ignore_ascii_case(METAL_SYMBOL) {
            metal = Some(count_str);
        } else if currency_name.eq_ignore_ascii_case(KEYS_SYMBOL) || currency_name.eq_ignore_ascii_case(KEY_SYMBOL) {
            keys = Some(count_str);
        } else {
            return Err(ParseError::InvalidCurrencyName {
                span: name_start..name_end,
            });
        }
        
        // Step over the comma.
        part_start = part_end + 1;
    }
    
    if keys.is_none() && metal.is_none() {
        return Err(ParseError::NoCurrenciesDetected);
    }
    
    Ok((keys, metal))
}

/// Converts refined metal to weapons, or `None` if it is NaN, infinite or out of bounds.
fn weapons_from_metal_f64(value: f64) -> Option<Currency> {
    let weapons = (value * ONE_REF_FLOAT_64).round();
    
    // As a float, `Currency::MAX` rounds up to the first value that doesn't fit, hence the `<`.
    // `MIN` is a power of two, so it is exact. A NaN fails both comparisons.
    if weapons >= Currency::MIN as f64 && weapons < -(Currency::MIN as f64) {
        Some(weapons as Currency)
    } else {
        None
    }
}

/// Parses currencies from a string.
pub fn parse_currency_from_string(
    string: &str,
) -> Result<(Currency, Currency), ParseError> {
    let (keys, metal) = parse_currencies(string)?;
    let keys = keys
        .map(|text| text.parse::<Currency>())
        .transpose()?
        .unwrap_or_default();
    let metal = match metal {
        // Convert the metal value to a weapon value.
        Some(metal) => weapons_from_metal_f64(metal.parse::<f64>()?)
            .ok_or(ParseError::MetalOutOfBounds)?,
        None => 0,
    };
    
    Ok((keys, metal))
}

/// Parses currencies from a string.
pub fn parse_float_from_string(
    string: &str,
) -> Result<(f32, f32), ParseError> {
    let (keys, metal) = parse_currencies(string)?;
    let keys = keys
        .map(|s| s.parse::<f32>())
        .transpose()?
        .unwrap_or_default();
    let metal = metal
        .map(|s| s.parse::<f32>())
        .transpose()?
        .unwrap_or_default();
    
    Ok((keys, metal))
}

/// Orders two floats, with NaN above every number and equal to itself.
/// 
/// `<` and `>` are both false for a NaN, so an order that is built on them alone calls it equal to
/// everything. That isn't transitive, and sorting relies on an order that is.
#[inline]
pub fn order_floats(a: f32, b: f32) -> Ordering {
    if a < b {
        Ordering::Less
    } else if a > b {
        Ordering::Greater
    } else {
        // Two equal numbers, or at least one NaN. `false` is less than `true`.
        a.is_nan().cmp(&b.is_nan())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ref_to_weps;
    
    #[test]
    fn converts_strict_f32_to_currency() {
        assert!(strict_f32_to_currency(Currency::MAX as f32).is_some());
    }
    
    #[test]
    fn converts_from_metal_float() {
        assert_eq!(ref_to_weps!(0.33), get_weapons_from_metal_float(0.33));
    }
    
    #[test]
    fn converts_to_metal_float() {
        assert_eq!(0.33, get_metal_float_from_weapons(6));
    }
}
