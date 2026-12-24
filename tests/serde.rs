#![cfg(feature = "serde")]

use insta::assert_json_snapshot;
use openair::*;

#[test]
fn serialize_json() {
    let airspace = Airspace {
        name: Some("SUPERSPACE".into()),
        class: Class::Unknown("P".into()),
        lower_bound: VerticalLimit::Ground,
        upper_bound: VerticalLimit::Agl(Length::feet(3000)),
        geom: Geometry::Polygon {
            segments: vec![
                PolygonSegment::Point(Coord { lat: 1.0, lng: 2.0 }),
                PolygonSegment::Point(Coord { lat: 1.1, lng: 2.0 }),
                PolygonSegment::Arc(Arc {
                    centerpoint: Coord {
                        lat: 1.05,
                        lng: 2.05,
                    },
                    start: Coord { lat: 1.1, lng: 2.0 },
                    end: Coord { lat: 1.0, lng: 2.1 },
                    direction: Direction::Cw,
                }),
                PolygonSegment::ArcSegment(ArcSegment {
                    centerpoint: Coord { lat: 3.0, lng: 3.0 },
                    radius: 1.5,
                    angle_start: 30.0,
                    angle_end: 45.0,
                    direction: Direction::Ccw,
                }),
                PolygonSegment::Point(Coord { lat: 1.0, lng: 2.0 }),
            ],
        },
        type_: Some(AirspaceType::Unknown("FUTURE".into())),
        frequency: None,
        call_sign: None,
        transponder_code: None,
        activation_times: None,
    };
    assert_json_snapshot!(airspace);
}

#[test]
fn serialize_json_ctr() {
    let airspace = Airspace {
        name: Some("Control Zone".into()),
        class: Class::Unclassified,
        lower_bound: VerticalLimit::Ground,
        upper_bound: VerticalLimit::Agl(Length::feet(1000)),
        geom: Geometry::Polygon { segments: vec![] },
        type_: Some(AirspaceType::ControlZone),
        frequency: None,
        call_sign: None,
        transponder_code: None,
        activation_times: None,
    };
    assert_json_snapshot!(airspace);
}
