# openair-rs

[![CI](https://github.com/glide-rs/openair-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/glide-rs/openair-rs/actions/workflows/ci.yml)
[![Docs][docs-badge]][docs]

A Rust library for reading and writing airspace files in OpenAir format (used by flight instruments
like Skytraxx and others).

https://github.com/naviter/seeyou_file_formats/blob/main/OpenAir_File_Format_Support.md (see also `FORMAT.txt`)

Docs: https://docs.rs/openair/


## Status

Supported file format features:

- [x] Parse airspace metadata
- [x] Write airspace metadata
- [ ] Parse terrain metadata
- [x] Support polygon points
- [x] Support circles
- [x] Support arcs
- [x] Support AY/AF/AG extension records

Label placement hints (AT) and style records (SP, SB) are not supported.


## Implementation Notes

Unfortunately the `OpenAir` format is really underspecified. Every device
uses varying conventions. For example, there is nothing we can use as clear
delimiter for airspaces. Some files delimit airspaces with an empty line,
some with a comment. But on the other hand, some files even place comments
between the coordinates so that they cannot be used as delimiter either.

This parser tries to be very lenient when parsing, based on real life data.
The end of an airspace is reached when the next one starts (with an `AC`
record) or when the file ends.

Altitude levels keep the unit from the file, either feet or meters.

**NOTE: Altitude levels without a unit specifier (e.g. "1000 GND") have no
unit after parsing. Conversions with `Length::as_feet()` and
`Length::as_meters()` will treat them as feet!**


## Examples

### Parsing

You can try the parser using the example program:

    $ cargo run --example parse_file example_data/Switzerland.txt

### Writing

```rust,no_run
use std::fs::File;
use openair::{Airspace, Class, Coord, Geometry, VerticalLimit};

let airspace = Airspace {
    name: "Example Zone".to_string(),
    class: Class::D,
    type_: None,
    lower_bound: VerticalLimit::Ground,
    upper_bound: VerticalLimit::FlightLevel(100),
    geom: Geometry::Circle {
        centerpoint: Coord { lat: 47.0, lng: 8.0 },
        radius: 5.0,
    },
    frequency: None,
    call_sign: None,
    transponder_code: None,
    activation_times: None,
};

let file = File::create("output.txt").unwrap();
openair::write(file, [&airspace]).unwrap();
```


## Serde Serialization

To include serialization of all data types, enable the `serde` feature.


## License

Licensed under either of

 * Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or
   http://www.apache.org/licenses/LICENSE-2.0)
 * MIT license ([LICENSE-MIT](LICENSE-MIT) or
   http://opensource.org/licenses/MIT) at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall
be dual licensed as above, without any additional terms or conditions.


<!-- Badges -->
[docs]: https://docs.rs/openair/
[docs-badge]: https://img.shields.io/badge/docs-docs.rs-yellow.svg?maxAge=3600
