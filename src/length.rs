use std::fmt;

const METERS_PER_FOOT: f64 = 0.3048;

/// The unit of a [`Length`].
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum LengthUnit {
    /// Feet, the default for a [`Length`] without a unit.
    #[default]
    Feet,
    /// Meters.
    Meters,
}

impl LengthUnit {
    /// Returns the unit symbol that OpenAir files use, `ft` or `m`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Feet => "ft",
            Self::Meters => "m",
        }
    }
}

/// An altitude or height value with the unit from the source file.
///
/// Many OpenAir files leave out the unit, as in `AH 5000 MSL`. [`Length::unit`]
/// is `None` for these values. The conversion methods treat them as feet.
///
/// Two lengths are equal only if the value and the unit are both equal. Convert
/// them to the same unit to compare the physical lengths.
///
/// ```
/// use openair::Length;
///
/// assert_eq!(Length::meters(3048).as_feet(), 10_000.0);
/// assert_eq!(Length::unitless(5000).as_feet(), 5000.0);
/// assert_ne!(Length::unitless(5000), Length::feet(5000));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Length {
    /// The number from the source file, in [`Length::unit`].
    pub value: i32,
    /// The unit from the source file, or `None` if the file has no unit.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub unit: Option<LengthUnit>,
}

impl Length {
    /// Creates a length in feet.
    pub const fn feet(value: i32) -> Self {
        let unit = Some(LengthUnit::Feet);
        Self { value, unit }
    }

    /// Creates a length in meters.
    pub const fn meters(value: i32) -> Self {
        let unit = Some(LengthUnit::Meters);
        Self { value, unit }
    }

    /// Creates a length without a unit, which conversions treat as feet.
    pub const fn unitless(value: i32) -> Self {
        Self { value, unit: None }
    }

    /// Returns the length in feet, without rounding.
    ///
    /// A length without a unit counts as feet.
    pub fn as_feet(self) -> f64 {
        let value = f64::from(self.value);
        match self.unit.unwrap_or_default() {
            LengthUnit::Feet => value,
            LengthUnit::Meters => value / METERS_PER_FOOT,
        }
    }

    /// Returns the length in meters, without rounding.
    ///
    /// A length without a unit counts as feet.
    pub fn as_meters(self) -> f64 {
        let value = f64::from(self.value);
        match self.unit.unwrap_or_default() {
            LengthUnit::Feet => value * METERS_PER_FOOT,
            LengthUnit::Meters => value,
        }
    }

    /// Returns the unit symbol, or an empty string without a unit.
    pub(crate) fn unit_symbol(self) -> &'static str {
        self.unit.map_or("", LengthUnit::as_str)
    }
}

impl fmt::Display for Length {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self.unit {
            Some(unit) => write!(f, "{} {}", self.value, unit.as_str()),
            None => write!(f, "{}", self.value),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_to_feet() {
        assert_eq!(Length::feet(1000).as_feet(), 1000.);
        assert_eq!(Length::meters(100).as_feet(), 100. / 0.3048);
        assert_eq!(Length::meters(3048).as_feet(), 10_000.);
        assert_eq!(Length::unitless(1000).as_feet(), 1000.);
    }

    #[test]
    fn converts_to_meters() {
        assert_eq!(Length::feet(10_000).as_meters(), 3048.);
        assert_eq!(Length::feet(1).as_meters(), 0.3048);
        assert_eq!(Length::meters(1000).as_meters(), 1000.);
        assert_eq!(Length::unitless(10_000).as_meters(), 3048.);
    }

    #[test]
    fn compares_value_and_unit() {
        assert_ne!(Length::feet(1000), Length::unitless(1000));
        assert_ne!(Length::feet(1000), Length::meters(1000));
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serializes_unit_only_if_present() {
        use insta::assert_compact_json_snapshot;

        assert_compact_json_snapshot!(Length::feet(1000), @r#"{"value": 1000, "unit": "feet"}"#);
        assert_compact_json_snapshot!(Length::meters(300), @r#"{"value": 300, "unit": "meters"}"#);
        assert_compact_json_snapshot!(Length::unitless(1000), @r#"{"value": 1000}"#);
    }
}
