use std::{fmt, io::Write};

use crate::{Length, LengthUnit};

/// The lower or upper limit of an airspace.
///
/// Altitudes and heights keep the unit from the source file, see [`Length`].
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde", serde(tag = "type"))]
pub enum VerticalLimit {
    /// Ground/surface level
    Ground,
    /// Altitude above mean sea level
    Amsl(Length),
    /// Height above ground level
    Agl(Length),
    /// Altitude above the standard pressure level of 1013.25 hPa, the same
    /// reference as [`VerticalLimit::FlightLevel`]
    Standard(Length),
    /// Flight level
    #[cfg_attr(feature = "serde", serde(serialize_with = "serialize_value"))]
    FlightLevel(u16),
    /// Unlimited
    Unlimited,
    /// Other (could not be parsed)
    #[cfg_attr(feature = "serde", serde(serialize_with = "serialize_value"))]
    Other(String),
}

/// Serializes a number or string as an object with a `value` field.
///
/// Serde can only add the `type` tag of [`VerticalLimit`] to an object. For
/// other content, the serialization fails at runtime.
#[cfg(feature = "serde")]
fn serialize_value<S: serde::Serializer>(
    value: &impl serde::Serialize,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.collect_map([("value", value)])
}

impl fmt::Display for VerticalLimit {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Ground => write!(f, "GND"),
            Self::Amsl(length) => write!(f, "{length} AMSL"),
            Self::Agl(length) => write!(f, "{length} AGL"),
            Self::Standard(length) => write!(f, "{length} STD"),
            Self::FlightLevel(ft) => write!(f, "FL{ft}"),
            Self::Unlimited => write!(f, "Unlimited"),
            Self::Other(val) => write!(f, "?({val})"),
        }
    }
}

/// Strip a prefix from a string, case-insensitively
fn strip_prefix_ci<'a>(s: &'a str, prefix: &str) -> Option<&'a str> {
    let prefix_len = prefix.len();
    if s.is_char_boundary(prefix_len) && s[..prefix_len].eq_ignore_ascii_case(prefix) {
        return Some(&s[prefix_len..]);
    }

    None
}

/// Check if a suffix indicates AMSL (above mean sea level)
/// Empty string defaults to AMSL, because some files leave out the reference
fn is_amsl_suffix(s: &str) -> bool {
    s.is_empty() || s.eq_ignore_ascii_case("amsl") || s.eq_ignore_ascii_case("msl")
}

/// Check if a suffix indicates AGL (above ground level)
fn is_agl_suffix(s: &str) -> bool {
    s.eq_ignore_ascii_case("agl") || s.eq_ignore_ascii_case("gnd") || s.eq_ignore_ascii_case("sfc")
}

impl VerticalLimit {
    /// Writes the limit in OpenAir format.
    pub fn write<W: Write>(&self, mut writer: W) -> std::io::Result<()> {
        match self {
            Self::Ground => write!(writer, "GND"),
            Self::Amsl(l) => write!(writer, "{}{} AMSL", l.value, l.unit_symbol()),
            Self::Agl(l) => write!(writer, "{}{} AGL", l.value, l.unit_symbol()),
            Self::Standard(l) => write!(writer, "{}{} STD", l.value, l.unit_symbol()),
            Self::FlightLevel(n) => write!(writer, "FL{n}"),
            Self::Unlimited => write!(writer, "UNLIM"),
            Self::Other(s) => write!(writer, "{s}"),
        }
    }

    pub fn parse(data: &str) -> Result<Self, String> {
        // Helper to check case-insensitive equality
        let eq = |a: &str, b| a.eq_ignore_ascii_case(b);

        // Check for ground level
        // Note: SFC = Surface. Seems to be another abbreviation for GND.
        if eq(data, "gnd") || eq(data, "sfc") || data == "0" {
            return Ok(Self::Ground);
        }

        // Check for unlimited
        if eq(data, "unl") || eq(data, "unlim") || eq(data, "unltd") || eq(data, "unlimited") {
            return Ok(Self::Unlimited);
        }

        // Check for flight level
        if let Some(after_fl) = strip_prefix_ci(data, "fl") {
            return match after_fl.trim().parse::<u16>() {
                Ok(val) => Ok(Self::FlightLevel(val)),
                Err(_) => Ok(Self::Other(data.to_string())),
            };
        }

        // Try to parse numeric altitude
        // Find where digits end to split number from unit/reference suffix
        let pos = data
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(data.len());

        let (number, rest) = data.split_at(pos);

        let Ok(value) = number.parse() else {
            return Ok(Self::Other(data.to_string()));
        };

        // Split "unit [reference]" (e.g., "ft AMSL", "m AGL", "ft"). Without a
        // known unit, everything after the number is the reference (e.g., "MSL").
        let rest = rest.trim();
        let (first, remaining) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
        let (unit, reference) = if eq(first, "ft") {
            (Some(LengthUnit::Feet), remaining.trim())
        } else if eq(first, "m") {
            (Some(LengthUnit::Meters), remaining.trim())
        } else {
            (None, rest)
        };

        let length = Length { value, unit };
        if is_amsl_suffix(reference) {
            Ok(Self::Amsl(length))
        } else if is_agl_suffix(reference) {
            Ok(Self::Agl(length))
        } else if eq(reference, "std") {
            Ok(Self::Standard(length))
        } else {
            // Unknown unit or reference level
            Ok(Self::Other(data.to_string()))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{VerticalLimit::*, *};

    fn parse(data: &str) -> VerticalLimit {
        VerticalLimit::parse(data).unwrap()
    }

    #[test]
    fn parse_gnd() {
        assert_eq!(parse("gnd"), Ground);
        assert_eq!(parse("Gnd"), Ground);
        assert_eq!(parse("GND"), Ground);
        assert_eq!(parse("sfc"), Ground);
        assert_eq!(parse("Sfc"), Ground);
        assert_eq!(parse("SFC"), Ground);
    }

    #[test]
    fn parse_amsl() {
        assert_eq!(parse("42 ft"), Amsl(Length::feet(42)));
        assert_eq!(parse("42 FT"), Amsl(Length::feet(42)));
        assert_eq!(parse("42ft"), Amsl(Length::feet(42)));
        assert_eq!(parse("42  ft"), Amsl(Length::feet(42)));
        assert_eq!(parse("42 ft AMSL"), Amsl(Length::feet(42)));
    }

    #[test]
    fn parse_agl() {
        assert_eq!(parse("42 ft agl"), Agl(Length::feet(42)));
        assert_eq!(parse("42FT Agl"), Agl(Length::feet(42)));
        assert_eq!(parse("42 ft GND"), Agl(Length::feet(42)));
        assert_eq!(parse("42 GND"), Agl(Length::unitless(42)));
        assert_eq!(parse("42SFC"), Agl(Length::unitless(42)));
    }

    #[test]
    fn parse_std() {
        assert_eq!(parse("9500ft STD"), Standard(Length::feet(9500)));
        assert_eq!(parse("9500 FT std"), Standard(Length::feet(9500)));
        assert_eq!(parse("2900m STD"), Standard(Length::meters(2900)));
        assert_eq!(parse("9500 STD"), Standard(Length::unitless(9500)));
        assert_eq!(parse("STD"), Other("STD".to_string()));
    }

    #[test]
    fn parse_fl() {
        assert_eq!(parse("fl50"), FlightLevel(50));
        assert_eq!(parse("FL 180"), FlightLevel(180));
        assert_eq!(parse("FL130"), FlightLevel(130));
    }

    #[test]
    fn parse_msl_amsl_equivalence() {
        // MSL and AMSL should be treated identically
        assert_eq!(parse("1000 MSL"), Amsl(Length::unitless(1000)));
        assert_eq!(parse("1000 AMSL"), Amsl(Length::unitless(1000)));
        assert_eq!(parse("1000msl"), Amsl(Length::unitless(1000)));
        assert_eq!(parse("1000ft MSL"), Amsl(Length::feet(1000)));
        assert_eq!(parse("1000 ft AMSL"), Amsl(Length::feet(1000)));
    }

    #[test]
    fn parse_meters_amsl() {
        // Meters should be preserved
        assert_eq!(parse("100m"), Amsl(Length::meters(100)));
        assert_eq!(parse("100 m"), Amsl(Length::meters(100)));
        assert_eq!(parse("100m MSL"), Amsl(Length::meters(100)));
        assert_eq!(parse("100 m AMSL"), Amsl(Length::meters(100)));
    }

    #[test]
    fn parse_meters_agl() {
        // Meters AGL should be preserved
        assert_eq!(parse("100m agl"), Agl(Length::meters(100)));
        assert_eq!(parse("100 m AGL"), Agl(Length::meters(100)));
        assert_eq!(parse("100m gnd"), Agl(Length::meters(100)));
        assert_eq!(parse("100 m SFC"), Agl(Length::meters(100)));
    }

    #[test]
    fn parse_whitespace_variations() {
        // No space
        assert_eq!(parse("1000"), Amsl(Length::unitless(1000)));
        assert_eq!(parse("1000ft"), Amsl(Length::feet(1000)));
        assert_eq!(parse("100m"), Amsl(Length::meters(100)));

        // Single space
        assert_eq!(parse("1000 ft"), Amsl(Length::feet(1000)));
        assert_eq!(parse("100 m"), Amsl(Length::meters(100)));

        // Multiple spaces
        assert_eq!(parse("1000  ft"), Amsl(Length::feet(1000)));
        assert_eq!(parse("1000   ft   AMSL"), Amsl(Length::feet(1000)));

        // Trailing spaces (from German data)
        assert_eq!(parse("1000ft MSL "), Amsl(Length::feet(1000)));
    }

    #[test]
    fn parse_case_variations() {
        // Mixed case for all keywords
        assert_eq!(parse("1000FT"), Amsl(Length::feet(1000)));
        assert_eq!(parse("1000Ft"), Amsl(Length::feet(1000)));
        assert_eq!(parse("1000fT"), Amsl(Length::feet(1000)));
        assert_eq!(parse("100M"), Amsl(Length::meters(100)));
        assert_eq!(parse("1000 Msl"), Amsl(Length::unitless(1000)));
        assert_eq!(parse("1000 aMsL"), Amsl(Length::unitless(1000)));
        assert_eq!(parse("1000 AgL"), Agl(Length::unitless(1000)));
    }

    #[test]
    fn parse_unparseable() {
        // Truly unparseable inputs should become Other
        assert_eq!(
            parse("something random"),
            Other("something random".to_string())
        );
        assert_eq!(parse("1000xyz"), Other("1000xyz".to_string()));
        assert_eq!(parse("1000ft xyz"), Other("1000ft xyz".to_string()));
    }

    fn write_limit(limit: &VerticalLimit) -> String {
        let mut buf = Vec::new();
        limit.write(&mut buf).unwrap();
        String::from_utf8(buf).unwrap()
    }

    #[test]
    fn write() {
        assert_eq!(write_limit(&Ground), "GND");
        assert_eq!(write_limit(&Amsl(Length::feet(5000))), "5000ft AMSL");
        assert_eq!(write_limit(&Amsl(Length::feet(-200))), "-200ft AMSL");
        assert_eq!(write_limit(&Agl(Length::feet(1500))), "1500ft AGL");
        assert_eq!(write_limit(&Amsl(Length::meters(1000))), "1000m AMSL");
        assert_eq!(write_limit(&Agl(Length::meters(300))), "300m AGL");
        assert_eq!(write_limit(&Amsl(Length::unitless(5000))), "5000 AMSL");
        assert_eq!(write_limit(&Agl(Length::unitless(1500))), "1500 AGL");
        assert_eq!(write_limit(&Standard(Length::feet(9500))), "9500ft STD");
        assert_eq!(write_limit(&FlightLevel(195)), "FL195");
        assert_eq!(write_limit(&Unlimited), "UNLIM");
        assert_eq!(write_limit(&Other("custom".to_string())), "custom");
    }

    #[test]
    fn write_roundtrip() {
        assert_eq!(write_limit(&parse("1000ft AMSL")), "1000ft AMSL");
        assert_eq!(write_limit(&parse("300m AGL")), "300m AGL");
        assert_eq!(write_limit(&parse("1000m AMSL")), "1000m AMSL");
        assert_eq!(write_limit(&parse("1500 AGL")), "1500 AGL");
        assert_eq!(write_limit(&parse("1000 AMSL")), "1000 AMSL");
        assert_eq!(write_limit(&parse("9500ft STD")), "9500ft STD");
    }

    #[test]
    fn display() {
        assert_eq!(Amsl(Length::feet(5000)).to_string(), "5000 ft AMSL");
        assert_eq!(Agl(Length::meters(300)).to_string(), "300 m AGL");
        assert_eq!(Amsl(Length::unitless(5000)).to_string(), "5000 AMSL");
        assert_eq!(Standard(Length::feet(9500)).to_string(), "9500 ft STD");
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serialize_json() {
        use insta::assert_compact_json_snapshot;

        assert_compact_json_snapshot!(Ground, @r#"{"type": "Ground"}"#);
        assert_compact_json_snapshot!(Amsl(Length::meters(1000)), @r#"{"type": "Amsl", "value": 1000, "unit": "meters"}"#);
        assert_compact_json_snapshot!(Agl(Length::feet(300)), @r#"{"type": "Agl", "value": 300, "unit": "feet"}"#);
        assert_compact_json_snapshot!(Amsl(Length::unitless(5000)), @r#"{"type": "Amsl", "value": 5000}"#);
        assert_compact_json_snapshot!(Standard(Length::feet(9500)), @r#"{"type": "Standard", "value": 9500, "unit": "feet"}"#);
        assert_compact_json_snapshot!(FlightLevel(95), @r#"{"type": "FlightLevel", "value": 95}"#);
        assert_compact_json_snapshot!(Unlimited, @r#"{"type": "Unlimited"}"#);
        assert_compact_json_snapshot!(Other("BY NOTAM".into()), @r#"{"type": "Other", "value": "BY NOTAM"}"#);
    }
}
