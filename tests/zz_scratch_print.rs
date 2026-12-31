//! scratch
#![allow(missing_docs)]
use ricemath_constants::*;
#[test]
fn print() {
    println!("F64={} F32={} U={} SD={}", speed_of_light(), speed_of_light_f32(), speed_of_light_u().value(), speed_of_light_u().std_dev());
}
