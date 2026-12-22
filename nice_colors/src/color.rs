use crate::{parse, html};
use crate::helpers::{self, conversions};
use crate::HSLColor;
use std::fmt;
use std::hash::Hash;
use std::fmt::Write;

pub type Value = u8;
pub type Alpha = f32;
pub type DecimalValue = u32;
pub const SLICE_LENGTH: usize = 3;

/// A color containing values for red, green, blue, and alpha.
pub type ColorWithAlpha = (Color, Alpha);

/// A color containing values for red, green, and blue.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Default, Ord, PartialOrd, Hash)]
pub struct Color {
    /// The red value.
    pub red: Value,
    /// The green value.
    pub green: Value,
    /// The blue value.
    pub blue: Value,
}

impl Color {
    /// Creates a new [`Color`]. This defaults to black and is equivalent to [`Color::default()`].
    /// 
    /// # Examples
    /// ```
    /// use nice_colors::Color;
    /// 
    /// let color = Color::new();
    /// 
    /// assert_eq!(color, Color { red: 0, green: 0, blue: 0 });
    /// ```
    pub fn new() -> Self {
        Self {
            red: 0,
            green: 0,
            blue: 0,
        }
    }
    
    /// Sets the red value of this color.
    /// 
    /// # Examples
    /// ```
    /// use nice_colors::Color;
    /// 
    /// let color = Color::new().red(100);
    /// 
    /// assert_eq!(color, Color { red: 100, green: 0, blue: 0 });
    /// ```
    pub fn red(self, red: Value) -> Self {
        Self { red, ..self }
    }
    
    /// Sets the green value of this color.
    pub fn green(self, green: Value) -> Self {
        Self { green, ..self }
    }
    
    /// Sets the blue value of this color.
    pub fn blue(self, blue: Value) -> Self {
        Self { blue, ..self }
    }
    
    /// Maps each value in this color.
    /// 
    /// # Examples
    /// ```
    /// use nice_colors::Color;
    /// 
    /// let red = Color { red: 255, green: 0, blue: 0 };
    /// let mapped = red.map_each(|c| c / 2);
    /// 
    /// assert_eq!(mapped, Color { red: 127, green: 0, blue: 0 });
    /// ```
    pub fn map_each<F>(&self, f: F) -> Self
    where
        F: Fn(Value) -> Value,
    {
        let mut mapped = Color::default();
        
        mapped.red = f(self.red);
        mapped.green = f(self.green);
        mapped.blue = f(self.blue);
        mapped
    }
    
    /// Maps each value in this color with another color.
    /// 
    /// # Examples
    /// ```
    /// use nice_colors::Color;
    /// 
    /// let red = Color { red: 255, green: 0, blue: 0 };
    /// let blue = Color { red: 0, green: 0, blue: 255 };
    /// let mapped = red.map_each_with(blue, |a, b| std::cmp::max(a, b));
    /// 
    /// assert_eq!(mapped, Color { red: 255, green: 0, blue: 255 });
    /// ```
    pub fn map_each_with<F>(&self, other: Self, f: F) -> Self
    where
        F: Fn(Value, Value) -> Value,
    {
        let mut mapped = Color::default();
        
        mapped.red = f(self.red, other.red);
        mapped.green = f(self.green, other.green);
        mapped.blue = f(self.blue, other.blue);
        mapped
    }
    
    /// Lightens this color by a given amount.
    /// 
    /// # Examples
    /// ```
    /// use nice_colors::Color;
    /// 
    /// let red = Color { red: 255, green: 0, blue: 0 };
    /// let lightened = red.lighten(0.5);
    /// 
    /// assert_eq!(lightened, Color { red: 255, green: 128, blue: 128 });
    /// ```
    pub fn lighten(&self, amount: f32) -> Self {
        let hsl: HSLColor = self.into();
        
        hsl.lightness(hsl.lightness + (amount * hsl.lightness)).into()
    }
    
    /// Saturates this color by a given amount.
    pub fn saturate(&self, amount: f32) -> Self {
        let hsl: HSLColor = self.into();
        
        hsl.saturation(hsl.saturation + (amount * hsl.saturation)).into()
    }
    
    /// Desaturates this color by a given amount.
    pub fn desaturate(&self, amount: f32) -> Self {
        let hsl: HSLColor = self.into();
        
        hsl.saturation(hsl.saturation - (amount * hsl.saturation)).into()
    }
    
    /// Rotates the hue of this color by a given amount.
    pub fn rotate_hue(&self, amount: f32) -> Self {
        HSLColor::from(self).rotate_hue(amount).into()
    }
    
    /// Darkens this color by a given amount.
    /// 
    /// # Examples
    /// ```
    /// use nice_colors::Color;
    /// 
    /// let red = Color { red: 255, green: 0, blue: 0 };
    /// let darkened = red.darken(0.5);
    /// 
    /// assert_eq!(darkened, Color { red: 128, green: 0, blue: 0 });
    /// ```
    pub fn darken(&self, mut amount: f32) -> Self {
        amount = amount.max(0.0).min(1.0);
        
        self.map_each(|c| (c as f32 * (1.0 - amount)).round() as Value)
    }
    
    /// Blends two colors.
    /// 
    /// # Examples
    /// ```
    /// use nice_colors::Color;
    /// 
    /// let red = Color { red: 255, green: 0, blue: 0 };
    /// let blue = Color { red: 0, green: 0, blue: 255 };
    /// let amount = 0.5;
    /// let blended = red.blend(blue, amount);
    /// 
    /// assert_eq!(blended, Color { red: 128, green: 0, blue: 128 });
    /// ```
    pub fn blend(&self, other: Color, amount: f32) -> Self {
        if amount >= 1.0 {
            return other;
        }
        
        if amount <= 0.0 {
            return *self;
        }
        
        self.map_each_with(other, |a, b| {
            let a = a as f32 * (1.0 - amount);
            let b = b as f32 * amount;
            
            (a + b).round() as Value
        })
    }
    
    /// Converts this color into a decimal color value.
    /// 
    /// # Examples
    /// ```
    /// use nice_colors::Color;
    /// 
    /// let color = Color { red: 100, green: 100, blue: 100 };
    ///     
    /// assert_eq!(color.to_decimal(), 6579300);
    /// ```
    pub fn to_decimal(&self) -> DecimalValue {
        // Red is the high byte, as in 0xRRGGBB and as `from_decimal` reads it.
        DecimalValue::from_be_bytes([0, self.red, self.green, self.blue])
    }
    
    /// Converts this color into a hexadecimal color string.
    /// 
    /// # Examples
    /// ```
    /// use nice_colors::Color;
    /// 
    /// assert_eq!(Color { red: 255, green: 0, blue: 0 }.to_hex_string(), "#FF0000");
    /// ```
    pub fn to_hex_string(&self) -> String {
        self
            .into_iter()
            .fold(String::from('#'),|mut output, b| {
                let _ = write!(output, "{b:02X}");
                output
            })
    }
    
    /// Converts this color into an rgb color string.
    /// 
    /// # Examples
    /// ```
    /// use nice_colors::Color;
    /// 
    /// assert_eq!(Color { red: 255, green: 0, blue: 0 }.to_rgb_string(), "rgb(255 0 0)");
    /// ```
    pub fn to_rgb_string(&self) -> String {
        format!("rgb({} {} {})", self.red, self.green, self.blue)
    }
    
    /// Converts this color into an rgba color string.
    /// 
    /// # Examples
    /// ```
    /// use nice_colors::Color;
    /// 
    /// assert_eq!(Color { red: 255, green: 0, blue: 0 }.to_rgba_string(0.5), "rgba(255 0 0 0.5)");
    /// ```
    pub fn to_rgba_string(&self, mut alpha: Alpha) -> String {
        alpha = alpha.max(0.0).min(1.0);
        
        format!("rgba({} {} {} {})", self.red, self.green, self.blue, alpha)
    }
    
    /// Converts this color into an hsl color string.
    /// 
    /// # Examples
    /// ```
    /// use nice_colors::Color;
    /// 
    /// assert_eq!(Color { red: 255, green: 0, blue: 0 }.to_hsl_string(), "hsl(0 100% 50%)");
    /// ```
    pub fn to_hsl_string(&self) -> String {
        let hsl: HSLColor = self.into();
        let hue = hsl.hue.round() as i32;
        let saturation = helpers::float_to_percent(hsl.saturation);
        let lightness = helpers::float_to_percent(hsl.lightness);
        
        format!("hsl({hue} {saturation}% {lightness}%)")
    }
    
    /// Converts this color into an hsla color string.
    /// 
    /// # Examples
    /// ```
    /// use nice_colors::Color;
    /// 
    /// assert_eq!(
    ///     Color { red: 255, green: 0, blue: 0 }.to_hsla_string(0.5),
    ///     "hsla(0 100% 50% 0.5)",
    /// );
    /// ```
    pub fn to_hsla_string(&self, mut alpha: Alpha) -> String {
        alpha = alpha.max(0.0).min(1.0);
        
        let hsl: HSLColor = self.into();
        let hue = hsl.hue.round() as i32;
        let saturation = helpers::float_to_percent(hsl.saturation);
        let lightness = helpers::float_to_percent(hsl.lightness);
        
        format!("hsla({hue} {saturation}% {lightness}% {alpha})")
    }
    
    /// Converts a decimal color value into a color.
    /// 
    /// # Examples
    /// ```
    /// use nice_colors::Color;
    /// 
    /// let color = Color::from_decimal(6579300);
    /// 
    /// assert_eq!(color, Color { red: 100, green: 100, blue: 100 });
    /// ```
    pub fn from_decimal(decimal: DecimalValue) -> Self {
        let bytes = decimal.to_be_bytes();
        
        Self {
            red: bytes[1],
            green: bytes[2],
            blue: bytes[3],
        }
    }
    
    /// Attempts to parse a hexadecimal color string into a color. Since this is explicitly 
    /// converting from a hexadecimal string, the hash symbol is optional.
    /// 
    /// However if you try converting a string using [`std::str::FromStr`], the hash symbol is 
    /// required.
    /// 
    /// # Examples
    /// ```
    /// use nice_colors::Color;
    /// 
    /// assert_eq!(Color::from_hex_str("FF0000").unwrap(), Color { red: 255, green: 0, blue: 0 });
    /// assert_eq!(Color::from_hex_str("#FF0000").unwrap(), Color { red: 255, green: 0, blue: 0 });
    /// assert_eq!(Color::from_hex_str("F00").unwrap(), Color { red: 255, green: 0, blue: 0 });
    /// ```
    pub fn from_hex_str(hex: &str) -> Option<Self> {
        parse::hex(hex, false).map(|colors| colors.into())
    }
    
    /// Attempts to parse an rgb or rgba color string into a color. Ignores the alpha value if 
    /// present.
    /// 
    /// # Examples
    /// ```
    /// use nice_colors::Color;
    /// 
    /// let color = Color::from_rgb_str("rgb(100 100 100)").unwrap();
    /// 
    /// assert_eq!(color, Color { red: 100, green: 100, blue: 100 });
    /// ````
    pub fn from_rgb_str(rgb: &str) -> Option<Self> {
        parse::rgba(rgb).map(|(colors, _alpha)| colors.into())
    }
    
    /// Attempts to parse an rgb or rgba color string into a color. Alpha defaults to `1.0` if not 
    /// present.
    pub fn from_rgba_str(rgb: &str) -> Option<ColorWithAlpha> {
        parse::rgba(rgb).map(|(colors, alpha)| (colors.into(), alpha))
    }
    
    /// Attempts to parse an hsl color string into a color.
    pub fn from_hsl_str(hsl: &str) -> Option<Self> {
        parse::hsl(hsl).map(|(colors, _alpha)| colors.into())
    }
    
    /// Attempts to parse an hsl color string into a color with alpha.
    pub fn from_hsla_str(hsl: &str) -> Option<ColorWithAlpha> {
        parse::hsl(hsl).map(|(colors, alpha)| (colors.into(), alpha))
    }
    
    /// Converts this color into an array.
    pub fn to_array(&self) -> [Value; SLICE_LENGTH] {
        [
            self.red,
            self.green,
            self.blue,
        ]
    }
    
    /// Converts a slice into a color.
    fn from_slice(slice: [Value; SLICE_LENGTH]) -> Self {
        Self {
            red: slice[0],
            green: slice[1],
            blue: slice[2],
        }
    }
}

impl IntoIterator for Color {
    type Item = Value;
    type IntoIter = std::array::IntoIter<Value, SLICE_LENGTH>;
    
    fn into_iter(self) -> Self::IntoIter {
        IntoIterator::into_iter(self.to_array())
    }
}

impl From<[Value; SLICE_LENGTH]> for Color {
    fn from(value: [Value; SLICE_LENGTH]) -> Self {
        Self::from_slice(value)
    }
}

impl From<&[Value; SLICE_LENGTH]> for Color {
    fn from(value: &[Value; SLICE_LENGTH]) -> Self {
        Self::from(*value)
    }
}

impl Into<[Value; SLICE_LENGTH]> for Color {
    fn into(self) -> [Value; SLICE_LENGTH] {
        self.to_array()
    }
}

impl Into<[Value; SLICE_LENGTH]> for &Color {
    fn into(self) -> [Value; SLICE_LENGTH] {
        self.to_array()
    }
}

impl From<(Value, Value, Value)> for Color {
    fn from(value: (Value, Value, Value)) -> Self {
        Self {
            red: value.0,
            green: value.1,
            blue: value.2,
        }
    }
}

impl From<&(Value, Value, Value)> for Color {
    fn from(value: &(Value, Value, Value)) -> Self {
        Self {
            red: value.0,
            green: value.1,
            blue: value.2,
        }
    }
}

impl From<HSLColor> for Color {
    fn from(value: HSLColor) -> Self {
        let (
            red,
            green,
            blue,
        ) = conversions::hsl_to_rgb(
            value.hue,
            value.saturation,
            value.lightness,
        );
        
        Self {
            red,
            green,
            blue,
        }
    }
}

impl From<Color> for (Value, Value, Value) {
    fn from(value: Color) -> Self {
        (value.red, value.green, value.blue)
    }
}

impl From<&Color> for (Value, Value, Value) {
    fn from(value: &Color) -> Self {
        (value.red, value.green, value.blue)
    }
}

impl From<DecimalValue> for Color {
    fn from(value: DecimalValue) -> Self {
        Self::from_decimal(value)
    }
}

impl From<&DecimalValue> for Color {
    fn from(value: &DecimalValue) -> Self {
        Self::from_decimal(*value)
    }
}

impl From<i32> for Color {
    fn from(value: i32) -> Self {
        Self::from_decimal(value as DecimalValue)
    }
}

impl From<&i32> for Color {
    fn from(value: &i32) -> Self {
        Self::from(*value)
    }
}

impl From<Color> for DecimalValue {
    fn from(value: Color) -> Self {
        value.to_decimal()
    }
}

impl From<Color> for i32 {
    fn from(value: Color) -> Self {
        value.to_decimal() as i32
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_hex_string())
    }
}

impl std::str::FromStr for Color {
    type Err = &'static str;
    
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Some(color) = parse::hex(s, true).map(|colors| colors.into()) {
            return Ok(color);
        }
        
        if let Some(color) = Self::from_rgb_str(s) {
            return Ok(color);
        }
        
        if let Some(color) = Self::from_hsl_str(s) {
            return Ok(color);
        }
        
        if let Some(color) = html::from_html_color_name(s) {
            return Ok(color);
        }
        
        return Err("Not a valid color string.");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn blends() {
        let a = Color { red: 0, green: 0, blue: 0 };
        let b = Color { red: 100, green: 100, blue: 100 };
        
        assert_eq!(a.blend(b, 0.5), Color { red: 50, green: 50, blue: 50 });
        assert_eq!(a.blend(b, 1.0), Color { red: 100, green: 100, blue: 100 });
        assert_eq!(a.blend(b, -100.0), Color { red: 0, green: 0, blue: 0 });
        assert_eq!(a.blend(b, 100.0), Color { red: 100, green: 100, blue: 100 });
    }
    
    #[test]
    fn converts_to_string() {
        let red = Color { red: 255, green: 0, blue: 0 };
        
        assert_eq!(red.to_string(), "#FF0000");
    }
    
    #[test]
    fn converts_to_hex() {
        let red = Color { red: 255, green: 0, blue: 0 };
        
        assert_eq!(red.to_hex_string(), "#FF0000");
    }
    
    #[test]
    fn converts_to_rgb() {
        let red = Color { red: 255, green: 0, blue: 0 };
        
        assert_eq!(red.to_rgb_string(), "rgb(255 0 0)");
    }
    
    #[test]
    fn converts_from_hex() {
        let red = Color { red: 255, green: 0, blue: 0 };
            
        assert_eq!(Color::from_hex_str("FF0000").unwrap(), red);
        assert_eq!(Color::from_hex_str("F00").unwrap(), red);
    }
    
    #[test]
    fn converts_from_slice() {
        let color = Color::from([255, 0, 0]);
        
        assert_eq!(color, Color { red: 255, green: 0, blue: 0 });
    }
    
    #[test]
    fn converts_from_str_errors_when_hash_symbol_is_not_present() {
        assert!("FF0000".parse::<Color>().is_err());
    }
    
    #[test]
    fn converts_from_str() {
        let color = "#FF0000".parse::<Color>().unwrap();
        
        assert_eq!(color, Color { red: 255, green: 0, blue: 0 });
    }
    
    #[test]
    fn converts_from_str_800080() {
        let color = "#800080".parse::<Color>().unwrap();
        
        assert_eq!(color, Color { red: 128, green: 0, blue: 128 });
    }
    
    #[test]
    fn converts_to_decimal() {
        let color = Color { red: 100, green: 100, blue: 100 };
        
        assert_eq!(color.to_decimal(), 6579300);
    }
    
    #[test]
    fn converts_from_decimal() {
        let color = Color::from_decimal(6579300);
        
        assert_eq!(color, Color { red: 100, green: 100, blue: 100 });
    }
    
    #[test]
    fn converts_from_hex_color() {
        let color = Color::from(0xFF0000);
        
        assert_eq!(color, Color { red: 255, green: 0, blue: 0 });
        
        let color = Color::from_decimal(0xFF0000);
        
        assert_eq!(color, Color { red: 255, green: 0, blue: 0 });
    }
    
    #[test]
    fn converts_from_hex_color_0x112233() {
        let color = Color::from(0x112233);
        
        assert_eq!(color, Color { red: 17, green: 34, blue: 51 });
    }
    
    #[test]
    fn converts_to_from_decimal() {
        let color = Color { red: 100, green: 100, blue: 100 };
        let decimal = color.to_decimal();
        let color = Color::from_decimal(decimal);
        
        assert_eq!(color, Color { red: 100, green: 100, blue: 100 });
    }
    
    #[test]
    fn converts_to_decimal_into() {
        let color = Color { red: 100, green: 100, blue: 100 };
        let decimal: DecimalValue = color.into();
        
        assert_eq!(decimal, 6579300);
    }
    
    #[test]
    fn converts_from_rgb() {
        let color = Color::from_rgb_str("rgb(100 100 100)").unwrap();
        
        assert_eq!(color, Color { red: 100, green: 100, blue: 100 });
        
        let color = Color::from_rgb_str("rgb( 100 100 100 )").unwrap();
        
        assert_eq!(color, Color { red: 100, green: 100, blue: 100 });
        
        let color = Color::from_rgb_str("rgba( 100 100 100 1.0 )").unwrap();
        
        assert_eq!(color, Color { red: 100, green: 100, blue: 100 });
    }
    
    #[test]
    fn converts_from_rgba() {
        let (color, alpha) = Color::from_rgba_str("rgba(100 100 100 0.5)").unwrap();
        
        assert_eq!(color, Color { red: 100, green: 100, blue: 100 });
        assert_eq!(alpha, 0.5);
        
        let (color, alpha) = Color::from_rgba_str("rgba(255 0 0 0.2)").unwrap();
        
        assert_eq!(color, Color { red: 255, green: 0, blue: 0 });
        assert_eq!(alpha, 0.2);
    }
    
    // The tests below are new in the port. Each fails on nice-colors 0.1.0.
    
    // The original's tests use only greys, which read the same in either order.
    #[test]
    fn regression_decimal_keeps_red_and_blue_apart() {
        let color = Color { red: 0x11, green: 0x22, blue: 0x33 };
        
        assert_eq!(color.to_decimal(), 0x112233);
        assert_eq!(Color::from_decimal(color.to_decimal()), color);
        assert_eq!(i32::from(color), 0x112233);
    }
    
    #[test]
    fn regression_alpha_goes_both_ways() {
        let red = Color { red: 255, green: 0, blue: 0 };
        
        for alpha in [0.0, 0.25, 0.5, 1.0] {
            assert_eq!(Color::from_rgba_str(&red.to_rgba_string(alpha)), Some((red, alpha)));
            assert_eq!(Color::from_hsla_str(&red.to_hsla_string(alpha)), Some((red, alpha)));
        }
        
        assert_eq!(Color::from_rgba_str("rgba(255 0 0 50%)"), Some((red, 0.5)));
        // The original reads whole numbers as 0 to 255. That is kept for those above 1.
        assert_eq!(Color::from_rgba_str("rgba(255 0 0 255)"), Some((red, 1.0)));
        assert_eq!(Color::from_rgba_str("rgba(255 0 0 nan)"), None);
    }
    
    #[test]
    fn regression_large_values_are_clamped() {
        assert_eq!(Color::from_rgb_str("rgb(256 300 0)"), Some(Color { red: 255, green: 255, blue: 0 }));
    }
    
    #[test]
    fn regression_a_sign_is_not_a_hexadecimal_digit() {
        assert_eq!(Color::from_hex_str("+FFFFF"), None);
        assert_eq!(Color::from_hex_str("#+FF"), None);
    }
    
    #[test]
    fn regression_hue_may_be_negative_or_fractional() {
        let blue = Color { red: 0, green: 0, blue: 255 };
        
        assert_eq!(Color::from_hsl_str("hsl(-120 100% 50%)"), Some(blue));
        assert_eq!(Color::from_hsl_str("hsl(240.0 100% 50%)"), Some(blue));
        assert_eq!(Color::from_hsl_str("hsl(inf 100% 50%)"), None);
    }
}
